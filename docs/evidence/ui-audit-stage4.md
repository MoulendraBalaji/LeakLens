# Improve-UI Audit — Stage 4 (SQUINT)

Reviewed rendered PNGs from `cargo xtask screenshots` and
`cargo xtask motion-film` using headless Chrome against the `ui-skills`
`baseline-ui`, `fixing-accessibility`, and `fixing-motion-performance` rules.

## Findings Found and Fixed

1. **Right-side horizontal clip on narrow phone viewports (`360×800`, `390×844`).**
   - Root cause: Desktop Windows Chrome headless floors the CSS layout viewport
     at ~500 px while capturing a `390 px`-wide PNG.
   - Fix: Pinned exact viewport width inside `xtask/src/visual.rs` (test-harness
     only) and added `min-width: 0`, `overflow-x: hidden`, and mobile-sized
     `clamp(...)` type + `152 px` Eye / `260 px` ring in `assets/styles/squint.css`.
   - Verified: Re-captured `measure-390x844-daylight.png`,
     `measure-390x844-night.png`, `seal-daylight.png`, and `prove-daylight.png`
     all fit edge-to-edge with zero clipping.
2. **Static screenshots captured before entrance animations settled.**
   - Fix: Added `settle_animations()` strictly inside `xtask/src/visual.rs`
     (leaving `motion-film` live across `0..700 ms`).
3. **Lens Ring engraved labels overlapped SVG dial notches.**
   - Fix: Gave `.ring-label` solid `var(--field)` pill backing and positioned
     labels outside the outer tick edge with `>= 48 px` tap targets.
4. **Iris wipe filmstrip matched the outgoing Flare orange field.**
   - Fix: Colored `.iris-wipe` Klein blue (`var(--klein)`) so transitions from
     MEASURE → SEAL are unmistakable across `0, 60, 120, 240, 420, 700 ms`.
5. **Night / Klein Blue WCAG AA failure (`2.88:1`).**
   - Fix: Reserved raw `#1F3BFF` for Daylight fields and Bone-text hero panels
     (`5.80:1`); introduced `--klein-night-ink: #5C73FF` (`4.92:1` AA) for text
     and Eye rings on `#0E0E0D`. Enforced by unit test in `theme.rs`.

## Verified Motion Filmstrips

All 4 transitions passed `changed_pixels > 0` in `cargo xtask motion-film`:
- `docs/evidence/motion/iris-wipe-filmstrip.png`
- `docs/evidence/motion/scene-entry-filmstrip.png`
- `docs/evidence/motion/seal-slam-filmstrip.png` (21,092 changed pixels)
- `docs/evidence/motion/receipt-print-filmstrip.png` (18,094 changed pixels)
