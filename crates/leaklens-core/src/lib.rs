#![forbid(unsafe_code)]
#![deny(missing_docs)]
//! `LeakLens` core engine: pure Rust detection, scoring, and redaction.
//!
//! This crate performs no I/O and has no UI dependencies. Raw input is held in
//! [`secret::SecretInput`]; findings never retain secret text.

/// Vendor-pattern and structural detectors.
pub mod detectors;
/// Shannon entropy helpers used by the entropy signal.
pub mod entropy;
/// Masked finding types, spans, signals, and previews.
pub mod finding;
/// Length-preserving text redaction.
pub mod redaction;
/// Deterministic scan pipeline and results.
pub mod scan;
/// Transparent exposure score and breakdown.
pub mod score;
/// Masked, zeroizing input container.
pub mod secret;

/// Stable marker indicating the Stage 2 engine is present.
pub const fn crate_ready() -> bool {
    true
}

#[cfg(test)]
mod tests {
    use super::crate_ready;

    #[test]
    fn core_stub_is_ready() {
        assert!(crate_ready());
    }
}
