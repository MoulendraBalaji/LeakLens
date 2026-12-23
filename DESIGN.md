---
version: alpha
name: LeakLens SQUINT
description: A nosy little offline exposure instrument with an eye whose pupil is a horizontal redaction bar.
colors:
  flare: "#FF4B1F"
  klein: "#1F3BFF"
  klein-night-ink: "#5C73FF"
  mint: "#BFF3D2"
  bone: "#F2EEE6"
  bone-200: "#E4DFD3"
  ink: "#111110"
  ink-700: "#2A2927"
  night: "#0E0E0D"
typography:
  display: "Bricolage Grotesque"
  numeral: "Doto"
  mono: "Martian Mono"
rounded:
  square: "0px"
  pill: "9999px"
  circle: "50%"
  sheet: "28px"
motion:
  dur-tap: "90ms"
  dur-snap: "140ms"
  dur-base: "240ms"
  dur-scene: "420ms"
  dur-hero: "700ms"
  ease-out: "cubic-bezier(.16,1,.3,1)"
  ease-snap: "cubic-bezier(.2,.9,.1,1)"
  spring-stamp: "linear(0,.22 6%,.65 14%,1.05 28%,1.12 36%,.98 52%,1.01 68%,1)"
---

## Overview

`LeakLens` is built around **SQUINT**: an eye whose pupil is a horizontal
redaction bar. Three pillars each own the full screen in one flat color:

- **MEASURE**: Flare orange `#FF4B1F` (Ink `#111110` text — 5.65:1 AA)
- **SEAL**: Klein blue `#1F3BFF` (Bone `#F2EEE6` text — 5.80:1 AA)
- **PROVE**: Lab mint `#BFF3D2` (Ink `#111110` text — 15.26:1 AAA)

In **NIGHT** mode (`#0E0E0D`), Flare is 5.77:1 AA, Mint is 15.60:1 AAA, and
raw Klein `#1F3BFF` fails AA (2.88:1), so text/glyphs on Night use
`klein-night-ink` `#5C73FF` (4.92:1 AA) while `#1F3BFF` fills hero panels with
Bone text (5.80:1 AA).

## Do's and Don'ts

- Do use flat planes, 2 px ink outlines, hard squares (`0px`), full pills (`9999px`), circles (`50%`), and one `28px` sheet squircle.
- Do animate only `transform` and `opacity` using tokens from `motion.toml`.
- Do provide accessible button equivalents for every gesture and `aria-label` on icon-only controls.
- Do keep all fonts bundled locally (OFL) with zero remote fetches.
- Do not use gradients, glows, glass/blur, drop shadows, purple, emoji, stock illustrations, or banned hype words ("Oops", "Awesome", "AI-powered", "magic", "seamless").
- Do not animate layout properties (`width`, `height`, `top`, `left`, `margin`, `padding`).
