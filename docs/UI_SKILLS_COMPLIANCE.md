# UI Skills Compliance (SQUINT — Stage 4)

All normative rules from the saved `ui-skills` outputs under `docs/ui-skills/`
(`start.txt`, `categories.txt`, `list.txt`, `list-motion.txt`,
`baseline-ui.txt`, `fixing-motion-performance.txt`, `fixing-accessibility.txt`,
`create-design-md.txt`, `improve-ui.txt`, `animation-systems.txt`,
`animate-emilkowalski.txt`, `animation-performance.txt`) are mapped below to
the **SQUINT** implementation in `crates/leaklens-app`, `assets/styles/squint.css`,
`motion.toml`, and `xtask/src/gates.rs`.

## Stack Mapping

| Web skill convention | LeakLens Rust mapping |
|---|---|
| `motion/react` / JS animation | Pure-Rust state machines (`Presence`, `EyeState`, `DialStateMachine`, `LensRingState`) define transitions; `assets/js/app.js` (359 lines, audited, ADR-0015 Path B) patches DOM attributes and drives 1:1 pointer gestures while CSS handles compositor-only transitions/keyframes. No `motion/react` or remote JS. |
| Tailwind defaults | Explicit SQUINT tokens in `DESIGN.md` and `assets/styles/squint.css` as requested by the user's design specification. |
| Radix / Base UI primitives | Semantic native HTML (`<button>`, `<nav role="radiogroup">`, `role="switch"`, skip link) rendered in Rust; no custom `<div>` click handlers. |

## MUST / NEVER Rule Mapping

| Rule | Status | Evidence / Rationale |
|---|---|---|
| Animate only compositor properties (`transform`, `opacity`) | Satisfied | Enforced automatically by `xtask/src/gates.rs` (`check_css_compositor_and_tokens`) across every `@keyframes` and `transition`. |
| Never animate layout properties (`width`, `height`, `top`, `left`, `margin`, `padding`) | Satisfied | Enforced by `cargo xtask verify` motion gate. |
| Use `ease-out` on entrances | Satisfied | `--ease-out` on `iris-wipe`, `scene-word`, `scene-block`, `receipt-print`. |
| Never exceed 200 ms for interaction feedback | Satisfied | `--dur-tap: 90ms`, `--dur-snap: 140ms`. |
| Respect `prefers-reduced-motion` | Satisfied | `@media (prefers-reduced-motion: reduce)` in `squint.css` + `Presence::reduced_motion` in `motion.rs`. |
| Never use `transition: all` | Satisfied | Rejected by `xtask/src/gates.rs`. |
| Never apply `will-change` outside active animation | Satisfied | Zero `will-change` declarations in `squint.css`. |
| Use `h-dvh` (`100dvh`), never `h-screen` | Satisfied | `squint.css` uses `min-height: 100dvh`. |
| Respect `safe-area-inset-*` | Satisfied | `.app-shell` applies `env(safe-area-inset-*)` on all four sides. |
| `text-balance` on headings, `text-pretty` on body | Satisfied | `h1,h2,h3 { text-wrap: balance; }` and `p { text-wrap: pretty; }`. |
| `tabular-nums` for data/numerals | Satisfied | `.mono`, `.num`, `.score-numeral`, `.receipt`, `.status-badge`. |
| `truncate` / overflow control for dense UI | Satisfied | `.truncate` utility in `squint.css`. |
| `aria-label` on icon-only / core controls | Satisfied | Every core button, `Eye`, viewfinder, barcode, and `LensRing` carries explicit ARIA names. |
| Skip link + visible focus ring | Satisfied | `.skip-link` and `3px solid` `:focus-visible` outlines in both themes. |
| No `tabindex > 0` | Satisfied | Zero `tabindex` attributes emitted in `render.rs`. |
| One accent color per view | Satisfied | Each pillar owns the screen in one flat color (`#FF4B1F`, `#1F3BFF`, `#BFF3D2`). |
| No gradients, glows, blur, drop shadows, purple | Satisfied | Zero gradients, `filter: blur`, `backdrop-filter`, or `box-shadow` in `squint.css`. |
| Fixed `z-index` scale | Satisfied | `--z-base: 0` through `--z-toast: 60` in `squint.css`. |
| Minimum 48dp touch targets | Satisfied | `min-height: 48px; min-width: 48px;` on all buttons, toggles, and ring labels. |
| WCAG AA contrast (`>= 4.5:1`) | Satisfied | Proven numerically by `theme::tests::every_pillar_and_theme_meets_wcag_aa` (incl. Night `#5C73FF` fix). |
| Keyboard/button alternative for every gesture | Satisfied | Lens Ring uses `role="radiogroup"` with tappable labels; Triage Deck exposes explicit buttons for Seal / It's fine / Why flagged / Skip / Undo. |
| Never block paste in inputs | Satisfied | No paste handlers or restrictions anywhere. |
| Never use `useEffect` for render logic | N/A | No React hooks; DOM updates run explicitly on state change in `assets/js/app.js` (`<= 400` lines, audited). |
| `motion/react` for JS animation | N/A | Compositor CSS + minimal pointer transform updates in `assets/js/app.js`; no `motion/react`. |
| `cn` class-logic helper | N/A | Rust formats static class strings directly. |
| Remote font/CSS fetching | Forbidden (air-gap) | All 3 OFL fonts bundled locally under `assets/fonts/squint/`; CSP is `default-src 'none'`. |
| End-of-UI-stage improve-ui audit | Satisfied | Recorded per stage in `docs/PROGRESS.md` and `docs/evidence/ui-audit-stage4.md`. |
