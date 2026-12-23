#![forbid(unsafe_code)]
#![deny(missing_docs)]
//! `LeakLens` core engine: pure Rust detection, scoring, and redaction.
//!
//! This crate performs no I/O and has no UI dependencies. Raw input is held in
//! [`secret::SecretInput`]; findings never retain secret text.

/// Offline user-defined custom rules and bounded tester.
pub mod custom_rules;
/// Vendor-pattern and structural detectors.
pub mod detectors;
/// Unified git-diff added-lines parser.
pub mod diff;
/// Shannon entropy helpers used by the entropy signal.
pub mod entropy;
/// Masked finding types, spans, signals, and previews.
pub mod finding;
/// Length-preserving text redaction.
pub mod redaction;
/// Masked JSON, Markdown, and SARIF 2.1.0 report exporters.
pub mod reports;
/// Extended 40+ provider rule catalog and optional PII pack.
pub mod rules_extra;
/// Deterministic scan pipeline and results.
pub mod scan;
/// Transparent exposure score and breakdown.
pub mod score;
/// Masked, zeroizing input container.
pub mod secret;
/// Entropy topography heat-map data generator.
pub mod topography;
/// Structural validators, checksums, placeholder suppression, and OCR normalization.
pub mod validators;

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
