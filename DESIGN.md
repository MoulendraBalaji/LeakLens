---
version: alpha
name: LeakLens Field Instrument
description: Rust-first local secret exposure instrument organized around measure, seal, and prove.
omitted:
  - section: colors
    reason: "Stage 1 has no named palette; Tailwind defaults govern until the first UI prototype."
  - section: typography
    reason: "Stage 1 has no named type scale; system/Tailwind defaults govern until the first UI prototype."
  - section: rounded
    reason: "No named radius contract exists yet."
  - section: spacing
    reason: "No named spacing contract exists yet."
  - section: motion
    reason: "Motion rules are captured in docs/ui-skills/ and become tokens in Stage 4."
  - section: components
    reason: "No shared component implementation exists in Stage 1."
---

## Overview

`LeakLens` is a local-first instrument for measuring secret exposure, sealing
detected regions, and proving the sealed result without network access. Its
interface direction is a field instrument: dense, legible, and deterministic,
with restrained color and visible evidence for every state change.

## Do's and Don'ts

- Use compositor-only motion for state changes; map React-motion guidance to Rust-driven CSS transitions and keyframes as recorded in `@docs/ui-skills/baseline-ui.txt`.
- Use native semantics and keyboard/focus primitives rather than custom focus handling; see `@docs/ui-skills/fixing-accessibility.txt`.
- Measure interaction timing on a representative device before adding a new motion treatment; see `@docs/ui-skills/animation-performance.txt`.
- Do not animate layout properties, use `transition: all`, or animate scroll position.
- Do not use gradients, glows, or more than one accent color per view.
- Do not hand-roll keyboard or focus management when a primitive is available.
- Do not use `h-screen`; use viewport-dynamic height and safe-area insets.
