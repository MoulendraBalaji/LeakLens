# LeakLens Progress Ledger

## Current branch
- `rust-rewrite` (active)
- Legacy tag: `flutter-legacy-v1.0` -> Flutter snapshot before rewrite
- Host: Windows 11, MSVC toolchain, PowerShell-only project commands via `cargo xtask`

## Stage 0 — Recon (complete)
- Ran required ui-skills commands and saved outputs under `docs/ui-skills/`.
- Fetched relevant skills: baseline-ui, fixing-motion-performance, fixing-accessibility, create-design-md, improve-ui, animation-systems, emilkowalski/animate, animation-performance.
- Read legacy Flutter app, engine, manifest, CI, and policy tests for context only.
- Wrote `docs/RESEARCH.md`, `docs/NOVELTY.md`, ADRs, `DESIGN.md`, and `docs/UI_SKILLS_COMPLIANCE.md`.
- Verified toolchain and hello-world builds; evidence in `docs/toolchain-evidence.txt`.

## Toolchain evidence
- `rustc/cargo/rustfmt/clippy 1.100.1`, `rustup 1.29.3`, `cargo-deny 0.22.3`, `cargo-audit 0.23.0`.
- MSVC linker 14.52.37032.0 from VS Build Tools 18.13.2.
- Android NDK 28.2.13676358 with installed target `aarch64-linux-android`.
- Hello world linked and ran for `x86_64-pc-windows-msvc`; Android hello world linked with ELF magic `7f 45 4c 46`.
- `git core.longpaths=true`; user PATH/INCLUDE/LIB configured for MSVC.
- iOS steps intentionally skipped on Windows; CI macOS job owns them.

## Stage 1 — Foundation (complete)
- Rust workspace, five library crates, and `xtask` exist.
- `cargo xtask verify` runs fmt, clippy, tests, cargo-deny, cargo-audit, Android check, and skips iOS off macOS.
- `cargo xtask verify-history` re-runs the suite for every rewrite commit before PR.
- Flutter/Dart/Kotlin/Swift project files were removed in their own commit; generated leftovers were deleted.
- No Kotlin/Swift/Dart app logic remains on `rust-rewrite`.
- Every commit was preceded by a green `cargo xtask verify`.

## Stage 2 — Core engine (complete)
- `leaklens-core` now provides `SecretInput`, mask-only findings, ten detectors,
  deterministic scan/overlap resolution, published scoring, and length-preserving
  text redaction.
- `docs/adr/ADR-0009-core-detection-model.md` records the model.
- Evidence: `docs/evidence/p0.1-detectors.md`, `p0.2-score.md`, `p0.6-entropy.md`,
  `p0.9-text-redaction.md`.
- Features P0.1, P0.2, P0.9 are `done`; P0.6 is `in_progress` because the heat
  map UI is not built.
- Tests at closeout: 25 core unit tests, 3 synthetic corpus tests, 3 Proptest
  property tests, plus the other workspace stub tests. All green.
- `cargo xtask verify` green before each Stage 2 commit; `cargo xtask verify-history`
  green across the rewrite history.

## Open issues / risks
1. Dioxus mobile/webview frame pacing (Gate G1) remains unproven; needs prototype measurement.
2. OCR backend selection remains unproven; needs benchmark corpus and on-device runs.
3. iOS compile/IPA requires GitHub Actions macOS runner; not run locally.
4. Air-gap proof for Android merged manifest and binary symbols is implemented later; current deny bans are foundation only.
5. Detector patterns and the 3.5 entropy threshold are initial heuristics; no real-world accuracy claim is made.

## Next step
- Stop after Stage 2 for approval before OCR benchmarking (Stage 3). Gate G1 remains a later stop.
