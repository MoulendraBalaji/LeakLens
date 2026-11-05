# LeakLens Architecture (Phases 1-9)

This document is the architecture reference for the shipped app. It is updated
with every phase; if code and this document disagree, the code wins and this
document must be corrected in the same commit.

## 1. Layers

```
┌──────────────────────────────────────────────────────────────┐
│ Presentation (Flutter)                                       │
│  screens/, widgets/, theme/, l10n/                           │
│  - renders only redacted strings                             │
│  - no detection logic, no regex, no raw-secret handling      │
└───────────────────────────────┬──────────────────────────────┘
                                │ ScanState / ScanController
┌───────────────────────────────▼──────────────────────────────┐
│ Application state (Riverpod)                                 │
│  providers/scan_providers.dart                               │
│  - paste session and OCR session are independent             │
│  - generation counter discards stale results                 │
└───────────────────────────────┬──────────────────────────────┘
                                │ ScanService
┌───────────────────────────────▼──────────────────────────────┐
│ Service adapter (Flutter)                                    │
│  services/scan_service.dart                                  │
│  - IsolateScanService runs the engine via compute()          │
│  - only masks and spans cross back                            │
└───────────────────────────────┬──────────────────────────────┘
                                │ ScanRequest / ScanResult
┌───────────────────────────────▼──────────────────────────────┐
│ Detection engine (pure Dart)                                 │
│  packages/leaklens_engine                                    │
│  - no Flutter, no I/O, no network, no clock, no globals      │
│  - rules, redaction, overlap resolution, budgets             │
└──────────────────────────────────────────────────────────────┘
```

The engine package is deliberately dependency-free. It can be tested with
`dart test` and reused by a CLI or another host without Flutter.

## 2. Engine invariants

These are enforced by code and covered by `packages/leaklens_engine/test/`.

1. **Raw secrets never leave the engine.**
   - Input enters as `SecretValue`, which hides its value from `toString`.
   - `Finding` stores only `redactedText`, a source span, rule metadata, and a
     redacted context line.
   - `ScanResult.redactedDocument` is a fully masked copy of the input.
2. **Redaction is non-reversible.**
   - `RedactionPolicy` emits a fixed 8, 12, or 16-bullet mask based on rune
     length. No prefix, suffix, length class, or partial character is revealed.
   - Block values preserve line breaks and indentation so pasted code stays
     readable.
3. **Spans are rune-safe.**
   - `LineIndex` normalizes CRLF and expands spans that would split a surrogate
     pair.
4. **Overlaps are deterministic.**
   - Overlapping findings merge by span union, then highest severity, then rule
     priority, then span length, then rule id.
5. **Scanning is bounded.**
   - `ScanLimits` caps input size and per-rule time/match budgets.
   - Oversized input is truncated and `ScanResult.truncated` is set; a truncated
     scan is never presented as a clean verdict.
   - A rule that exceeds its budget is isolated and reported as `RuleFailure`
     instead of aborting the scan.
6. **Failures are typed.**
   - `ScanFailure` subclasses carry stable codes (`empty_input`,
     `input_too_large`, `scan_failed`, …) and never contain raw input or
     exception text.

## 3. Data flow

### Paste / buffer

```
TextField (raw text, in memory only)
  → 300 ms debounce
  → ScanController.scan(text, source: paste)
  → IsolateScanService.scan
  → LeakLensEngine.scan (background isolate)
  → ScanResult (masks only)
  → ScanState.result
  → StatusBanner + FindingCard + redacted document
```

The `TextField` keeps the raw input for editing. That is the only place raw
text is retained, and it is released when the screen is disposed. Copy actions
copy `ScanResult.redactedDocument`, never the controller text.

### Camera / OCR

```
CameraController.takePicture() or ImagePicker.pickImage()
  → ImagePreprocessor.enhanceForOcr (temp PNG, disposed in finally)
  → OcrService.extractTextFromImagePath (raw OCR text, local variable only)
  → OcrTextCleaner.clean
  → ScanController.scan(text, source: ocr) on ocrScanControllerProvider
  → ScanResult (masks only)
  → delete captured image + preprocessed temp file in finally
```

Raw OCR text is never rendered, logged, or stored. The camera page shows only
`ScanResult.redactedDocument`. Camera captures and gallery cache copies are
deleted after OCR; preprocessing temp files are deleted in a `finally` block.

The camera controller is released when the app is paused/inactive and when the
camera tab is not the visible tab (`CameraScanScreen.isActive`).

### Camera / QR and barcode

