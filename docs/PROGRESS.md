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

## Stage 3 — On-device OCR (complete)
- `leaklens-ocr` defines `OcrEngine` and implements only `OcrBackend::RustOcrs`
  with `ocrs` 0.14 and `rten` 0.28; Paddle and platform backends remain
  documented, unimplemented candidates.
- Two ONNX models are committed under `assets/models/` and pinned by SHA-256 in
  `crates/leaklens-ocr/build.rs`; `verify_embedded_models()` rechecks the
  embedded bytes at runtime. No model is downloaded, opened, or written by the
  app.
- OCR output becomes `SecretInput` immediately. `OcrText` and `OcrError` are
  masked, and core gained masked `contains_masked`/`eq_masked` comparisons.
- `cargo xtask ocr-bench` renders synthetic secret-shaped strings in memory with
  an embedded local font and prints counts only, never recognized or fixture
  text.
- Release benchmark on the Windows host: token_exact 3/24, detector_kind 12/24,
  p50 253.8 ms, p95 277.6 ms. This is a baseline, not production OCR accuracy,
  mobile latency, or Gate G1 frame-pacing evidence. See
  `docs/evidence/stage3-ocr.md`.
- `docs/adr/ADR-0010-stage3-ocr.md` records the decision and its limitations.
- Feature P0.3a is `done`; P0.3 Live Lens remains `planned` because camera and
  overlay work is not built.
- `cargo xtask verify` is green before the Stage 3 commit; iOS checks remain
  owned by the GitHub Actions macOS runner.

## Stage 3b — OCR comparison & Gate G1 prep (in progress; Gate G1 CLOSED)
- Added `PaddleRtenOcr` (`rusto-core` 0.4.1 + `rusto-rten` 0.4.1 directly; no
  `rusto-rs` downloader) with embedded `ppocrv6-tiny` assets (Apache-2.0,
  6.35 MB, build-time & runtime SHA-256 pinned).
- Root-caused `PPV6_MODEL_CONFIG` runaway latency (`det_limit_type = "min"` at
  960 px blew up single-line strips to >11 MP); switched to `limit_type = "max"`,
  `limit_side_len = 960`.
- Benchmarked both `rust-ocrs` and `paddle-rten` on all 104 synthetic samples
  (`dev=52`, `heldout=52`) across 7 preprocessing variants. On held-out
  `mono >= 12 px`, `paddle-rten` achieved **1.13% CER** (`baseline`, 119.7 ms
  host p50) and **0.53% CER** (`tile`, 251.8 ms host p50) vs `rust-ocrs` 10.88%
  (`baseline`) / 8.31% (`tile`).
- Added masked, host-testable platform OCR bridge contract and adapter in
  `crates/leaklens-ocr/src/platform.rs`; proprietary Android ML Kit / iOS
  Vision remain unlinked until real-photo/device evidence justifies them.
- Wrote `docs/evidence/stage3b-decision-matrix.md`,
  `docs/adr/ADR-0011-stage3b-ocr-decision.md`, `docs/capture-protocol.md`, and
  `docs/manual-device-test.md`.
- Split `features.toml` `P0.3a` (backends embedded, `done`) and `P0.3b` (OCR
  accuracy accepted, `in_progress`).
- No Android device was attached (`adb devices -l` empty), and `gradle`/`dx` are
  not on `PATH`, so Dioxus Android camera-shell device measurements remain
  **not measured**.

## Open issues / risks
1. Gate G1 remains **CLOSED**: real-device preview FPS, animation jank, mobile
   OCR throughput/latency, memory, and 5-minute thermal stability are unmeasured.
2. Real-photo OCR recall (>= 85% target) and multi-line over-redaction precision
   (`flagged_area_pct` on tight single-line renders is 98-100%) are unproven.
3. `paddle-rten` held-out CER is 5x higher on `dark` (0.0677) than `light`
   (0.0137); test dark IDE/terminal photos explicitly.
4. `rust-ocrs` + `paddle-rten` temporarily coexist, introducing duplicate
   `rten 0.27`/`0.28` warnings in `cargo deny`.
5. iOS compile/IPA and Vision `objc2` bindings require a macOS runner.
6. `cargo audit --deny warnings` ignores unmaintained (not vulnerable)
   `ttf-parser` (`RUSTSEC-2026-0192`), dev-only in `xtask`.
