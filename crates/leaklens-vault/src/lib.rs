#![forbid(unsafe_code)]
#![deny(missing_docs)]
//! Keyed Fingerprint Vault for user-registered custom secrets.
//!
//! Raw secret values exist only transiently in memory and are zeroized. Only
//! keyed HMAC-SHA-256 digests (normalized for OCR confusables) plus an opaque
//! label are kept in the encrypted ChaCha20-Poly1305 vault blob.
//!
//! Threat model: stealing the vault file yields no recoverable secrets (only
//! keyed digests encrypted under a device-bound key). Low-entropy values are
//! brute-forceable even with HMAC if the key is compromised, so registration
//! enforces both minimum length and minimum Shannon entropy.

use chacha20poly1305::aead::{Aead, KeyInit};
use chacha20poly1305::{ChaCha20Poly1305, Nonce};
use hkdf::Hkdf;
use hmac::{Hmac, Mac};
use leaklens_core::entropy::shannon_entropy;
use leaklens_core::validators::normalize_ocr_confusables;
use sha2::Sha256;
use std::fmt;
use thiserror::Error;
use zeroize::{Zeroize, Zeroizing};

type HmacSha256 = Hmac<Sha256>;

/// Minimum normalized character count for registered secrets.
pub const MIN_SECRET_LEN: usize = 8;
/// Minimum Shannon entropy (bits/char) enforced at registration.
pub const MIN_SECRET_ENTROPY: f64 = 2.5;
/// Magic header for encrypted vault blobs.
const VAULT_MAGIC: &[u8; 4] = b"LLV1";
/// Nonce byte length for ChaCha20-Poly1305.
const NONCE_LEN: usize = 12;

/// Vault errors (never contain raw secret values).
#[derive(Debug, Error, Clone, Copy, PartialEq, Eq)]
pub enum VaultError {
    /// Secret is shorter than [`MIN_SECRET_LEN`].
    #[error("secret is too short to fingerprint safely (minimum {MIN_SECRET_LEN} chars)")]
    TooShort,
    /// Secret entropy is below [`MIN_SECRET_ENTROPY`].
    #[error("secret entropy is too low to protect against brute force")]
    LowEntropy,
    /// Key derivation or HMAC setup failed.
    #[error("vault cryptographic initialization failed")]
    Crypto,
    /// Encrypted blob header or length is invalid.
    #[error("vault blob format is invalid")]
    InvalidFormat,
    /// AEAD decryption or authentication failed.
    #[error("vault authentication failed")]
    AuthFailed,
}

/// One stored fingerprint entry (no raw secret material).
#[derive(Clone, PartialEq, Eq)]
pub struct FingerprintEntry {
    /// Opaque caller label (never the secret itself).
    pub label: String,
    /// Length of the OCR-canonicalized token (used for sliding-window matching).
    pub norm_len: usize,
    /// Keyed HMAC-SHA-256 digest of the canonicalized secret.
    digest: [u8; 32],
}

impl fmt::Debug for FingerprintEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("FingerprintEntry")
            .field("label", &self.label)
            .field("norm_len", &self.norm_len)
            .field("digest", &"[MASKED]")
            .finish()
    }
}

/// Match returned when a candidate substring matches a vaulted fingerprint.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VaultMatch {
    /// Label of the matched registered fingerprint.
    pub label: String,
    /// Byte offset start in the scanned input.
    pub start: usize,
    /// Byte offset end in the scanned input.
    pub end: usize,
}

/// Device-bound keystore-backed Fingerprint Vault.
pub struct FingerprintVault {
    mac_key: Zeroizing<[u8; 32]>,
    enc_key: Zeroizing<[u8; 32]>,
    entries: Vec<FingerprintEntry>,
}

impl fmt::Debug for FingerprintVault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("FingerprintVault")
            .field("entry_count", &self.entries.len())
            .field("mac_key", &"[ZEROIZING]")
            .field("enc_key", &"[ZEROIZING]")
            .finish()
    }
}

impl FingerprintVault {
    /// Derives independent HMAC and AEAD subkeys from a 32-byte device master key.
    pub fn from_master_key(master_key: &[u8; 32]) -> Result<Self, VaultError> {
        let hk = Hkdf::<Sha256>::new(Some(b"leaklens-vault-v1"), master_key);
        let mut mac_key = Zeroizing::new([0_u8; 32]);
        let mut enc_key = Zeroizing::new([0_u8; 32]);
        hk.expand(b"hmac-fingerprints", &mut *mac_key)
            .map_err(|_| VaultError::Crypto)?;
        hk.expand(b"aead-storage", &mut *enc_key)
            .map_err(|_| VaultError::Crypto)?;
        Ok(Self {
            mac_key,
            enc_key,
            entries: Vec::new(),
        })
    }

