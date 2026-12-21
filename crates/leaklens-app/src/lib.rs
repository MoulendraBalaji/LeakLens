#![deny(missing_docs)]
//! `LeakLens` application shell.
//!
//! Stage 1 foundation stub only. Dioxus UI is wired in Stage 3/4.

/// Stage 1 stub entry marker.
pub const fn app_shell_ready() -> bool {
    true
}

#[cfg(test)]
mod tests {
    use super::app_shell_ready;

    #[test]
    fn app_stub_is_ready() {
        assert!(app_shell_ready());
    }
}