7. Earlier backup push of `rust-rewrite` hit GitHub secret scanning on a
   synthetic Slack fixture in historical commit `60a2792` (since refactored in
   `632edd4` to construct from parts).

## Section 0 Rollback (2026-12-23)
- Checked `git log` / `origin/rust-rewrite`: commit `60a2792` was not an
  ancestor of `rust-rewrite` (rewritten earlier to `7f9857a` for push
  protection). HEAD `ac3117f` (already pushed to `origin/rust-rewrite`) matched
  the Section 2 OCR decision (`paddle-rten` primary, `legacy-ocrs` non-default
  feature OFF in release, `ADR-0012`).
- Discarded uncommitted "Field Instrument" Stage 4 drafts: reverted `Cargo.lock`,
  `DESIGN.md`, `crates/leaklens-app/Cargo.toml`, `crates/leaklens-app/src/lib.rs`,
  and `docs/UI_SKILLS_COMPLIANCE.md`; deleted `assets/brand/`, `assets/styles/`,
  `crates/leaklens-app/src/{motion,theme}.rs`, `docs/DESIGN_SYSTEM.md`, and
  `docs/MOTION.md`. Confirmed clean tree and green `cargo xtask verify`.

## Stage 4 — SQUINT Design System & Motion Gate (complete)
- Bundled 3 local OFL variable fonts (`Bricolage Grotesque`, `Doto`,
  `Martian Mono`) + licenses + SHA-256 attribution under `assets/fonts/squint/`.
- Built `crates/leaklens-app` (`#![forbid(unsafe_code)]`, zero external deps):
  `theme.rs` (WCAG AA tests, Night `#5C73FF` fix), `voice.rs` (banned-word,
  exclamation, and emoji tests), `motion.rs` (7-state `EyeState`, `Presence`
  mid-flight interruptible state machine, 3-detent `LensRingState`), and
  `render.rs` (strict-CSP semantic HTML/SVG renderer for all 11 routes + dev
  component gallery).
- Added `motion.toml`, `assets/styles/squint.css` (compositor-only, zero
  gradients/glows/blur/shadows), and automated `xtask/src/gates.rs` checks
  inside `cargo xtask verify` (motion gate, deferred-G1 features gate, default
  OCR graph free of `ocrs` / CC BY-SA weights).
- Generated brand icons (`cargo xtask icons`), 5-size × 2-theme + route
  screenshots (`cargo xtask screenshots`), and 4 pixel-delta-verified motion
  filmstrips (`cargo xtask motion-film`).
- Completed visual `improve-ui` audit (`docs/evidence/ui-audit-stage4.md`) and
  recorded `ADR-0013`.
- **Gate G1 status:** `DEFERRED – unmeasured on device`.

## Stage 5 — MEASURE Experience (complete)
- Expanded `leaklens-core`: `validators.rs` (Luhn, Verhoeff, GitHub CRC32, JWT
  structure, placeholder suppression, OCR-confusable normalization),
  `rules_extra.rs` (42-rule catalog: 36 credential/provider + 6 opt-in PII
  rules OFF by default), `diff.rs` (bounded added-lines unified diff parser),
  `topography.rs` (Entropy Topography grid), and score monotonicity test.
- Added `crates/leaklens-ocr/src/live.rs`: pure-Rust `FrameTransform`
  (rotation/mirror/aspect), `FindingFuser` (N-frame persistence suppressing
  flicker), `AdaptiveOcrController` (backs off on slow latency/thermal state),
  `sonar_ticks_per_sec` (respects mute/reduced-sensory), and recall-first
  region proposer with over-redaction bias.
- Added `crates/leaklens-app/src/triage.rs`: deterministic `TriageDeckState`
  with swipe/button decisions, evidence inspect toggle, and single-step Undo.

## Stage 6 — Fingerprint Vault (complete)
- Implemented `crates/leaklens-vault` (`#![forbid(unsafe_code)]`) with
  HKDF-SHA-256 subkey derivation, keyed HMAC-SHA-256 fingerprints,
  OCR-confusable normalization on registration and sliding-window match,
  minimum length/entropy enforcement, and ChaCha20-Poly1305 AEAD storage.
- Added `KeyStore`, `MockKeyStore`, and `PermissionInspector` contracts to
  `crates/leaklens-platform`.
- Verified no-recoverable-secret invariant, tamper detection, and OCR-confusable
  matching via unit tests.