    /// Registers a secret transiently, stores only its keyed OCR-normalized HMAC,
    /// and zeroizes the normalized buffer before returning.
    pub fn register(&mut self, label: impl Into<String>, raw: &str) -> Result<(), VaultError> {
        let mut normalized = normalize_ocr_confusables(raw);
        let norm_len = normalized.chars().count();
        if norm_len < MIN_SECRET_LEN {
            normalized.zeroize();
            return Err(VaultError::TooShort);
        }
        let entropy = shannon_entropy(&normalized);
        if entropy < MIN_SECRET_ENTROPY {
            normalized.zeroize();
            return Err(VaultError::LowEntropy);
        }
        let digest = self.compute_mac(normalized.as_bytes())?;
        normalized.zeroize();
        self.entries.push(FingerprintEntry {
            label: label.into(),
            norm_len,
            digest,
        });
        Ok(())
    }

    /// Returns stored entry count.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Returns `true` when the vault has no registered fingerprints.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Slides a normalized token window over `input` and returns hash matches.
    pub fn scan_text(&self, input: &str) -> Result<Vec<VaultMatch>, VaultError> {
        let mut matches = Vec::new();
        for token in input.split(|c: char| c.is_whitespace() || "\"'`=,;:()[]{}".contains(c)) {
            if token.len() < MIN_SECRET_LEN {
                continue;
            }
            let mut norm = normalize_ocr_confusables(token);
            let norm_len = norm.chars().count();
            for entry in &self.entries {
                if entry.norm_len == norm_len {
                    let digest = self.compute_mac(norm.as_bytes())?;
                    if constant_time_eq(&digest, &entry.digest) {
                        let start = token.as_ptr().addr().saturating_sub(input.as_ptr().addr());
                        matches.push(VaultMatch {
                            label: entry.label.clone(),
                            start,
                            end: start.saturating_add(token.len()),
                        });
                    }
                }
            }
            norm.zeroize();
        }
        Ok(matches)
    }

    /// Encrypts the vault entries into an authenticated AEAD blob using `nonce`.
    pub fn seal_to_bytes(&self, nonce: &[u8; NONCE_LEN]) -> Result<Vec<u8>, VaultError> {
        let mut plain = Zeroizing::new(Vec::new());
        let count = u32::try_from(self.entries.len()).map_err(|_| VaultError::InvalidFormat)?;
        plain.extend_from_slice(&count.to_le_bytes());
        for entry in &self.entries {
            let label_bytes = entry.label.as_bytes();
            let label_len =
                u16::try_from(label_bytes.len()).map_err(|_| VaultError::InvalidFormat)?;
            let norm_len = u32::try_from(entry.norm_len).map_err(|_| VaultError::InvalidFormat)?;
            plain.extend_from_slice(&label_len.to_le_bytes());
            plain.extend_from_slice(label_bytes);
            plain.extend_from_slice(&norm_len.to_le_bytes());
            plain.extend_from_slice(&entry.digest);
        }
        let cipher = ChaCha20Poly1305::new((&*self.enc_key).into());
        let ct = cipher
            .encrypt(Nonce::from_slice(nonce), plain.as_slice())
            .map_err(|_| VaultError::Crypto)?;
        let mut blob = Vec::with_capacity(VAULT_MAGIC.len() + NONCE_LEN + ct.len());
        blob.extend_from_slice(VAULT_MAGIC);
        blob.extend_from_slice(nonce);
        blob.extend_from_slice(&ct);
        Ok(blob)
    }

