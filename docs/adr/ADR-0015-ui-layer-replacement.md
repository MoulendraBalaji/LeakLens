# ADR-0015: Stage 13 UI-Layer Replacement (Path B: Audited Local UI Runtime)

- **Status:** Accepted
- **Date:** 2026-12-25
- **Supersedes (UI transport only):** `ADR-0013` zero-JS assumption and `ADR-0014` `app://` full-page reload design.

## Context

The Stage 13 reality sweep (`docs/evidence/ui-audit.md`) confirmed that the zero-JS `app://` WebView shell cannot deliver the Rotary Dial (1:1 drag/rotate/clamp/spring), Triage swipe deck, in-page private Editor with aligned sticker highlights, or animated `Presence` transitions without full-page reloads (`loadUrl("https://leaklens.local/?r=<tick>")`).

## Spike Evaluation: Path A vs. Path B

| Criterion | Path A (`Dioxus 0.7+` mobile) | Path B (Audited `<= 400`-line local JS runtime + Rust state/markup) |
|---|---|---|
| Emulator spike possible on this host? | **NO** — `avdmanager.bat` is missing, zero AVDs exist, and no device is attached. | **YES** (verified in headless Chromium + unit tests; manual Android script documented). |
| Air-gap & `deny.toml` compliance | High risk: `dioxus-mobile` / `wry` / `tao` / `dioxus-cli` introduce large platform trees and dev-server networking dependencies blocked by `deny.toml`. | **Zero new Rust crates**; `cargo deny` remains spotless; `app.js` is served strictly from `https://leaklens.local/app.js` under CSP `default-src 'none'; script-src 'self'`. |
| Existing APK/AAB/IPA + ELF-16KB pipeline | Must be replaced completely. | **Preserved** — `leaklens-core`, `leaklens-ocr`, `leaklens-vault`, `leaklens-ffi`, Gradle, XcodeGen, `aapt2`, and `readelf` 16 KB gates stay intact. |
| No full-page reloads | Yes | **Yes** — DOM patched in place inside `#app-root` via `DOMParser` (`LeakLens` native bridge returns JSON/HTML fragments). |
| Dial / Swipe / Editor gestures | Yes | **Yes** — pointer-event drag/rotate/swipe delegated to pure-Rust state machines (`dial.rs`, `triage.rs`, `motion.rs`) and compositor CSS transforms. |

## Decision

Adopt **Path B** (explicitly documented as an exception in `docs/EXCEPTIONS.md`):

1. **Pure-Rust engines stay authoritative:** `leaklens-core`, `leaklens-ocr`, `leaklens-vault`, `leaklens-ffi`, and `leaklens-app` (`dial.rs`, `triage.rs`, `motion.rs`, `theme.rs`, `voice.rs`, `render.rs`) own detection, OCR, sealing, receipts, design tokens, route HTML/SVG fragments, and state-machine math.
2. **Small audited JS UI runtime (`assets/js/app.js`, target `<= 400` lines):** zero network APIs (`fetch`, `XMLHttpRequest`, `WebSocket`, `EventSource`, `sendBeacon`), zero dynamic code execution (`eval`, `new Function`), zero remote URLs, zero secret persistence. Served exclusively from the in-memory virtual origin `https://leaklens.local/app.js` under strict CSP `default-src 'none'; script-src 'self'; style-src 'self' 'unsafe-inline'; font-src 'self'; img-src 'self' data:;`.
3. **In-place DOM updates only:** `loadUrl("https://leaklens.local/")` runs **once** on cold start. Every subsequent route change, iris wipe, dial commit, editor scan, triage swipe, toast, and settings toggle updates `#app-root` in place via native JSON bridge (`window.LeakLensNative` on Android; `window.webkit.messageHandlers.leaklens` on iOS).
4. **Automated CI enforcement (`xtask/src/gates.rs`):** fails if `assets/js/app.js` exceeds 400 lines or references any networking/eval API, if any control lacks an `actions.toml` entry, if `squint.css` violates design tokens or animates layout properties, or if any pillar/theme combination drops below WCAG AA contrast.

## Consequences

- Documentation (`README.md`, `docs/ARCHITECTURE.md`, `docs/EXCEPTIONS.md`, `docs/UI_SKILLS_COMPLIANCE.md`) must stop claiming "zero JavaScript" or "pure-Rust UI" and state precisely what runs in Rust, Kotlin, Swift, and the audited `app.js` runtime.
- Re-evaluating Path A (`Dioxus 0.7+`) remains possible later once an Android emulator / real-device CI matrix exists and `wry`/`dioxus` satisfy `deny.toml` without networking transitive crates.
- Gate G1 remains **`DEFERRED – unmeasured on device`**.
