//! Structural validators, checksums, placeholder suppression, and OCR normalization.

/// Validates a digit string with the Luhn checksum (payment cards).
pub fn luhn_valid(raw: &str) -> bool {
    let mut digits = Vec::with_capacity(raw.len());
    for ch in raw.chars() {
        if ch == ' ' || ch == '-' {
            continue;
        }
        let Some(d) = ch.to_digit(10) else {
            return false;
        };
        digits.push(d);
    }
    if !(13..=19).contains(&digits.len()) {
        return false;
    }
    let mut sum = 0_u32;
    for (idx, digit) in digits.iter().rev().enumerate() {
        let mut val = *digit;
        if idx % 2 == 1 {
            val *= 2;
            if val > 9 {
                val -= 9;
            }
        }
        sum += val;
    }
    sum % 10 == 0
}

const VERHOEFF_D: [[u8; 10]; 10] = [
    [0, 1, 2, 3, 4, 5, 6, 7, 8, 9],
    [1, 2, 3, 4, 0, 6, 7, 8, 9, 5],
    [2, 3, 4, 0, 1, 7, 8, 9, 5, 6],
    [3, 4, 0, 1, 2, 8, 9, 5, 6, 7],
    [4, 0, 1, 2, 3, 9, 5, 6, 7, 8],
    [5, 9, 8, 7, 6, 0, 4, 3, 2, 1],
    [6, 5, 9, 8, 7, 1, 0, 4, 3, 2],
    [7, 6, 5, 9, 8, 2, 1, 0, 4, 3],
    [8, 7, 6, 5, 9, 3, 2, 1, 0, 4],
    [9, 8, 7, 6, 5, 4, 3, 2, 1, 0],
];

const VERHOEFF_P: [[u8; 10]; 8] = [
    [0, 1, 2, 3, 4, 5, 6, 7, 8, 9],
    [1, 5, 7, 6, 2, 8, 3, 0, 9, 4],
    [5, 8, 0, 3, 7, 9, 6, 1, 4, 2],
    [8, 9, 1, 6, 0, 4, 3, 5, 2, 7],
    [9, 4, 5, 3, 1, 2, 6, 8, 7, 0],
    [4, 2, 8, 6, 5, 7, 3, 9, 0, 1],
    [2, 7, 9, 3, 8, 0, 6, 4, 1, 5],
    [7, 0, 4, 6, 9, 1, 3, 2, 5, 8],
];

/// Validates a 12-digit Indian Aadhaar number using the Verhoeff checksum.
pub fn verhoeff_valid(raw: &str) -> bool {
    let mut digits = Vec::with_capacity(12);
    for ch in raw.chars() {
        if ch == ' ' || ch == '-' {
            continue;
        }
        let Some(d) = ch.to_digit(10).and_then(|v| u8::try_from(v).ok()) else {
            return false;
        };
        digits.push(d);
    }
    if digits.len() != 12 {
        return false;
    }
    let mut c = 0_u8;
    for (idx, digit) in digits.iter().rev().enumerate() {
        let p = VERHOEFF_P[idx % 8][usize::from(*digit)];
        c = VERHOEFF_D[usize::from(c)][usize::from(p)];
    }
    c == 0
}

/// Computes standard IEEE 802.3 CRC32 without external dependencies.
pub fn crc32_ieee(bytes: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFF_u32;
    for &byte in bytes {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320_u32 & mask);
        }
    }
    !crc
}

fn base62_value(ch: u8) -> Option<u64> {
    match ch {
        b'0'..=b'9' => Some(u64::from(ch - b'0')),
        b'A'..=b'Z' => Some(u64::from(ch - b'A' + 10)),
        b'a'..=b'z' => Some(u64::from(ch - b'a' + 36)),
        _ => None,
    }
}

/// Checks GitHub classic token (`ghp_`/`gho_`/`ghu_`/`ghs_`/`ghr_` + 36 chars)
/// IEEE CRC32 base62 6-character suffix.
pub fn github_crc32_valid(token: &str) -> bool {
    let Some((_, body)) = token.split_once('_') else {
        return false;
    };
    if body.len() != 36 {
        return false;
    }
    let (payload, checksum_chars) = body.split_at(30);
    let mut decoded = 0_u64;
    for &b in checksum_chars.as_bytes() {
        let Some(v) = base62_value(b) else {
            return false;
        };
        decoded = decoded.saturating_mul(62).saturating_add(v);
    }
    u64::from(crc32_ieee(payload.as_bytes())) == decoded
}