```
CameraController.takePicture() or ImagePicker.pickImage()
  → BarcodeService.decodeFromImagePath (raw payloads, local variable only)
  → payloads joined with newlines
  → ScanController.scan(text, source: qr) on ocrScanControllerProvider
  → ScanResult (masks only)
  → delete captured image in finally
```

QR/barcode mode shares the camera page and the `ocrScanControllerProvider`, but
uses `ScanSource.qr` and never runs OCR preprocessing. Decoded payloads are raw
secret material: they are passed straight to the engine, and the results view
renders only the redacted document. A code that decodes to nothing shows an
explicit “no code read” state rather than a clean verdict.

### AR overlay

A live AR-style overlay (drawing a box around a detected code on the preview)
is **not implemented**. The current flow captures a still, decodes it, and
deletes it. A frame-stream overlay would require:

- `CameraController.startImageStream` plus per-frame nv21 → ML Kit conversion,
- a second isolate or throttling policy to avoid dropping preview frames, and
- a retention policy proving raw frames are never buffered beyond one frame.

Without an Android device to measure thermals and frame times, shipping that
pipeline would be an unverified performance and privacy risk. It is deferred
and documented rather than claimed. The still-capture flow already satisfies
the functional requirement: point the camera at a QR code or barcode and read
the redacted result.

## 4. Security model

| Concern | Control |
|---|---|
| Raw secret persistence | No database, no file writes, no shared preferences for scan data |
| Logging | No `print`/`debugPrint` in `lib/`; exceptions are mapped to codes; policy test fails on new calls |
| Screenshots | `FLAG_SECURE` on Android `MainActivity` |
| App-switcher preview | Opaque `PrivacyShield` whenever the app is not resumed |
| Clipboard | Only redacted text is copied; `SecureClipboard` clears it after 45 seconds if unchanged |
| SARIF export | Report contains rule metadata, severity, line, and span only; never the raw document, context line, masked text, or matched value |
| Detector settings | Only rule IDs are stored in `SharedPreferences`; scan content is never written |
| Zero-detector scans | The controller refuses to disable the last detector; `IsolateScanService` also falls back to the full catalogue if a set contains no known rule |
| Temp images | Captures and preprocessing temp files deleted in `finally`; stale files swept at startup |
| Gallery picks | App-cache copies deleted after OCR or code decoding |
| Decoded codes | Payloads scanned immediately; only the redacted document is rendered; no copy action exposes raw payloads |
| Stale results | Generation counter in `ScanController`; `clear()` invalidates in-flight scans |
| False "clean" verdicts | `StatusBanner` has explicit idle, scanning, clean, partial, and error states |
| Cross-source mixups | Paste and OCR scans use separate providers |
| OCR lifetime | `OcrService.dispose()` is called when the camera screen is disposed |
| Network | `INTERNET` and `ACCESS_NETWORK_STATE` removed from every merged manifest with `tools:node="remove"`; no HTTP client or telemetry in `lib/`; `web/index.html` loads no remote fonts or external resources |
| Audio/storage | `RECORD_AUDIO` and legacy storage permissions removed from every merged manifest |
| Backup | `allowBackup="false"`, `fullBackupContent="false"`, and exclusion rules for cloud backup and device transfer |
| Cleartext | `usesCleartextTraffic="false"` plus a deny-cleartext network security config |
| Policy drift | `test/no_network_policy_test.dart` scans every `lib/` source, the direct dependencies, the manifest, and the web entry for network APIs/URLs; CI runs it explicitly |

Verified on the built release and debug APKs: only `CAMERA` and the AndroidX
dynamic-receiver permission remain. `tool/assert_apk_permissions.ps1` (or the
`.sh` equivalent) fails the build if a forbidden permission reappears.

## 5. State model

`ScanState` is immutable:

| Field | Meaning |
|---|---|
| `result` | Latest completed `ScanResult`, or `null` |
| `isScanning` | An isolate scan is in flight |
| `errorCode` | Stable failure code, or `null` |

Derived getters: `findings`, `hasFindings`, `isTruncated`, `scannedCharacters`,
`hasError`.

`ScanController.scan` increments a generation counter before starting. A result
is committed only if its generation is still current, so an older keystroke can
never overwrite a newer one.

`ruleSettingsProvider` holds the enabled detector IDs:

| Field | Meaning |
|---|---|
| `Set<String>` | Rule IDs such as `aws.access_key_id` |

