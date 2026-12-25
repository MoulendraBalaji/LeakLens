#![forbid(unsafe_code)]
#![deny(missing_docs)]
//! `LeakLens` application crate — SQUINT design system, pure-Rust UI state
//! machines (Rotary Dial, Triage Deck, Presence), and HTML/SVG renderer.
//!
//! Per `ADR-0015` (Path B), mobile `WebViews` pair this crate with a small,
//! audited local runtime (`assets/js/app.js`, `<= 400` lines, zero networking
//! APIs, strict CSP `default-src 'none'; script-src 'self'`) to patch the DOM
//! in place with zero full-page reloads.

/// Pure-Rust telephone-style Rotary Dial state machine and geometry.
pub mod dial;
/// Motion tokens, `SQUINT` eye states, `Presence`, and `LensRing`.
pub mod motion;
/// PROVE diagnostics, Device Check, offline runbooks, and opt-in masked history.
pub mod prove;
/// Semantic HTML/SVG fragment renderer for routes and the component gallery.
pub mod render;
/// Airlock share-target validation and ephemeral Burn Session.
pub mod seal;
/// SQUINT color system, themes, pillars, and WCAG AA contrast checks.
pub mod theme;
/// Triage Deck state machine with accessible button actions and Undo.
pub mod triage;
/// Dry, quick, no-hype voice copy catalog.
pub mod voice;

/// Strict Content-Security-Policy applied to every in-app webview page.
pub const WEBVIEW_CSP: &str = "default-src 'none'; script-src 'self'; style-src 'self' 'unsafe-inline'; font-src 'self'; img-src 'self' data:;";

/// Marker indicating the Stage 13 application crate is ready.
pub const fn app_shell_ready() -> bool {
    true
}

#[cfg(test)]
mod tests {
    use super::{WEBVIEW_CSP, app_shell_ready};

    #[test]
    fn app_crate_is_ready_with_strict_csp() {
        assert!(app_shell_ready());
        assert!(WEBVIEW_CSP.contains("default-src 'none'"));
        assert!(WEBVIEW_CSP.contains("script-src 'self'"));
        assert!(!WEBVIEW_CSP.contains("http"));
        assert!(!WEBVIEW_CSP.contains("unsafe-eval"));
    }
}
