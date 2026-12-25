# Non-Rust Exceptions Register

All core detection, OCR, sealing, vault, and UI state-machine logic is Rust.
Under **ADR-0015 (Path B)**, the mobile WebViews pair the Rust engine with a
small, audited local UI runtime (`assets/js/app.js`, 359 lines, zero network
APIs, strict CSP `default-src 'none'; script-src 'self'`). The files below are
allowed non-Rust exceptions.

Line counts are recorded for the foundation state and refreshed in the same
commit that changes a listed file. Binary assets list their byte size instead.

## Current exceptions

| File | Lines | Justification |
|---|---:|---|
| `.cargo\config.toml` | 8 | Cargo alias/config; build tooling only. |
| `.github\workflows\rust.yml` | 72 | GitHub Actions workflow; generated/templated CI config, `pwsh` only. |
| `.gitignore` | 11 | VCS config; no app logic. |
| `Cargo.toml` | 42 | Workspace manifest; build metadata only. |
| `Cargo.lock` | 1569 | Pinned dependency graph for reproducible verification. |
| `LICENSE` | 21 | Legal text. |
| `README.md` | 44 | Project documentation. |
| `deny.toml` | 46 | Dependency-policy config; enforces the air gap. |
| `rust-toolchain.toml` | 5 | Toolchain pin; build config only. |
| `DESIGN.md` | 35 | Design decisions; YAML frontmatter validated by `@google/design.md`. |
| `features.toml` | 149 | Feature ledger and acceptance criteria. |
| `docs\VISION.md` | 41 | Product documentation. |
| `docs\PROGRESS.md` | 112 | Progress ledger. |
| `docs\RESEARCH.md` | 51 | Stage 0 research record. |
| `docs\NOVELTY.md` | 26 | Novelty survey; prevents unsupported marketing claims. |
| `docs\EXCEPTIONS.md` | 89 | This register; self count updated with each listed change. |
| `docs\UNSAFE.md` | 14 | Unsafe-code register; currently empty. |
| `docs\UI_SKILLS_COMPLIANCE.md` | 189 | Required UI-skill mapping. |
| `docs\toolchain-evidence.txt` | 50 | Toolchain and hello-world evidence. |
| `docs\adr\ADR-0001-stage0-foundation.md` | 49 | ADR record. |
| `docs\adr\README.md` | 11 | ADR index. |
| `docs\adr\ADR-0009-core-detection-model.md` | 38 | Stage 2 architecture decision record. |
| `docs\adr\ADR-0010-stage3-ocr.md` | 40 | Stage 3 OCR decision record with measured limitations. |
| `docs\adr\ADR-0011-stage3b-ocr-decision.md` | 54 | Stage 3b OCR comparison and Gate G1 status ADR. |
| `docs\capture-protocol.md` | 65 | Real-world fake-secret sample capture protocol. |
| `docs\manual-device-test.md` | 103 | Manual Android device Gate G1 measurement procedure. |
| `docs\ui-skills\start.txt` | 65 | Saved required command output. |
| `docs\ui-skills\categories.txt` | 27 | Saved required command output. |
| `docs\ui-skills\list.txt` | 120 | Saved required command output. |
| `docs\ui-skills\list-motion.txt` | 222 | Saved required command output. |
| `docs\ui-skills\baseline-ui.txt` | 85 | Saved UI skill. |
| `docs\ui-skills\fixing-motion-performance.txt` | 151 | Saved UI skill. |
| `docs\ui-skills\fixing-accessibility.txt` | 136 | Saved UI skill. |
| `docs\ui-skills\create-design-md.txt` | 254 | Saved UI skill. |
| `docs\ui-skills\improve-ui.txt` | 116 | Saved UI skill. |
| `docs\ui-skills\animation-systems.txt` | 187 | Saved UI skill. |
| `docs\ui-skills\animate.txt` | 5 | Saved disambiguation output for `animate`. |
| `docs\ui-skills\animate-emilkowalski.txt` | 213 | Saved UI skill. |
| `docs\ui-skills\animation-performance.txt` | 226 | Saved UI skill. |
| `docs\ui-skills\improve-ui-audit-stage1.txt` | 16 | Saved Stage 1 UI audit. |
| `docs\evidence\p0.1-detectors.md` | 61 | Stage 2 detector evidence. |
| `docs\evidence\p0.2-score.md` | 43 | Stage 2 scoring evidence. |
| `docs\evidence\p0.6-entropy.md` | 24 | Stage 2 entropy evidence. |
| `docs\evidence\p0.9-text-redaction.md` | 39 | Stage 2 text-redaction evidence. |
| `docs\evidence\stage3-ocr.md` | 89 | Stage 3 embedded OCR benchmark evidence. |
| `docs\evidence\stage3b-decision-matrix.md` | 162 | Stage 3b dual-backend OCR benchmark and decision matrix. |
| `assets\fonts\ATTRIBUTION.md` | 12 | Benchmark font source and hash attribution. |
| `assets\fonts\DejaVuSans.ttf` | n/a (binary; 757076 bytes) | Benchmark-only local font; embedded in `xtask`, not app UI or runtime. |
| `assets\fonts\DejaVuSansMono.ttf` | n/a (binary; 340240 bytes) | Benchmark-only monospace font; embedded in `xtask`, not app UI or runtime. |
| `assets\fonts\LICENSE-DejaVu.txt` | 187 | Benchmark font license text. |
| `assets\models\ATTRIBUTION.md` | 39 | OCR model source, license, and hash attribution. |
| `assets\models\LICENSE-CC-BY-SA-4.0.txt` | 428 | OCR model license text. |
| `assets\models\text-detection.onnx` | n/a (binary; 2499479 bytes) | Text-detection model; embedded and SHA-256 pinned at build and runtime. |
| `assets\models\text-recognition.onnx` | n/a (binary; 9713177 bytes) | Text-recognition model; embedded and SHA-256 pinned at build and runtime. |
| `assets\models\ppocrv6-tiny\det.onnx` | n/a (binary; 1829618 bytes) | PP-OCRv6 Tiny detection model (Apache-2.0); embedded and SHA-256 pinned. |
| `assets\models\ppocrv6-tiny\rec.onnx` | n/a (binary; 4489813 bytes) | PP-OCRv6 Tiny recognition model (Apache-2.0); embedded and SHA-256 pinned. |
| `assets\models\ppocrv6-tiny\dict.txt` | n/a (binary; 27156 bytes) | PP-OCRv6 Tiny character dictionary (Apache-2.0); embedded and SHA-256 pinned. |

