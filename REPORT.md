# LeakLens Rust Rewrite — Final Report (`REPORT.md`)

**Branch:** `rust-rewrite`
**Date:** 2026-12-25
**Gate G1 Status:** **`DEFERRED – unmeasured on device`** (NOT passed)
**Release Status:** **Beta Pre-Release (`v0.1.0-beta.7`)** (*OCR accuracy not yet validated on real-world photos.*)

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

- **Verified Stage 12 additions:**
  - Embedded `paddle-rten` OCR wired into `crates/leaklens-ffi` (`leaklens_scan_rgb`, `leaklens_seal_rgb`, `leaklens_export_device_check_text`) with `OnceLock` lazy load and `#![forbid(unsafe_code)]` preserved across all 5 core crates.
  - Zero-dependency metadata-free PNG re-encoder (`IHDR`/`IDAT`/`IEND` only) and `evaluate_redaction_proof_with_second_opinion` unit-tested in `leaklens-ocr`.
  - Android `Camera2`/`ImageReader` live capture + photo picker OCR + metadata-free PNG export + counts-only Device Check `.txt` share/save (zero CameraX, zero ML Kit AAR, zero `INTERNET` permission).
  - iOS `AVFoundation` + `PHPicker` + optional off-by-default Apple Vision second-opinion OCR (compile-checked on `macos-15-intel`).
  - Release workflow reads `ANDROID_KEYSTORE_BASE64` / `IOS_P12_BASE64` / `IOS_PROVISION_PROFILE_BASE64` / `KEYCHAIN_PASSWORD` with safe `debug-signed`/`unsigned` fallbacks; Windows PowerShell guide added in `docs/SIGNING.md`.

- **Verified Stage 13 (`ADR-0015` Path B) additions:**
  - `assets/js/app.js` audited **359/400 lines** (`node --check` OK; zero network APIs, zero `eval`/`Function`, zero remote URLs).
  - `cargo xtask verify` passed 100% green: `leaklens-app` **20/20** (incl. 4 new `dial.rs` tests), `leaklens-core` **42 + corpus + property + canary**, `leaklens-ocr` **16**, `leaklens-vault` **3**, `leaklens-platform` **2**, `gate motion: OK (25 entries)`, `gate features: OK (18 features)`, `gate js-runtime: OK (359/400 lines)`, `gate actions: OK (35 actions mapped)`, `gate contrast: OK (8 pillar/theme pairs >= 4.5:1 AA)`, `gate ocr-default: OK (no legacy ocrs)`.
  - `cargo xtask motion-film`: regenerated `iris-wipe`, `dial-open`, `triage-swipe`, and `receipt-print` filmstrips under `docs/evidence/motion/` (all `changed_pixels > 0`).
  - Android `MainActivity.kt` rewritten with Activity Result APIs, Gallery/Camera/File split, `WindowInsetsCompat` CSS var forwarding, disabled force-dark, System theme/motion defaults, explicit-tap clipboard + sensitive 60s clear, and R8 minify/shrink.
  - iOS `LeakLensApp.swift` aligned to Path B parity (compile-checked on `macos-15-intel`, unverified on physical hardware).
- **Stage 13 honest gap:** Local Android emulator sweep (`API 29`, `API 34`, virtual camera) could **not** run on this host (`avdmanager.bat` missing, zero AVDs configured, no phone attached). Manual sweep script recorded in [`docs/evidence/e2e-sweep.md`](docs/evidence/e2e-sweep.md).

### Unverified Here (NOT claimed as passed)
- Physical Android / iOS device preview FPS, animation jank, mobile OCR latency/throughput, memory, and 5-minute thermal behavior (run the in-app Device Check export on Tecno Pova 5 Pro 5G / iPhone and share the `.txt` report to close Gate G1)
- Real-world photo OCR recall (`≥ 85%` target) and multi-line screenshot over-redaction precision
- `paddle-rten` dark-theme photo behavior (5× higher synthetic held-out CER on `dark` `0.0677` vs `light` `0.0137`)
- Native Android Keystore / iOS Keychain hardware key backing (mocked via `MockKeyStore` on desktop; Android Vault currently stores SHA-256 hash prefixes in app-private `SharedPreferences`)
- `cargo-fuzz` nightly fuzzing runs (`cargo-fuzz` not installed)
- Proprietary Android ML Kit bundled AAR (intentionally NOT linked to preserve zero third-party Gradle dependencies; optional second-opinion hook returns honest fallback notice)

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