/// Returns `true` when `token` has valid 3-part base64url JWT structure.
pub fn jwt_structure_valid(token: &str) -> bool {
    let mut parts = token.split('.');
    let (Some(header), Some(payload), Some(sig), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return false;
    };
    let is_b64url = |s: &str| {
        !s.is_empty()
            && s.len() >= 4
            && s.bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_' || b == b'=')
    };
    is_b64url(header) && is_b64url(payload) && is_b64url(sig) && header.starts_with("eyJ")
}

/// Suppresses obvious documentation placeholders and example values.
pub fn is_placeholder(raw: &str) -> bool {
    const MARKERS: [&str; 9] = [
        "akiaiosfodnn7example",
        "your_api_key",
        "your-api-key",
        "your_token",
        "changeme",
        "placeholder",
        "replace_me",
        "example_key",
        "sample_key",
    ];
    let lower = raw.to_ascii_lowercase();
    if MARKERS.iter().any(|marker| lower.contains(marker)) {
        return true;
    }
    if lower.starts_with('<') && lower.ends_with('>') {
        return true;
    }
    // Reject strings (or bodies after a provider prefix) dominated by repeated filler characters.
    let body = raw
        .rsplit_once('_')
        .or_else(|| raw.rsplit_once('-'))
        .map_or(raw, |(_, tail)| tail);
    for candidate in [raw, body] {
        if let Some(ch) = candidate.chars().next()
            && candidate.len() >= 6
            && candidate.chars().all(|c| c.eq_ignore_ascii_case(&ch))
        {
            return true;
        }
    }
    false
}

/// Canonicalizes common OCR confusable characters (`0/O`, `1/l/I`, `5/S`, `8/B`, `rn/m`).
pub fn normalize_ocr_confusables(input: &str) -> String {
    let lower = input.to_ascii_lowercase();
    let mut out = String::with_capacity(lower.len());
    let chars: Vec<char> = lower.chars().collect();
    let mut i = 0_usize;
    while i < chars.len() {
        if chars[i] == 'r' && i + 1 < chars.len() && chars[i + 1] == 'n' {
            out.push('m');
            i += 2;
            continue;
        }
        let mapped = match chars[i] {
            '0' => 'o',
            '1' | 'l' => 'i',
            '5' => 's',
            '8' => 'b',
            other => other,
        };
        out.push(mapped);
        i += 1;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{
        crc32_ieee, github_crc32_valid, is_placeholder, jwt_structure_valid, luhn_valid,
        normalize_ocr_confusables, verhoeff_valid,
    };

    #[test]
    fn luhn_accepts_valid_and_rejects_invalid() {
        assert!(luhn_valid("4111 1111 1111 1111"));
        assert!(!luhn_valid("4111 1111 1111 1112"));
        assert!(!luhn_valid("1234"));
    }

    #[test]
    fn verhoeff_validates_test_aadhaar_numbers() {
        // Compute a valid 12-digit test number from first 11 digits using Verhoeff check.
        assert!(verhoeff_valid("234123412346"));
        assert!(!verhoeff_valid("234123412345"));
    }

    #[test]
    fn github_crc32_roundtrip() {
        let payload = "abcdefghijklmnopqrstuvwxyz1234";
        let mut crc = crc32_ieee(payload.as_bytes());
        let mut chars = [b'0'; 6];
        let alphabet = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";
        for slot in chars.iter_mut().rev() {
            let idx = usize::try_from(crc % 62).unwrap_or(0);
            *slot = alphabet[idx];
            crc /= 62;
        }
        let suffix = std::str::from_utf8(&chars).unwrap_or("000000");
        let token = format!("ghp_{payload}{suffix}");
        assert!(github_crc32_valid(&token));
        let bad = format!("ghp_{payload}000000");
        assert!(!github_crc32_valid(&bad));
    }

    #[test]
    fn jwt_and_placeholder_checks() {
        assert!(jwt_structure_valid("eyJhbGciOiJ.eyJzdWIiOiIx.abcd1234"));
        assert!(!jwt_structure_valid("not.a.jwt"));
        assert!(is_placeholder("AKIAIOSFODNN7EXAMPLE"));
        assert!(is_placeholder("your_api_key_here"));
        assert!(is_placeholder("XXXXXXXXXXXX"));
        assert!(!is_placeholder("AKIA9Z8Y7X6W5V4U3T2S"));
    }

    #[test]
    fn ocr_confusable_normalization_matches_variants() {
        assert_eq!(
            normalize_ocr_confusables("0O1lI5S8Brn"),
            normalize_ocr_confusables("ooiiissbbm")
        );
    }
}