## Stage 7 — SEAL Experience (complete)
- Added `crates/leaklens-ocr/src/seal.rs`: irreversible solid ink bar burning
  (`#111110`, metadata-free raw RGB pipeline), secondary pixel-level residual
  contrast check (`residual_contrast_check`), `"best-effort"` `RedactionProof`
  (proven to catch an intentionally half-redacted box even when OCR reports 0
  findings), and content-free `RedactionReceipt` with SHA-256 input/output
  hashes and counts only.
- Added `crates/leaklens-app/src/seal.rs`: strict `Airlock` MIME/size gate
  (`256 KiB` text, `20 MiB` image) and ephemeral `BurnSession` with residue
  meter and zeroization on burn.

## Stage 8 — PROVE + Extras (complete)
- Added `crates/leaklens-core/src/reports.rs`: masked JSON, Markdown, and
  SARIF 2.1.0 exporters with explicit confirmation gate for unmasked export.
- Added `crates/leaklens-core/src/custom_rules.rs`: bounded offline custom regex
  rules returning spans only.
- Added `crates/leaklens-app/src/prove.rs`: `DeviceCheckReport` G1 evaluator,
  embedded offline `RUNBOOKS` (5 providers, rule IDs only), and
  `MaskedHistoryStore` (OFF by default, auto-expiry, one-tap wipe).
- Added `docs/emulator-smoke-test.md` (functional-only virtual camera smoke
  test, never counted as Gate G1 evidence).

## Stage 9 — Hardening (complete)
- Added end-to-end canary leak-regression test
  `crates/leaklens-core/tests/canary.rs` (asserts canary never appears in
  `Debug`/`Display`, previews, redaction, JSON, Markdown, or SARIF 2.1.0).
- Added root `SECURITY.md` (disclosure policy) and `docs/SECURITY.md` (STRIDE
  threat model covering all 5 crates).
- Added `docs/PERF.md` (measured desktop OCR & motion-film results; explicit
  unmeasured device budgets) and `docs/TESTING.md` (automated + manual physical
  device test plan).
- Verified workspace remains `#![forbid(unsafe_code)]` across all 5 crates.

## Stage 10 — Release Engineering (complete)
- Updated `.github/workflows/rust.yml` and added `.github/workflows/release.yml`
  with **real SHA-pinned GitHub Actions** queried via `gh api` and
  least-privilege `permissions:`.

## Stage 12 — Close Honesty Gaps (complete; Gate G1 still DEFERRED)
- Linked embedded `paddle-rten` (`ppocrv6-tiny`, Apache-2.0) into
  `crates/leaklens-ffi` with `leaklens_scan_rgb`, `leaklens_seal_rgb`, and
  `leaklens_export_device_check_text`; added zero-dependency metadata-free PNG
  re-encoder (`IHDR`/`IDAT`/`IEND` only) and `evaluate_redaction_proof_with_second_opinion`
  in `crates/leaklens-ocr/src/seal.rs`.
- Wired Android platform-builtin `Camera2`/`ImageReader` live capture
  (`LiveCameraActivity.kt`), `ACTION_OPEN_DOCUMENT` photo picker OCR,
  metadata-free PNG save, optional off-by-default second-opinion OCR toggle
  (honestly discloses proprietary ML Kit AAR is not bundled), and counts-only
  Device Check `.txt` share/save. Only optional `CAMERA` permission added;
  zero `INTERNET`/`ACCESS_NETWORK_STATE`.
- Wired iOS `AVFoundation` live capture, `PHPickerViewController` photo OCR,
  optional off-by-default Apple Vision `VNRecognizeTextRequest` second-opinion
  OCR, metadata-free PNG export, and counts-only Device Check share
  (compile-checked on GitHub Actions `macos-15-intel`).
- Updated `.github/workflows/release.yml` to read `ANDROID_KEYSTORE_BASE64`,
  `ANDROID_KEYSTORE_PASSWORD`, `ANDROID_KEY_ALIAS`, `ANDROID_KEY_PASSWORD`,
  `IOS_P12_BASE64`, `IOS_P12_PASSWORD`, `IOS_PROVISION_PROFILE_BASE64`, and
  `KEYCHAIN_PASSWORD` with safe fallbacks, and wrote `docs/SIGNING.md` (Windows
  PowerShell `keytool` + OpenSSL CSR flow).
- Gate G1 remains **`DEFERRED – unmeasured on device`** until real-device
  Device Check and real-photo OCR results are supplied.