| `assets\js\app.js` | 359 | **Stage 13 ADR-0015 Path B audited local UI runtime.** In-place DOM patching, Rotary Dial gestures, private editor overlay, Triage swipe deck, Vault form, and Settings toggles. Zero `fetch`/`XHR`/`WebSocket`/`EventSource`/`sendBeacon`/`eval`/`Function`, zero remote URLs, zero secret persistence. Enforced `<= 400` lines by `cargo xtask verify`. |
| `actions.toml` | 175 | Stage 13 no-dead-control registry mapping every `data-action` to handler, expected result, and test. |
| `android\**` (`settings.gradle.kts`, `build.gradle.kts`, `gradle.properties`, `app\build.gradle.kts`, `AndroidManifest.xml`, `data_extraction_rules.xml`, `themes.xml`, `proguard-rules.pro`, `CMakeLists.txt`, `leaklens_jni.c`, `MainActivity.kt`, `LiveCameraActivity.kt`) | ~1,300 | Thin Android host shell using Activity Result APIs, `WindowInsetsCompat`, `Camera2`/`ImageReader`, Photo Picker (`ACTION_PICK_IMAGES`/`ACTION_PICK`), `ACTION_OPEN_DOCUMENT`, R8 shrinking, and JNI trampoline (ADR-0014/0015). Minimal AndroidX deps: `androidx.activity:activity:1.9.3` & `androidx.core:core:1.15.0` (zero Play Services, zero CameraX, zero ML Kit AAR, zero `INTERNET`/`ACCESS_NETWORK_STATE`). |
| `ios\**` (`project.yml`, `Info.plist`, `LeakLens-Bridging-Header.h`, `LeakLensApp.swift`, `Contents.json`) | ~625 | Best-effort iOS SwiftUI/`WKWebView`/`WKScriptMessageHandler`/`AVFoundation`/`PHPicker`/`UIDocumentPickerViewController` host shell (ADR-0014/0015; compile-checked on `macos-15-intel`, unverified on device); optional Apple Vision second-opinion OCR OFF by default; zero third-party deps, zero ATS exceptions. |
| `docs\adr\ADR-0014-native-mobile-ffi-shells.md` | 26 | ADR documenting `leaklens-ffi` and thin mobile shells (zero-JS transport superseded by ADR-0015). |
| `docs\adr\ADR-0015-ui-layer-replacement.md` | ~65 | ADR adopting Path B audited local JS runtime and replacing full-page reloads. |
| `docs\evidence\ui-audit.md` | ~60 | Stage 13 reality sweep confirming Stage 12 root causes and emulator status. |
| `docs\evidence\e2e-sweep.md` | ~70 | Stage 13 honest emulator limitation record and manual API 29/34/notch sweep script. |
| `.github\workflows\release.yml` | ~300 | SHA-pinned release workflow building Android APK/AAB, iOS IPA (signed when secrets exist, else debug-signed/unsigned), SBOM, checksums, air-gap/ELF/16 KB gates, and Beta pre-release. |
| `docs\SIGNING.md` | ~110 | Windows PowerShell keystore & OpenSSL Apple CSR signing guide. |
| `crates\leaklens-ffi\include\leaklens.h` | ~105 | C-ABI header matching `leaklens-ffi` exports. |

## Planned exceptions (not present in Stage 1)

These files are permitted when a later stage adds them. Each must be added to
the table above with its actual line count in the introducing commit.

| File pattern | Justification |
|---|
| `android/**/AndroidManifest.xml`, `ios/**/Info.plist` | Generated/templated platform project files; must be asserted network-free. |
| Local Tailwind CSS / compiled CSS | Styling asset; no remote CSS or fonts. |
| Local SVG, font, and embedded model assets | Static assets; models hashed at build time. |
| Tiny audited JS shim | Only if a webview requirement cannot be met from Rust/CSS; must be listed with line count and audit note. |

## Non-exceptions

Legacy Flutter/Dart/Kotlin/Swift files are not exceptions. They are removed from
the active branch in their own commit and remain available only under the
`flutter-legacy-v1.0` tag.
