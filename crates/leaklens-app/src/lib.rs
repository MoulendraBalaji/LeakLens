#![forbid(unsafe_code)]
#![deny(missing_docs)]
//! `LeakLens` application shell — SQUINT design system and pure-Rust views.
//!
//! No networking crates, zero remote assets, zero `unsafe`. Renders strict-CSP
//! semantic HTML/SVG/CSS documents for the webview shell, desktop component
//! gallery, headless screenshot packs, and motion filmstrip checks.

/// Motion tokens, `SQUINT` eye states, `Presence`, and `LensRing`.
pub mod motion;
/// PROVE diagnostics, Device Check, offline runbooks, and opt-in masked history.
pub mod prove;
/// Pure-Rust HTML/SVG renderer for every route and the component gallery.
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
pub const WEBVIEW_CSP: &str =
    "default-src 'none'; style-src 'self' 'unsafe-inline'; font-src 'self'; img-src 'self' data:;";

/// Marker indicating the Stage 4 application shell is ready.
pub const fn app_shell_ready() -> bool {
    true
}

#[cfg(test)]
mod tests {
    use super::{WEBVIEW_CSP, app_shell_ready};

    #[test]
    fn app_stub_is_ready() {
        assert!(app_shell_ready());
        assert!(WEBVIEW_CSP.contains("default-src 'none'"));
        assert!(!WEBVIEW_CSP.contains("http"));
    }
}