It restores from `SharedPreferences` (`enabled_rule_ids_v1`), drops unknown IDs,
ignores an empty stored set, refuses to disable the last active detector, and
persists only IDs. `scanServiceProvider` watches it, so changing the selection
rebuilds the service for the next scan while an in-flight scan keeps the rule set
it started with.

### Report export

`ReportExporter.toSarif` converts a `ScanResult` into SARIF 2.1.0. Each result
carries the rule ID, level, line, and span. `run.properties` carries
`scannedCharacters`, `truncated`, and rule-failure codes. Nothing in the report
is derived from raw input, so it is safe to copy to the clipboard through
`SecureClipboard.copyReport` (same 45-second clear policy as redacted text).

## 6. Dependencies

All direct dependencies are pinned exactly. Each one is local-only:

| Dependency | Purpose | Network behavior |
|---|---|---|
| `leaklens_engine` | Detection engine (path package) | None; pure Dart |
| `flutter_riverpod` | DI and state | None |
| `google_mlkit_text_recognition` | Bundled on-device OCR | No app-initiated network path |
| `google_mlkit_barcode_scanning` | Bundled on-device QR/barcode decoding | No app-initiated network path; manifest strips ML Kit's transitive INTERNET permission |
| `camera` | Camera preview/capture | None |
| `image_picker` | Gallery import | None |
| `permission_handler` | OS permission prompts | None |
| `shared_preferences` | Theme preference and enabled detector IDs | None |
| `intl` | Localization | None |

`http` appears in `pubspec.lock` only as a transitive dependency of the desktop
and web `image_picker` platform interfaces. No `lib/` source imports it, and the
Android manifest removes `INTERNET`, so it cannot open a socket on the shipped
Android build. `test/no_network_policy_test.dart` fails if a direct dependency
or import is added.

Engine development dependencies (`lints 6.1.0`, `test 1.33.0`) are pinned
exactly as well, so the engine suite is reproducible outside the app lockfile.

Typography uses the platform `serif` and `monospace` families with explicit
fallbacks. `google_fonts` was removed in Phase 5, which also removed its
transitive `jni` FFI plugin from the Linux plugin list. No font is fetched at
runtime because there is no font-fetching dependency at all.

`intl` is pinned to `0.20.2` because `flutter_localizations` pins that version in
the current Flutter SDK. Changing it breaks version solving.

## 7. Verification

Run from a path without spaces (the Flutter/Dart native-assets hook currently
fails when the project path contains spaces):

```powershell
dart format --output=none --set-exit-if-changed lib test packages/leaklens_engine/lib packages/leaklens_engine/test
flutter analyze
flutter test
cd packages/leaklens_engine
dart pub get
dart analyze
dart test
```

`test/no_network_policy_test.dart` is part of the app suite and can also be run
alone to surface air-gap drift quickly:

```powershell
flutter test test/no_network_policy_test.dart
```

After building an APK, assert its permissions:

```powershell
.\tool\assert_apk_permissions.ps1 -Apk build\app\outputs\flutter-apk\app-release.apk
```

Phase 2 results:

- `flutter analyze`: no issues
- `flutter test`: 24/24 passing
- engine `dart analyze`: no issues
- engine `dart test`: 18/18 passing
- `flutter build apk --debug` and `flutter build apk --release` both succeed
  from a space-free copy of the repository
- release and debug permission dumps contain only `CAMERA` and the AndroidX
  dynamic-receiver permission; `tool/assert_apk_permissions.ps1` passes for both
- merged manifest confirms `allowBackup=false`, `fullBackupContent=false`,
  `usesCleartextTraffic=false`, and both backup/network config resources
- the release artifact is still debug-signed

Phase 3 results:

- `flutter analyze`: no issues
- `flutter test`: 25/25 passing (new manifest policy check)
- engine `dart analyze`: no issues
- engine `dart test`: 19/19 passing (new QR source test)
- `flutter build apk --debug` and `flutter build apk --release` both succeed
  from a space-free copy of the repository
- release APK permission dump still contains only `CAMERA` and the AndroidX
  dynamic-receiver permission; `tool/assert_apk_permissions.ps1` passes
- the merged manifest has no `com.google.mlkit.vision.DEPENDENCIES` entry; ML
  Kit OCR and barcode models are bundled via `com.google.mlkit:*` artifacts
- release APK size grew from 87.7 MB to 102.3 MB because the bundled barcode
  model is now packaged
- the release artifact is still debug-signed

Phase 4 results:

- detector catalogue grew from 12 to 26 rules (OpenAI, Anthropic, Azure
  Storage, Twilio, SendGrid, npm, PyPI, GitLab, Discord webhook, Telegram bot,
  Shopify, DigitalOcean, Hugging Face, Groq)
- `flutter analyze`: no issues
- `flutter test`: 39/39 passing (SARIF export, detector settings, rule
  filtering, and detector-catalogue widget checks added)
- engine `dart analyze`: no issues
- engine `dart test`: 19/19 passing; the token-family matrix covers every new
  rule
- `flutter build apk --debug` and `flutter build apk --release` both succeed
  from a space-free copy of the repository
- release APK is 102.8 MB; release and debug permission dumps still contain
  only `CAMERA` and the AndroidX dynamic-receiver permission;
  `tool/assert_apk_permissions.ps1` passes for both
- the release artifact is still debug-signed
- unverified on device: detector toggles across process death, clipboard SARIF
  paste, and TalkBack announcements for the new switches (see
  `docs/MANUAL_TESTS.md` §11–12)

Phase 5 results (THE REDACTION BUREAU):

- The cyberpunk/glass surface was replaced with a light-first editorial system:
  warm paper and ink, hard offset shadows, square corners, typewriter mono
  labels, and serif headings. The dark palette is a "night archive" variant,
  not the default. Legacy `NeoColors` field names are retained as palette
  aliases so no call site depends on the old visual meaning.
- `lib/theme/neo_theme.dart` is the single source of truth for palette,
  typography, and hard-shadow tokens. `lib/widgets/bureau_motifs.dart` provides
  the shared `BureauSectionHeader`, `BureauPaper`, `BureauStamp`, and
  `BureauPerforation` primitives used by every screen.
- The masthead is a registry header and the bottom bar is a numbered file-tab
  rail. Below 420 dp the version and `ON-DEVICE` stamps collapse into a single
  privacy button so the masthead keeps its action without overflowing.
- Sticker labels, buffer headers, camera hints, finding headers, and detector
  rows use bounded/flexible text so 200% font scaling cannot overflow.
- `google_fonts` was removed; the lockfile no longer contains it or `jni`.
- `flutter analyze`: no issues
- `flutter test`: 40/40 passing (new 360 dp / 200% text responsive test that
  covers the paste buffer, a detected finding, and the detector catalogue)
- engine `dart analyze`: no issues
- engine `dart test`: 19/19 passing
- `flutter build apk --debug` and `flutter build apk --release` both succeed
  from a space-free copy of the repository
- release APK is 101.0 MB (down from 102.8 MB after removing `google_fonts`)
- release and debug permission dumps still contain only `CAMERA` and the
  AndroidX dynamic-receiver permission; `tool/assert_apk_permissions.ps1`
  passes for both
- the release artifact is still debug-signed
- unverified on device: palette legibility on OLED/low-brightness panels,
  TalkBack reading order for the new stamps, and the actual 360 dp rendering on
  hardware (the responsive test runs in the widget test harness)

Phase 6 results (brand system):

- The brand mark is an ink lens/aperture with a redaction bar. Its geometry is
  defined once in `tool/generate_brand_assets.py` (1024-unit design space:
  outer ring r=330/w=44, inner ring r=178/w=26, six square-capped spokes, bar
  x=150..874 y=470..554 with a 20-unit ink stroke). `lib/widgets/leaklens_mark.dart`
  draws the same geometry as an in-app `CustomPainter`, used by the masthead and
  the privacy shield.
- SVG masters live in `assets/brand/` and raster exports in
  `assets/brand/generated/`. The generator also writes every Android legacy,
  round, adaptive, and monochrome launcher asset, the vector splash, both
  launch backgrounds, the Android 12 splash style, every iOS AppIcon and
  LaunchImage size, and the web favicon/PWA icons.
- The Android manifest now declares `android:roundIcon`, and legacy
  `ic_launcher_round.png` files exist for API 25 before adaptive icons apply.
- The iOS launch storyboard uses the Bureau paper background instead of white.
- `web/index.html` no longer loads Google Fonts or makes any external request;
  the loading sheet is paper/ink with no webfont and no gradient. This removes
  the last network reference in the repository. `web/manifest.json` uses
  `#F2EBDD` for both `background_color` and `theme_color`.
- `test/brand_assets_test.dart` adds 38 checks: SVG purity and geometry, PNG
  dimensions read from IHDR, Android density/adaptive/monochrome coverage,
  round icon and splash wiring, iOS AppIcon/LaunchImage coverage and paper
  storyboard, and the web no-remote-font/manifest/favicon rules.
