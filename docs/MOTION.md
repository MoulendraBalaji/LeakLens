# Motion Specification (`SQUINT`)

Source of truth: `motion.toml` (enforced by `cargo xtask verify`).

## Tokens

| Token | Value | Use |
|---|---|---|
| `--dur-tap` | `90ms` | Press-in scale `.97`, toggle thumb snap |
| `--dur-snap` | `140ms` | Lens Ring detent snap, toast/dialog enter |
| `--dur-base` | `240ms` | Eye transitions, Seal bar slam, content blocks |
| `--dur-scene` | `420ms` | Iris wipe, word-by-word headline entrance |
| `--dur-hero` | `700ms` | Boot blink, receipt print, single idle breathe |
| `--ease-out` | `cubic-bezier(.16,1,.3,1)` | Entrances and fades |
| `--ease-snap` | `cubic-bezier(.2,.9,.1,1)` | Snaps, detents, press feedback |
| `--spring-stamp` | `linear(0,.22 6%,.65 14%,1.05 28%,1.12 36%,.98 52%,1.01 68%,1)` | Redaction bar slam (fallback: `cubic-bezier(.2,1.28,.35,1)`) |

## Signature Choreography

1. **Iris wipe** on pillar change: fixed oversized circle scales `0 → 1.05`
   from the ring center (`transform` + `opacity` only).
2. **Scene entry**: field → headline words (`translateY(24px) → 0`, 45 ms
   stagger) → content blocks (`translateY(12px) → 0`, 30 ms stagger, cap 8).
3. **Presence state machine** (`crates/leaklens-app/src/motion.rs`):
   `Entering → Active → Exiting → Unmounted`, interruptible mid-flight; exit
   duration is ~70% of enter.
4. **Seal slam**: opaque bar `scaleX(0 → 1)` with `--spring-stamp`, paired with
   `HapticEvent::Thud`.
5. **Receipt print**: prints from bottom edge (`translateY(48px) → 0`) paired
   with `HapticEvent::Rattle`.
6. **Reduced motion**: CSS `@media (prefers-reduced-motion: reduce)` replaces
   keyframe animations with instant state swaps and `--dur-tap` cross-fades;
   `Presence` skips the exit hold.

## Haptic Map

| Event | Trigger |
|---|---|
| `Tick` | Lens Ring detent, toggle snap, navigation |
| `Thud` | Seal bar slam, irreversible confirm |
| `Rattle` | Redaction Receipt print |
| `SoftDouble` | Triage undo |
| `None` | Decoration, gallery |

## Evidence

Filmstrips captured by `cargo xtask motion-film` using headless Chrome are
stored under `docs/evidence/motion/`. Note: desktop headless captures verify
CSS motion behavior, **not** physical-device 60/120 fps pacing (Gate G1 remains
`DEFERRED – unmeasured on device`).