    /// Decrypts and loads vault entries from an authenticated AEAD blob.
    pub fn open_from_bytes(master_key: &[u8; 32], blob: &[u8]) -> Result<Self, VaultError> {
        if blob.len() < VAULT_MAGIC.len() + NONCE_LEN + 16 || !blob.starts_with(VAULT_MAGIC) {
            return Err(VaultError::InvalidFormat);
        }
        let mut vault = Self::from_master_key(master_key)?;
        let nonce = &blob[VAULT_MAGIC.len()..VAULT_MAGIC.len() + NONCE_LEN];
        let ct = &blob[VAULT_MAGIC.len() + NONCE_LEN..];
        let cipher = ChaCha20Poly1305::new((&*vault.enc_key).into());
        let plain = Zeroizing::new(
            cipher
                .decrypt(Nonce::from_slice(nonce), ct)
                .map_err(|_| VaultError::AuthFailed)?,
        );
        let mut cursor = 0_usize;
        let count_bytes: [u8; 4] = plain
            .get(cursor..cursor + 4)
            .ok_or(VaultError::InvalidFormat)?
            .try_into()
            .map_err(|_| VaultError::InvalidFormat)?;
        let count = u32::from_le_bytes(count_bytes) as usize;
        cursor += 4;
        for _ in 0..count {
            let len_bytes: [u8; 2] = plain
                .get(cursor..cursor + 2)
                .ok_or(VaultError::InvalidFormat)?
                .try_into()
                .map_err(|_| VaultError::InvalidFormat)?;
            let label_len = u16::from_le_bytes(len_bytes) as usize;
            cursor += 2;
            let label_raw = plain
                .get(cursor..cursor + label_len)
                .ok_or(VaultError::InvalidFormat)?;
            let label = std::str::from_utf8(label_raw)
                .map_err(|_| VaultError::InvalidFormat)?
                .to_string();
            cursor += label_len;
            let nlen_bytes: [u8; 4] = plain
                .get(cursor..cursor + 4)
                .ok_or(VaultError::InvalidFormat)?
                .try_into()
                .map_err(|_| VaultError::InvalidFormat)?;
            let norm_len = u32::from_le_bytes(nlen_bytes) as usize;
            cursor += 4;
            let digest: [u8; 32] = plain
                .get(cursor..cursor + 32)
                .ok_or(VaultError::InvalidFormat)?
                .try_into()
                .map_err(|_| VaultError::InvalidFormat)?;
            cursor += 32;
            vault.entries.push(FingerprintEntry {
                label,
                norm_len,
                digest,
            });
        }
        Ok(vault)
    }

    fn compute_mac(&self, bytes: &[u8]) -> Result<[u8; 32], VaultError> {
        let mut mac =
            <HmacSha256 as Mac>::new_from_slice(&*self.mac_key).map_err(|_| VaultError::Crypto)?;
        mac.update(bytes);
        let out = mac.finalize().into_bytes();
        let mut digest = [0_u8; 32];
        digest.copy_from_slice(&out);
        Ok(digest)
    }
}

fn constant_time_eq(a: &[u8; 32], b: &[u8; 32]) -> bool {
    let mut diff = 0_u8;
    for (x, y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod tests {
    use super::{FingerprintVault, VaultError};

    fn test_key() -> [u8; 32] {
        [0x42; 32]
    }

    #[test]
    fn rejects_short_and_low_entropy_secrets() {
        let mut vault = FingerprintVault::from_master_key(&test_key()).expect("init");
        assert_eq!(vault.register("short", "Ab1!"), Err(VaultError::TooShort));
        assert_eq!(
            vault.register("weak", "aaaaaaaaaaaaaaaa"),
            Err(VaultError::LowEntropy)
        );
    }

    #[test]
    fn matches_exact_and_ocr_confusable_variants() {
        let mut vault = FingerprintVault::from_master_key(&test_key()).expect("init");
        let secret = "Z9xO1l5S8BrnQ7kP";
        vault.register("my-internal-key", secret).expect("register");
        let ocr_mutated = "key=Z9x0IiSSBBmQ7kP;";
        let hits = vault.scan_text(ocr_mutated).expect("scan");
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].label, "my-internal-key");
    }

    #[test]
    fn encrypted_blob_contains_no_recoverable_secret_and_detects_tamper() {
        let mut vault = FingerprintVault::from_master_key(&test_key()).expect("init");
        let canary = "CANARY_VAULT_SECRET_9xK2mP7q";
        vault.register("canary-label", canary).expect("register");
        let nonce = [7_u8; 12];
        let blob = vault.seal_to_bytes(&nonce).expect("seal");
        assert!(!blob.windows(canary.len()).any(|w| w == canary.as_bytes()));
        assert!(!format!("{vault:?}").contains(canary));

        let reopened = FingerprintVault::open_from_bytes(&test_key(), &blob).expect("open");
        assert_eq!(reopened.len(), 1);

        let mut tampered = blob;
        let last = tampered.len() - 1;
        tampered[last] ^= 0xFF;
        assert_eq!(
            FingerprintVault::open_from_bytes(&test_key(), &tampered)
                .expect_err("tampered blob must fail authentication"),
            VaultError::AuthFailed
        );
    }
}