- `docs/BRAND.md` records the mark geometry, palette, typography, asset
  inventory, usage rules, and verification.
- `flutter analyze`: no issues
- `flutter test`: 78/78 passing
- engine `dart analyze`: no issues
- engine `dart test`: 19/19 passing
- `flutter build apk --debug` and `flutter build apk --release` both succeed
  from a space-free copy of the repository
- release APK is 101.0 MB (unchanged from Phase 5; launcher assets are
  negligible next to the bundled ML Kit models)
- release and debug permission dumps still contain only `CAMERA` and the
  AndroidX dynamic-receiver permission; `tool/assert_apk_permissions.ps1`
  passes for both
- the release artifact is still debug-signed
- unverified on device: launcher masks and themed icons, Android 12 splash
  rendering, and the in-app mark at extreme font scales; iOS icon/splash
  rendering is unverified without macOS/Xcode

Phase 7 results (test hardening):

- `SeverityPresentation` no longer hard-codes cyberpunk colours; severity
  accents resolve from the active `NeoColors` palette (`colorFor` /
  `backgroundColorFor`). Light and dark palettes are covered by
  `test/severity_presentation_test.dart`.
- New widget suites cover the status banner state machine (idle, scanning,
  clean, partial, error, singular/plural counts, copy stamp), the severity
  filter bar (counts, selection, disabled empty severities), and the privacy
  shield (sealed copy, opaque cover in both palettes, no scan content).
- `test/no_network_policy_test.dart` inspects every `lib/` Dart source, the
  direct dependencies, the Android manifest and network policy, and the web
  entry point for network APIs, remote URLs, and forbidden permissions.
- `packages/leaklens_engine/test/catalogue_test.dart` guards unique namespaced
  rule IDs, actionable metadata, immutability, determinism, benign-text
  behaviour, and full redaction for every one of the 26 rules.
- `flutter analyze`: no issues
- `flutter test`: 112/112 passing
- engine `dart analyze`: no issues
- engine `dart test`: 55/55 passing

Phase 8 results (CI/CD):

- `.github/workflows/build-and-release.yml` now runs, on every push and pull
  request: format check, app analyze, app tests with coverage, engine analyze,
  engine tests, and an explicit air-gap policy test.
- On non-PR builds it compiles the release APK, asserts the package name
  (`com.leaklens.leak_lens`), version code `2`, version name `1.1.0`, and runs
  `tool/assert_apk_permissions.sh` against the built artifact before uploading
  it. Tags matching `v*` publish the APK as a GitHub Release.
- Flutter `3.44.6` and Java `17` are pinned in the workflow. Engine development
  dependencies are pinned in `packages/leaklens_engine/pubspec.yaml`.
- The workflow YAML parses successfully and every command was run locally; the
  GitHub-hosted execution itself is recorded in `docs/REPORT.md` as a remote
  verification item until the branch is pushed.

Phase 9 results (documentation and final delivery):

- `README.md` now matches the shipped toolchain (Flutter 3.44.6, Dart 3.12.2,
  minSdk 24), removes the unsupported local-LLM claim, distinguishes the
  transitive `http` package from an app network path, and documents the
  debug-signing status.
- `docs/REPORT.md` records the phase inventory, exact test counts, APK size,
  SHA-256, package/version, permission dump, merged-manifest flags, CI design,
  security model, and every unverified item.
- The final release APK is built from a space-free copy and re-checked with
  `tool/assert_apk_permissions.ps1`; see the report for the artifact hash.
- No app code changed in this phase, so the Phase 7/8 test counts and APK
  package/version remain the final evidence.

## 8. Unverified in this environment

- Camera permission flow, preview lifecycle, ML Kit OCR/barcode inference, and
  memory/thermal behavior on a real Android device (no `adb`/emulator).
- QR and barcode decoding accuracy across formats, lighting, and screen types.
- Live AR overlay; deferred as documented in §3 and not claimed.
- iOS build and camera behavior (no macOS/Xcode).
- Building directly from the original OneDrive path that contains spaces. The
  `objective_c` native-assets hook splits the path and fails; a real copy at a
  space-free path (used above) is required in this environment.
- Runtime network egress. No packet capture was performed; the OS now has no
  INTERNET permission to grant, but traffic was not observed on a device.
- GitHub-hosted CI execution. The workflow is validated locally (YAML parse plus
  every command), but its first remote run happens only after the branch is
  pushed.
- Production signing (the current release artifact is debug-signed).
