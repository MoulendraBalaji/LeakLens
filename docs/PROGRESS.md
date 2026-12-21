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
- Local `cargo xtask verify`: **OK** before the foundation commit and again after Flutter removal.
- Flutter/Dart/Kotlin/Swift project files were removed in their own commit; generated leftovers were deleted.
- No Kotlin/Swift/Dart app logic remains on `rust-rewrite`.
- Every commit was preceded by a green `cargo xtask verify`.

## Open issues / risks
1. Dioxus mobile/webview frame pacing (Gate G1) remains unproven; needs prototype measurement.
2. OCR backend selection remains unproven; needs benchmark corpus and on-device runs.
3. iOS compile/IPA requires GitHub Actions macOS runner; not run locally.
4. Air-gap proof for Android merged manifest and binary symbols is implemented later in Stage 3; current deny bans are foundation only.

## Next step
- Stop after Stage 1 for approval of findings, ADRs, and the Stage 2+/Gate G1 plan.
