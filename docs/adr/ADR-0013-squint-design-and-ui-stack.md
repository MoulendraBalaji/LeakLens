# ADR-0013 — SQUINT design system, pure-Rust HTML/SVG renderer, and Night Klein AA fix

- Status: Accepted (UI transport superseded by ADR-0015)
- Date: 2026-12-23
- Scope: Stage 4 (`leaklens-app`, `assets/`, `motion.toml`, `xtask`)

## Decision

1. **Adopt the SQUINT design system** replacing the rolled-back "Field
   Instrument" draft: Flare orange `#FF4B1F`, Klein blue `#1F3BFF`, Lab mint
   `#BFF3D2`, neutrals Bone `#F2EEE6`, Bone-200 `#E4DFD3`, Ink `#111110`,
   Ink-700 `#2A2927`, Night `#0E0E0D`. Hard square (`0px`), full pill (`9999px`),
   circle (`50%`), and single `28px` sheet squircle; 2 px ink outlines; zero
   gradients, glows, blur, drop shadows, purple, or emoji.
2. **Fix Night / Klein Blue WCAG AA contrast.** Measured relative luminance
   shows `#0E0E0D` vs raw `#1F3BFF` is `2.88:1` (fails AA). Raw `#1F3BFF` is
   therefore reserved for filled hero panels with Bone `#F2EEE6` text (`5.80:1`)
   and Daylight fields, while text/glyphs on the `#0E0E0D` Night field use
   `#5C73FF` (`4.92:1` AA). Unit tests in `crates/leaklens-app/src/theme.rs`
   enforce `>= 4.5:1` across every pillar/theme combination.
3. **Bundle three local OFL variable fonts** under `assets/fonts/squint/`:
   - `Bricolage Grotesque` (display/body, variable `opsz`/`wdth`/`wght`)
   - `Doto` (dot-matrix Exposure Score and numerals, tabular)
   - `Martian Mono` (secrets/code/receipts; chosen for crisp confusable glyph
     separation `0/O`, `1/l/I`, `5/S`, `8/B`)
4. **Pure-Rust HTML/SVG/CSS UI crate without networking dependencies.**
   `crates/leaklens-app` stays `#![forbid(unsafe_code)]` with zero external
   crates so `dioxus-cli`/`dioxus-desktop` dev-server networking dependencies
   never enter the air-gapped dependency graph. Every rendered page carries a
   strict CSP (`default-src 'none'; style-src 'self' 'unsafe-inline'; font-src 'self'; img-src 'self' data:;`).
   A thin Wry/custom-protocol shell hosts this HTML on mobile without remote
   origins or JS app logic.
5. **Enforce motion & G1 rules in `cargo xtask verify`.** `motion.toml` covers
   all 11 routes, 4 overlays, and 7 primary components. `xtask/src/gates.rs`
   rejects missing route entries, layout-property animations, ad-hoc durations
   or easings, missing press feedback, `stable` device-dependent features while
   Gate G1 is deferred, and accidental inclusion of `legacy-ocrs` (`ocrs`) in
   the default `leaklens-ocr` dependency graph.

## Consequences

- Zero networking crates enter the workspace lockfile.
- Headless Chromium (`cargo xtask screenshots` and `cargo xtask motion-film`)
  produces real visual screenshots and motion filmstrips directly from the
  production Rust renderer.
- Physical-device 60/120 fps pacing remains `DEFERRED – unmeasured on device`.
