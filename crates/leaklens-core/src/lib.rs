#![forbid(unsafe_code)]
#![deny(missing_docs)]
//! `LeakLens` core engine.
//!
//! Stage 1 foundation stub. Detection/scoring/redaction land in Stage 2.

/// Crate marker for the Stage 1 workspace skeleton.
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
