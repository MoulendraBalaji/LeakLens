//! Airlock share-target validator, manual redaction bars, and Burn Session.

/// Maximum accepted text share payload (256 KiB).
pub const AIRLOCK_MAX_TEXT_BYTES: usize = 256 * 1024;
/// Maximum accepted image share payload (20 MiB).
pub const AIRLOCK_MAX_IMAGE_BYTES: usize = 20 * 1024 * 1024;

/// Allowed MIME types accepted by the Android Airlock share target.
pub const ALLOWED_MIMES: [&str; 5] = [
    "text/plain",
    "text/x-diff",
    "image/png",
    "image/jpeg",
    "image/webp",
];

/// Validates incoming Airlock share metadata against strict MIME and size gates.
pub fn validate_airlock_share(mime: &str, byte_len: usize) -> Result<(), &'static str> {
    let clean = mime.split(';').next().unwrap_or("").trim();
    if !ALLOWED_MIMES
        .iter()
        .any(|allowed| allowed.eq_ignore_ascii_case(clean))
    {
        return Err("unsupported MIME type");
    }
    if clean.starts_with("text/") && byte_len > AIRLOCK_MAX_TEXT_BYTES {
        return Err("shared text exceeds 256 KiB limit");
    }
    if clean.starts_with("image/") && byte_len > AIRLOCK_MAX_IMAGE_BYTES {
        return Err("shared image exceeds 20 MiB limit");
    }
    if byte_len == 0 {
        return Err("empty shared payload");
    }
    Ok(())
}

/// Ephemeral Burn Session tracking in-memory residue and screen-capture lock.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BurnSession {
    buffers: Vec<Vec<u8>>,
    /// True when `FLAG_SECURE` / screen-capture blocking is requested.
    pub secure_window: bool,
    /// True once burned/zeroized.
    pub burned: bool,
}

impl BurnSession {
    /// Starts a new ephemeral Burn Session.
    #[must_use]
    pub const fn new(secure_window: bool) -> Self {
        Self {
            buffers: Vec::new(),
            secure_window,
            burned: false,
        }
    }

    /// Adds a transient buffer (e.g., pasted text or image bytes).
    pub fn push_transient(&mut self, data: Vec<u8>) {
        self.burned = false;
        self.buffers.push(data);
    }

    /// Total bytes currently held in the session (for the residue meter).
    #[must_use]
    pub fn residue_bytes(&self) -> usize {
        self.buffers.iter().map(Vec::len).sum()
    }

    /// Overwrites every transient byte with zeros and drops buffers.
    pub fn burn(&mut self) {
        for buf in &mut self.buffers {
            buf.fill(0);
        }
        self.buffers.clear();
        self.burned = true;
    }
}

#[cfg(test)]
mod tests {
    use super::{
        AIRLOCK_MAX_IMAGE_BYTES, AIRLOCK_MAX_TEXT_BYTES, BurnSession, validate_airlock_share,
    };

    #[test]
    fn airlock_enforces_mime_and_size_limits() {
        assert!(validate_airlock_share("text/plain; charset=utf-8", 128).is_ok());
        assert!(validate_airlock_share("image/png", 1024).is_ok());
        assert!(validate_airlock_share("application/javascript", 10).is_err());
        assert!(validate_airlock_share("text/plain", AIRLOCK_MAX_TEXT_BYTES + 1).is_err());
        assert!(validate_airlock_share("image/jpeg", AIRLOCK_MAX_IMAGE_BYTES + 1).is_err());
        assert!(validate_airlock_share("text/plain", 0).is_err());
    }

    #[test]
    fn burn_session_zeroizes_residue() {
        let mut session = BurnSession::new(true);
        session.push_transient(b"transient-secret-data".to_vec());
        assert!(session.residue_bytes() > 0);
        session.burn();
        assert_eq!(session.residue_bytes(), 0);
        assert!(session.burned);
    }
}