- Added `.github/dependabot.yml` (weekly Cargo + GitHub Actions updates) and
  `docs/RELEASE.md` (checksum, CycloneDX SBOM, provenance, Android keystore,
  and iOS unsigned sideload instructions).
- Added `xtask/src/docs_gen.rs` (`cargo xtask docs`, `cargo xtask sbom`).
- Updated `features.toml` so device-dependent features are `beta` (never
  `stable` while Gate G1 is deferred).

## Stage 11 — Docs Completion & Final Report (complete)
- Updated `README.md` (SQUINT banner, real screenshots, iris-wipe filmstrip,
  Gate G1 deferred notice), `docs/ARCHITECTURE.md` (Mermaid diagram),
  `PRIVACY.md`, `CHANGELOG.md`, `CONTRIBUTING.md`, `CODE_OF_CONDUCT.md`, and
  `REPORT.md`.
- Ran final `cargo xtask verify` (green) and `cargo xtask sbom`.

## Stage 13 — UI Repair & UI-Layer Replacement (complete; Gate G1 still DEFERRED)
- Reality sweep (`docs/evidence/ui-audit.md`) confirmed Stage 12 root causes
  (zero-JS `app://` full-page reloads, hardcoded `reducedMotion = true`,
  `ACTION_OPEN_DOCUMENT` gallery bug, `AlertDialog` auto-reading clipboard,
  WebView force-dark/insets mismatch, `startActivityForResult`, `isMinifyEnabled=false`).
- Chose **Path B** in `ADR-0015` (`docs/adr/ADR-0015-ui-layer-replacement.md`),
  pairing the Rust engine/state machines with an audited **359-line** local JS
  runtime (`assets/js/app.js`, strict CSP `default-src 'none'; script-src 'self'`,
  zero network APIs, enforced `<= 400` lines by `cargo xtask verify`).
- Rebuilt `MainActivity.kt` with Activity Result APIs, split **CAMERA**
  (Camera2 Live Lens + settings redirect), **GALLERY** (`ACTION_PICK_IMAGES` /
  `ACTION_PICK`), and **FILE** (`ACTION_OPEN_DOCUMENT` text/json/yaml/env/pem),
  deliberate edge-to-edge `WindowInsetsCompat` forwarding (`--safe-*`/`--ime`),
  disabled WebView force-dark, System theme/animation defaults, explicit-tap
  clipboard only + sensitive 60s auto-clear copy, and R8 minify + resource shrink.
- Added pure-Rust 10-hole **Rotary Dial** state machine (`crates/leaklens-app/src/dial.rs`,
  4 unit tests; draggable edge-snapping 64px hub, 1:1 CW drag, pitch ticks,
  80% commit threshold, CCW rubber-band, list/reduced-motion fallback),
  in-page private **Editor** (Martian Mono, gutter, aligned highlights,
  `Try sample` fake secrets, privacy attributes), **Triage swipe deck** + 5s UNDO,
  in-page SHA-256 **Vault** registration sheet, and receipt zig-zag tear edge.
- Updated `ios/LeakLens/LeakLensApp.swift` for Path B parity (`WKScriptMessageHandler`,
  `PHPickerViewController`, `UIDocumentPickerViewController`, `AVFoundation`,
  `UIAccessibility.isReduceMotionEnabled`, compile-checked on `macos-15-intel`).
- Added `actions.toml` (35 actions mapped), extended `xtask/src/gates.rs`
  (`js-runtime`, `actions`, CSS token/hex/radius/font lint, 8-pair WCAG AA contrast
  check), updated `motion.toml` (25 entries), and regenerated filmstrips
  (`iris-wipe`, `dial-open`, `triage-swipe`, `receipt-print`).
- Documented local emulator limitation honestly (zero AVDs, missing `avdmanager.bat`,
  no phone attached) and exact manual sweep checklist in `docs/evidence/e2e-sweep.md`.
- Updated `README.md`, `docs/ARCHITECTURE.md`, `docs/EXCEPTIONS.md`,
  `docs/UI_SKILLS_COMPLIANCE.md`, `ADR-0013`, `ADR-0014`, and `REPORT.md` to
  remove untrue `"zero JavaScript"` / `"pure-Rust UI"` claims.

## Next step
- Complete Gate G1 closeout checklist in `REPORT.md` and manual API 29/34/notch
  sweep (`docs/evidence/e2e-sweep.md`) on a physical phone.
