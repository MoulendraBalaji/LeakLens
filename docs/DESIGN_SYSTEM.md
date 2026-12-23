# SQUINT Design System

This document is the full specification for the `LeakLens` **SQUINT** visual
system implemented in `crates/leaklens-app` and `assets/styles/squint.css`.

## 1. Color & Contrast (Verified Numerically)

Every pillar/theme combination is tested in `crates/leaklens-app/src/theme.rs`
against WCAG 2.1 AA (`>= 4.5:1`).

| Combo | Background | Foreground | Ratio | Result |
|---|---|---|---:|---|
| MEASURE / Daylight | `#FF4B1F` | `#111110` | 5.65:1 | AA Pass |
| SEAL / Daylight | `#1F3BFF` | `#F2EEE6` | 5.80:1 | AA Pass |
| PROVE / Daylight | `#BFF3D2` | `#111110` | 15.26:1 | AAA Pass |
| MEASURE / Night | `#0E0E0D` | `#FF4B1F` | 5.77:1 | AA Pass |
| SEAL / Night (text/glyph) | `#0E0E0D` | `#5C73FF` | 4.92:1 | AA Pass (raw `#1F3BFF` is 2.88:1 — panel-only) |
| SEAL / Night (hero panel) | `#1F3BFF` | `#F2EEE6` | 5.80:1 | AA Pass |
| PROVE / Night | `#0E0E0D` | `#BFF3D2` | 15.60:1 | AAA Pass |
| Bone surface | `#F2EEE6` | `#111110` | 16.33:1 | AAA Pass |
| Bone-200 surface | `#E4DFD3` | `#111110` | 14.21:1 | AAA Pass |
| Ink-700 surface | `#2A2927` | `#F2EEE6` | 12.56:1 | AAA Pass |

## 2. Typography (Bundled Local OFL)

| Role | Family | License | Notes |
|---|---|---|---|
| Display & body | `Bricolage Grotesque` (variable) | OFL | Headline 54–112 px, `opsz 96`, `wdth 90`, `line-height: 0.88`, `text-wrap: balance`; body 17/1.35 `text-wrap: pretty` |
| Exposure Score & numerals | `Doto` (variable) | OFL | Dot-matrix display numerals, `tabular-nums` |
| Secrets, code & receipts | `Martian Mono` (variable) | OFL | Tabular fixed-width legibility; distinguishes confusable glyphs clearly |

SHA-256 hashes and OFL texts are stored in `assets/fonts/squint/`.

## 3. Components

- **SQUINT Eye (`EyeState`)**: `idle`, `curious`, `squint`, `alarmed`,
  `seal-slam`, `proud`, `asleep`. Pupil is a horizontal redaction bar.
- **Lens Ring (`LensRingState`)**: 280 px knurled SVG ring with 3 snapping
  detents (`MEASURE` / `SEAL` / `PROVE`) and a 96 px center primary button.
  Exposed as `role="radiogroup"` with `aria-valuetext` and tappable labels.
- **Triage Card**: One flat card at a time; swipe directions all have
  explicit accessible button equivalents (`Seal`, `It's fine`, `Why flagged`,
  `Skip`, `Undo (5s)`).
- **Redaction Receipt**: Torn zig-zag SVG edge, mono counts/hashes, hash-derived
  barcode, explicitly labelled `best-effort`.
- **Service Panel**: Pull-down settings sheet (`28px` squircle) with mechanical
  snap toggles.

## 4. Voice Guide

Dry, quick, no exclamation marks, no emoji. Enforced by unit tests in
`crates/leaklens-app/src/voice.rs`.

- Score 0: `Nothing. Suspiciously clean.`
- Score 1–49: `A few things. Fixable.`
- Score 50–100: `Ok that's a lot of keys.`
- After seal: `Sealed. I checked twice.`
- Empty clipboard: `Nothing to look at.`
- Low OCR confidence: `Squinting. Not sure about these characters.`
- Permission denied: `No camera, no eyes. Your call.`
- PROVE: `Flip airplane mode. I'll wait.`
- Banned: `Oops`, `Awesome`, `AI-powered`, `magic`, `seamless`.

## 5. Accessibility & Screen Sizes

- Tested viewports: `360×800`, `412×915`, `390×844`, `430×932`, `768×1024`.
- Both themes (`Daylight`, `Night`).
- Minimum `48×48` interactive targets, skip link, `focus-visible` 3 px outlines,
  `aria-label` on icon-only buttons, `prefers-reduced-motion` honored everywhere.
