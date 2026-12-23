# LeakLens Rust Rewrite — Final Report (`REPORT.md`)

**Branch:** `rust-rewrite`
**Date:** 2026-12-23
**Gate G1 Status:** **`DEFERRED – unmeasured on device`** (NOT passed)
**Release Status:** **Beta Pre-Release** (*OCR accuracy not yet validated on real-world photos.*)

## 1. Verified vs. Unverified

### Verified (green via `cargo xtask verify` on Windows 11 MSVC)
- `cargo fmt --all --check` and `cargo clippy --workspace --all-targets --all-features -- -D warnings`
- All workspace unit, corpus, property (`proptest`), and canary leak-regression tests (`leaklens-app`: 16, `leaklens-core`: 42 + corpus + property + canary, `leaklens-ocr`: 15, `leaklens-vault`: 3, `leaklens-platform`: 2)
- `cargo deny check` (`advisories ok, bans ok, licenses ok, sources ok`; zero banned networking crates)
- `cargo audit --deny warnings --ignore RUSTSEC-2026-0192` (dev-only unmaintained `ttf-parser` in `xtask`)
- `cargo xtask gates`: `motion.toml` (22 entries, compositor-only CSS, token-backed durations/easings, press feedback), `features.toml` (no device-dependent feature marked `stable`), default `leaklens-ocr` graph free of `legacy-ocrs` (`ocrs` / CC BY-SA 4.0 weights)
- `cargo check --target aarch64-linux-android` across all 5 crates (`leaklens-core`, `leaklens-ocr`, `leaklens-vault`, `leaklens-platform`, `leaklens-app`)
- `#![forbid(unsafe_code)]` across all 5 crates (zero `unsafe` blocks)
- `cargo xtask icons`: Android adaptive/mono/legacy/Play 512, iOS AppIcon set + 1024 dark/tinted, splash, README banner, social preview under `assets/brand/rendered/`
- `cargo xtask screenshots`: 5 viewports × 2 themes (`360×800`, `412×915`, `390×844`, `430×932`, `768×1024`) + all routes & dev gallery under `docs/evidence/screenshots/`
- `cargo xtask motion-film`: 4 transitions verified `changed_pixels > 0` (`seal-slam`: 21,092; `receipt-print`: 18,094) under `docs/evidence/motion/`
- `cargo xtask docs`: generated `FEATURES.md` (18 features) and `DETECTORS.md` (42 rules)
- `cargo xtask sbom`: generated CycloneDX 1.5 JSON SBOM (661 components) + `SHA256SUMS.txt` under `dist/`
- Dual-backend synthetic OCR benchmark (104 samples, `dev=52`, `heldout=52`, 7 variants): `paddle-rten` held-out `mono ≥ 12 px` CER **1.13%** (`baseline`) / **0.53%** (`tile`), 6.35 MB Apache-2.0
- Redaction Proof secondary pixel-level residual check proven to catch an intentionally half-redacted box even if OCR returns 0 surviving findings

### Unverified Here (NOT claimed as passed)
- Physical Android / iOS device preview FPS, animation jank, mobile OCR latency/throughput, memory, and 5-minute thermal behavior (`adb devices -l` empty)
- Real-world photo OCR recall (`≥ 85%` target) and multi-line screenshot over-redaction precision
- `paddle-rten` dark-theme photo behavior (5× higher synthetic held-out CER on `dark` `0.0677` vs `light` `0.0137`)
- Native Android APK/AAB Gradle assembly, `aapt2` merged-manifest permission scan, and Android emulator virtual-camera smoke test (`gradle` not on `PATH`)
- macOS / iOS compile (`aarch64-apple-ios`), Vision `objc2` adapter, and `.ipa` build (requires GitHub Actions macOS runner)
- Native Android Keystore / iOS Keychain hardware key backing (mocked via `MockKeyStore` on desktop)
- `cargo-fuzz` nightly fuzzing runs (`cargo-fuzz` not installed)

## 2. Gate G1 Closeout Checklist (Run Later on a Real Device)

1. Capture ≥ 30 fake-secret photos/screenshots per `docs/capture-protocol.md` into git-ignored `local-corpus/`.
2. Re-run the OCR decision matrix on the real-photo set; verify `region_recall ≥ 85%` and inspect dark-theme performance.
3. Run the in-app 2-minute **Device Check** on a real mid-range Android phone (and older iPhone class) per `docs/manual-device-test.md`.
4. Confirm: preview ≥ 24 fps p50 / ≥ 20 fps p95, animation frames > 20 ms ≤ 2%, OCR ≥ 2 Hz & p95 ≤ 700 ms, no 5-minute thermal collapse, zero `INTERNET` permission in merged APK manifest.
5. Only after steps 1–4 pass: promote `P0.3`, `P0.3b`, `P0.4`, `P0.7`, `P0.8`, `P1.10` from `beta` to `stable` in `features.toml`, remove `legacy-ocrs`, and re-tag a non-Beta release.

## 3. ADRs Made Without Asking

- **[ADR-0013](docs/adr/ADR-0013-squint-design-and-ui-stack.md):**
  1. Added `--klein-night-ink: #5C73FF` (`4.92:1` AA) for Night text/glyphs because raw `#1F3BFF` on `#0E0E0D` is `2.88:1` (fails AA). Raw `#1F3BFF` remains on Daylight fields and Bone-text hero panels (`5.80:1`).
  2. Kept `crates/leaklens-app` dependency-free pure-Rust HTML/SVG/CSS rather than pulling `dioxus-desktop`/`dioxus-cli` dev-server crates (which pull networking dependencies banned by `deny.toml`).
  3. Set exact mobile layout width inside `xtask/src/visual.rs` (test harness only) to work around desktop Windows Chrome's ~500 px headless layout floor.

## 4. Criteria Relaxed

**None.** Gate G1 was explicitly deferred (not lowered or marked passed), all device-dependent features remain `beta`, and every release stays a Beta pre-release.

## 5. Visual Evidence Links

- **Screenshot pack:** `docs/evidence/screenshots/` (incl. `measure-{360x800,390x844,412x915,430x932,768x1024}-{daylight,night}.png`, `boot`, `first-run`, `live-lens`, `triage`, `seal`, `receipt`, `prove`, `vault`, `settings`, `gallery`)
- **Motion filmstrips:** `docs/evidence/motion/` (`iris-wipe`, `scene-entry`, `seal-slam`, `receipt-print`)
- **Improve-UI audit:** [docs/evidence/ui-audit-stage4.md](docs/evidence/ui-audit-stage4.md)
