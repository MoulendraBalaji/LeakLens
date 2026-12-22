# Architecture Decision Records (Stage 0/1)

## ADR-0001 — Product scope reset (keep name only)
- Status: Accepted
- Date: 2026-12-20
- Decision: Keep the name "LeakLens" but discard Flutter code/UI/detection logic and rebuild as a Rust-first app. New product meaning: pocket exposure instrument (MEASURE / SEAL / PROVE).
- Why: User explicitly requested full rebuild; old implementation and theme are not constraints.
- Consequences: Requires migration plan, new design system, new engine/tests, and staged commits.

## ADR-0002 — UI stack: Dioxus webview + Tailwind + Rust state machine
- Status: Accepted for Stage 1; subject to Gate G1
- Decision: Use Dioxus 0.7.x mobile/desktop webview shell for UI with Tailwind tokens and Rust-owned state machines. Use `dioxus-primitives` for keyboard/focus components. No JS app logic except a tiny audited shim if required.
- Why: Fastest path to "all logic/UI in Rust" across Android/iOS while reusing web CSS motion/accessibility patterns.
- Risk: Webview frame pacing/camera overlay latency may fail Gate G1.
- Fallback: If Gate G1 fails, switch to Slint or Dioxus Native/Blitz and remap UI-skill rules (record follow-up ADR).

## ADR-0003 — Camera pipeline for Live Lens
- Status: Accepted direction; implementation in Stage 3
- Decision: Native capture via platform crate (Android NDK Camera2/AImageReader through JNI/ndk; iOS AVFoundation via objc2) -> downscale/rotate in Rust -> feed frames to webview over custom protocol/canvas. OCR runs on sampled frames off UI thread.
- Why: Keeps camera/ML pipeline in Rust and avoids webview getUserMedia permission/network ambiguity.
- Risk: Bridge overhead; must benchmark frame delivery and overlay sync.

## ADR-0004 — OCR engine strategy
- Status: Accepted strategy; Rust `ocrs` baseline selected in ADR-0010 with measured limits; fallback still pending real-device evidence
- Decision: Define `OcrEngine` trait in `leaklens-ocr`; benchmark pure-Rust backends first (`ocrs`/rten and a Paddle/MNN RTen path such as RustO stack where license/build fits). Select by measured accuracy/latency/memory/size on secret-shaped corpus.
- Fallback: If Rust OCR accuracy insufficient, call platform on-device OCR (ML Kit bundled / Apple Vision) through JNI/objc2 behind same trait. No runtime model downloads.
- Constraints: Verify crate versions/licenses/targets; pin model hashes; no network.

## ADR-0005 — Air-gap enforcement by construction + CI
- Status: Accepted
- Decision: Enforce no-network via cargo-deny bans (reqwest/hyper/ureq/etc + tls stacks), manifest/Info.plist assertions, custom-protocol CSP (`default-src 'none'`), no ATS exceptions, dependency/SBOM review, binary symbol scan allowlist, and canary leak tests.
- Why: Rule requires tooling-enforced air gap, not claims.

## ADR-0006 — Secrets handling
- Status: Accepted
- Decision: Use `secrecy` + `zeroize` for raw secret values, redact/mask by default, no logs/persistent raw storage. Vault stores only HMAC-SHA256(device-bound key) fingerprints; raw registration input zeroized after normalization/hashing.
- Why: Raw secrets must never reach logs, disk, clipboard, recents, notifications, or crash output.

## ADR-0007 — Commit/verification discipline under blocked local linker
- Status: Superseded by ADR-0008
- Decision: Do not create feature commits until local `cargo xtask verify` is runnable. The earlier missing-linker blocker has been resolved by discovering MSVC Build Tools 18.13.2 through Rust tooling and setting user-level PATH/INCLUDE/LIB plus `core.longpaths`.
- Why: Hard rule #6 requires every commit to be a green commit.

## ADR-0008 — PowerShell-only commands via Rust xtask
- Status: Accepted
- Date: 2026-12-21
- Decision: Every project command runs as `cargo xtask <command>` from PowerShell. `xtask` discovers MSVC and Android NDK paths in Rust, sets child-process environment variables, runs fmt/clippy/tests/deny/audit/Android checks locally, and skips iOS steps unless on a GitHub Actions macOS runner.
- Why: The host is Windows 11 with MSVC; bash-only scripts are forbidden and Windows path/long-path behavior must be handled explicitly.
- Consequences: CI uses `pwsh` for all steps; iOS compile/IPA work remains macOS-only.
