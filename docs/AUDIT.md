# LeakLens — Phase 0 Security & Architecture Audit

**Audit date:** 2026-11-03
**Repository:** `MoulendraBalaji/LeakLens`
**Commit audited:** `ba947c1` (`main`, clean working tree)
**App version:** `1.1.0+2`
**Audit type:** Read-only static review + build-artifact inspection. No source changes were made during this phase.

---

## 1. Scope and method

Reviewed:

- All Dart sources under `lib/` and `test/`
- Android manifests, Gradle configuration, ProGuard rules, launcher assets
- iOS `Info.plist`, project files, assets
- Web shell and PWA metadata
- GitHub Actions workflow
- `pubspec.yaml` / `pubspec.lock`
- `README.md`, `LICENSE`, `analysis_options.yaml`
- The built release APK at `build/app/outputs/flutter-apk/app-release.apk`
- Android manifest merger reports under `build/app/outputs/logs/`

Verification tools used:

| Check | Command | Result |
|:--|:--|:--|
| Static analysis | `flutter analyze` | **0 issues** |
| Test suite | `flutter test` | **21/21 passing** |
| APK permissions | `aapt2 dump permissions app-release.apk` | See C-01 |
| APK signature | `apksigner verify --print-certs app-release.apk` | v2 only, **debug certificate** |
| Manifest provenance | `build/app/outputs/logs/manifest-merger-release-report.txt` | INTERNET added by `transport-backend-cct` |

Environment: Flutter 3.47.2, Dart 3.13.2, Java 24.0.2, Windows. **No Android device or emulator was available** (`adb` not found), so runtime behaviour could not be exercised. See §8.

### Severity legend

| Severity | Meaning |
|:--|:--|
| **Critical** | Breaks a stated non-negotiable guarantee, or exposes raw secrets to a realistic attacker/observer. Must be fixed before any release. |
| **High** | Serious security, correctness, or reliability defect; likely to cause harm in normal use. |
| **Medium** | Weakens defence-in-depth, creates false confidence, or causes significant UX/maintenance harm. |
| **Low** | Hygiene, documentation, accessibility polish, or minor correctness. |
| **Info** | Observation or positive finding. |

---

## 2. Executive summary

LeakLens has a solid core idea and a working detector prototype, but **the current release does not deliver the security properties it advertises**. The two headline claims — "air-gapped / zero network" and "zero disk caching of raw secrets" — are both false in the shipped APK, and the redaction feature leaks enough of each secret to be unsafe for its stated purpose of sharing.

| # | Headline issue | Severity |
|:--|:--|:--|
| C-01 | Release APK contains `INTERNET` + `ACCESS_NETWORK_STATE`, merged from ML Kit's `datatransport` dependency | **Critical** |
| C-02 | Raw OCR text, raw matched secrets, and raw context lines are rendered, selectable, and copyable | **Critical** |
| C-03 | No `FLAG_SECURE`; secrets appear in app-switcher thumbnails and screenshots | **Critical** |
| C-04 | Preprocessed images are written to `Directory.systemTemp` and never deleted; captured images retained | **Critical** |
| C-05 | Debug/profile builds add `INTERNET`; release requests `RECORD_AUDIO` and storage permissions it does not need | **Critical** |
| H-01 | Redaction preserves 4 prefix + 4 suffix characters (2+2 for 8-char secrets) | **High** |
| H-02 | Redaction is UTF-16 code-unit based and can split surrogate pairs | **High** |
| H-03 | PEM redaction destroys block structure/newlines | **High** |
| H-04 | Overlapping findings are dropped rather than merged | **High** |
| H-05 | Scanning runs synchronously on the UI isolate with no input cap or time budget | **High** |
| H-06 | Lazy/unbounded regex + O(n²) line lookup | **High** |
| H-07 | Entropy/key-name heuristics produce avoidable false positives and negatives | **High** |
| H-08 | ML Kit recognizer and image codecs are never/partially disposed | **High** |
| H-09 | Camera lifecycle disposes without nulling and can race on resume | **High** |
| H-10 | Exception text is shown in the UI and `debugPrint`ed | **High** |
| H-11 | Android backup/data-extraction and cleartext are not disabled | **High** |
| H-12 | Release is debug-signed and unminified; CI publishes it | **High** |
| H-13 | CI uses tag-pinned actions, over-broad permissions, and no security gates | **High** |
| H-14 | iOS lacks camera/photo usage strings and a Podfile | **High** |

**Bottom line:** Phase 1 should not build new features on top of this code. The engine, the secret-handling model, and the Android manifest must be re-founded first. Phases 2–9 as originally scoped are achievable, but the plan must treat C-01…C-05 and H-01…H-04 as release blockers.

---

## 3. Critical findings

### C-01 — Release APK ships `INTERNET` and `ACCESS_NETWORK_STATE`

**Evidence**

- Source manifest explicitly says INTERNET is excluded: `android/app/src/main/AndroidManifest.xml:7-8`.
- `aapt2 dump permissions build/app/outputs/flutter-apk/app-release.apk` returns:
  - `android.permission.INTERNET`
  - `android.permission.ACCESS_NETWORK_STATE`
  - `android.permission.CAMERA`
  - `android.permission.RECORD_AUDIO`
  - `android.permission.READ_EXTERNAL_STORAGE`
  - `android.permission.WRITE_EXTERNAL_STORAGE` (maxSdk 28)
- The merged release manifest contains the permission: `build/app/intermediates/merged_manifests/release/processReleaseManifest/AndroidManifest.xml`.
- The merger report attributes it precisely:
  - `uses-permission#android.permission.INTERNET` — **ADDED from `com.google.android.datatransport:transport-backend-cct:2.3.3`**
  - `uses-permission#android.permission.ACCESS_NETWORK_STATE` — **ADDED from `androidx.media3:media3-common:1.9.0`** and merged from `transport-backend-cct` / `transport-runtime`.
- `google_mlkit_text_recognition 0.17.1` pulls in Play Services ML Kit components (`com.google.android.gms:play-services-mlkit-text-recognition`), Firebase components, and `datatransport`. The manifest also declares `com.google.mlkit.vision.DEPENDENCIES=ocr` (`android/app/src/main/AndroidManifest.xml:15-17`), which asks Play Services to install the OCR module at runtime — a download, not a bundled model.

**Impact**

The OS no longer blocks outbound sockets. The app *can* make network requests, and third-party SDK code with network capability is linked in. Every user-facing claim of "air-gapped", "zero network permissions", and "physically impossible to exfiltrate" is therefore false for the shipped artifact (`README.md:5,14,52,143-147`; `lib/dialogs/trust_dialog.dart:100-113`; `lib/widgets/neo_app_bar.dart:137-145`; `lib/screens/camera_scan_screen.dart:316`).

**Fix plan**

1. Replace the Play-Services-backed ML Kit integration with the fully bundled `com.google.mlkit:text-recognition` artifact (no `play-services-mlkit-*`, no `datatransport`, no Firebase).
2. Remove the `com.google.mlkit.vision.DEPENDENCIES` meta-data unless the chosen artifact genuinely requires module download; if it does, the "bundled" claim must be removed.
3. Add explicit manifest removal rules so transitive manifests cannot reintroduce permissions:
   ```xml
   <uses-permission android:name="android.permission.INTERNET" tools:node="remove" />
   <uses-permission android:name="android.permission.ACCESS_NETWORK_STATE" tools:node="remove" />
   ```
   with `xmlns:tools="http://schemas.android.com/tools"`.
4. Add a CI assertion that fails the build if `aapt2 dump permissions` on the release APK contains `INTERNET` or `ACCESS_NETWORK_STATE`.
5. Re-audit the resolved dependency graph (`./gradlew app:dependencies`) and document every transitive network-capable library.

---

### C-02 — Raw secrets are rendered, selectable, and copyable

**Evidence**

- OCR results screen renders the **entire raw OCR text** in a `SelectableText`: `lib/screens/camera_scan_screen.dart:624-627`.
- Finding card exposes the **raw matched secret** through an unmask toggle: `lib/widgets/finding_card.dart:132-139` (`_isUnmasked ? finding.matchedText : finding.redactedText`) and `:144-165`.
- Finding card renders the **raw source context line** unconditionally: `lib/widgets/finding_card.dart:201-213` (`'SRC: ${finding.contextLine}'`). The context line is the full original line, which contains the secret.
- The paste editor keeps the raw secret in a `TextField` with default autocorrect, suggestions, and autofill: `lib/screens/paste_scan_screen.dart:304-326`.
- Clipboard is read directly into that field: `lib/screens/paste_scan_screen.dart:144-150`.
- The model stores `matchedText` as a plain `String`: `lib/models/finding.dart:57`.

**Impact**

Secrets are visible on screen, selectable, copyable, and may be learned by the keyboard/IME or retained in autofill history. Any shoulder-surf, screen recording, or accessibility-service read exposes them. This directly violates the "raw secrets never persist/log/screenshot/clipboard" constraint.

**Fix plan**

- Introduce a `SecretValue` type that wraps the raw value and only exposes it through an explicit, audited API (e.g. `reveal()`), never via `toString()`, and never in `==`/`hashCode`/logging.
- Store only redacted text in the presentation model. The raw value lives only for the lifetime of one scan and is discarded after findings are produced.
- Remove the unmask toggle, or gate it behind biometric confirmation + `FLAG_SECURE` + a timed re-mask. Default must be masked.
- Redact `contextLine` before it reaches the widget (replace the detected span with the mask).
- Disable `autocorrect`, `enableSuggestions`, `enableIMEPersonalizedLearning`, and autofill for the secret input; use `obscureText` where practical.
- Add a leak-regression test that asserts no widget in the tree contains a raw fixture secret.

---

### C-03 — No `FLAG_SECURE`; screenshots and app-switcher thumbnails expose secrets

**Evidence**

- `MainActivity.kt` is a bare `FlutterActivity` (`android/app/src/main/kotlin/com/leaklens/leak_lens/MainActivity.kt:1-3`).
- No `FLAG_SECURE` usage anywhere in `lib/`, `android/`, or `ios/` (grep: 0 matches).
- No lifecycle privacy screen; `didChangeAppLifecycleState` only manages the camera (`lib/screens/camera_scan_screen.dart:59-67`).

**Impact**

Android captures the current screen for the recents thumbnail and allows screenshots/screen recording. A screen full of secrets becomes a persistent image in the system UI. This is one of the most common real-world leak paths for a scanning app.

**Fix plan**

- Set `WindowManager.LayoutParams.FLAG_SECURE` on the Flutter activity (platform channel or a small Kotlin plugin), at least while a scan result is on screen.
- On iOS, add a privacy overlay/blur on `applicationWillResignActive` and consider `UITextField`-based secure display for sensitive views.
- Add a "privacy shield" widget that covers content when `AppLifecycleState.inactive/paused`.
- Document that `FLAG_SECURE` also blocks screenshots — an intentional trade-off.

---

### C-04 — Temp images and captured images persist on disk

**Evidence**

- `ImagePreprocessor.enhanceForOcr` writes a PNG to `Directory.systemTemp` and returns the path: `lib/services/image_preprocessor.dart:60-64`.
- Nothing deletes that file. The only cleanup is disposing `ui.Image` objects (`:67-68`), not the file.
- The captured original path is stored in state and shown as a preview: `lib/screens/camera_scan_screen.dart:39,187,571-579`.
- Gallery picks come from `ImagePicker` (`:152-159`) and the original file is retained.
- The camera plugin's `takePicture()` writes its own file (`:144-145`).

**Impact**

Raw images of terminals, credentials, and private screens remain on disk after the app closes. On a shared/lost device, or via backup, this is a direct secret leak. The README claim "zero disk caching of raw secrets" (`README.md:145`) and the trust dialog claim "All scanned credentials vanish when the app closes" (`lib/dialogs/trust_dialog.dart:103-104`) are false.

**Fix plan**

- Prefer `InputImage.fromBytes` so no intermediate file is needed. If ML Kit requires a path, write to the app cache directory, delete in a `finally` block, and sweep the cache on startup.
- Delete captured originals after OCR, or avoid writing them at all by processing the `XFile` bytes in memory.
- Do not display the raw image in results; display a redacted thumbnail or no image.
- Add a startup sweep for `leaklens_ocr_*` files (including the legacy system temp location).
- State honestly that deletion is best-effort on flash storage; do not claim forensic erasure.

---

### C-05 — Debug/profile builds are not air-gapped; release requests unnecessary permissions

**Evidence**

- `android/app/src/debug/AndroidManifest.xml:6` and `android/app/src/profile/AndroidManifest.xml:6` both add `android.permission.INTERNET`.
- The merged release manifest includes `RECORD_AUDIO`, `READ_EXTERNAL_STORAGE`, and `WRITE_EXTERNAL_STORAGE` (maxSdk 28), injected by the camera/image-picker plugins even though `enableAudio: false` is set (`lib/screens/camera_scan_screen.dart:95`).
- The release manifest has no `tools:node="remove"` for any of these.

**Impact**

Debug/profile builds can exfiltrate; if a debug build is ever distributed for testing, the air-gap claim is false there too. In release, asking for microphone and storage permissions on a "privacy" app is a serious trust and Play-policy problem.

**Fix plan**

- Keep INTERNET only in debug/profile, and document that development builds are not air-gapped.
- Remove `RECORD_AUDIO` and legacy storage permissions with `tools:node="remove"` in the main manifest.
- Prefer the Photo Picker (`image_picker` modern API) so no storage permission is needed.
- Add a permission allow-list assertion in CI for both debug and release variants.

---

## 4. High findings

### H-01 — Redaction reveals 4+4 characters (2+2 for 8-char secrets)

**Evidence:** `lib/models/finding.dart:103-121`. For `text.length > 8`, it returns `prefix(4) + '•' * (len-8) + suffix(4)`. For `5..8`, it returns first char + bullets + last char.

**Impact:** The "safe to share" redacted document leaks a meaningful fingerprint. For an AWS key ID (`AKIA…`), the prefix is constant and the suffix narrows the keyspace. For short passwords, 2 of 8 characters are exposed. The existing tests actively assert this unsafe behaviour (`test/scanner_service_test.dart:26-39,51,173-174`).

**Fix plan:** Length-aware policy with a safe default:
- `length <= 12` → full mask (no characters revealed).
- `length > 12` → full mask by default; offer an optional non-reversible fingerprint (first 4 hex chars of SHA-256) for identification.
- Never reveal suffix characters.
- Update all tests; add property tests over lengths 0–128.

### H-02 — UTF-16 offsets can split surrogate pairs and combining sequences

**Evidence:** `Finding.redactSnippet` uses `String.substring` on code units (`lib/models/finding.dart:105-121`); `generateRedactedDocument` slices by `startIndex/endIndex` (`lib/services/scanner_service.dart:406-425`); line/context helpers use code-unit indices (`:112-124`).

**Impact:** Emoji, CJK, and other astral-plane characters can be cut in half, producing invalid text and potentially leaving a partial secret in the output.

**Fix plan:** Compute findings on rune/grapheme boundaries (`package:characters`), or operate on `Match` objects and validate boundaries. Add tests with emoji, CJK, and combining marks around secrets.

### H-03 — PEM redaction destroys structure

**Evidence:** The private-key regex captures the whole block (`lib/services/scanner_service.dart:44-45`), and the whole block is replaced by `redactedText` (`:251-266`, `:406-425`). `redactedText` collapses internal newlines into a single line of bullets.

**Impact:** The "non-destructive, preserves formatting" promise (`README.md:106-110`) fails for the highest-value finding type. The output is no longer a valid PEM-shaped document, and the `BEGIN`/`END` markers are partially revealed.

**Fix plan:** Replace only the base64 body (or each body line), preserve `-----BEGIN …-----` and `-----END …-----` and line structure. Add a golden test.

### H-04 — Overlapping findings are dropped, not merged

**Evidence:** `lib/services/scanner_service.dart:378-396` sorts by start index and discards any finding that overlaps an earlier one. Which finding survives depends on detector order, not severity or specificity.

**Impact:** A high-entropy env finding can suppress a more specific vendor finding (or vice versa), producing false negatives and unstable results.

**Fix plan:** Merge overlapping spans into a canonical finding: union the span, keep the highest severity, preserve the most specific type, and record contributing rule IDs. Deterministic tie-break rules. Add overlap-matrix tests.

### H-05 — Scanning blocks the UI isolate; no input cap or time budget

**Evidence:** `ScannerService.scanText` is synchronous (`lib/services/scanner_service.dart:104-397`). The paste screen calls it directly after a 300 ms debounce (`lib/screens/paste_scan_screen.dart:92-103`); the camera screen calls it on the UI isolate after OCR (`lib/screens/camera_scan_screen.dart:183`). There is no maximum input length, no per-rule timeout, and no isolate.

**Impact:** Large pastes or adversarial input freeze the UI (ANR), drain battery, and can be used as a local denial of service. The "instant" UX degrades unpredictably.

**Fix plan:** Move the pure-Dart engine into a long-lived isolate (or `Isolate.run`) with a bounded input size (e.g. 1 MiB, with an explicit UI message), per-rule time budgets, cancellation, and progress reporting. Add benchmarks and a ReDoS fuzz suite.

### H-06 — Lazy/unbounded regex and O(n²) line lookup

**Evidence:**
- `_privateKeyBlockRegex` uses `[\s\S]*?` (`lib/services/scanner_service.dart:44-45`).
- `_dbUriCandidateRegex` uses `\S+` (`:54-56`).
- `_bearerTokenRegex` and `_envLineRegex` are unbounded (`:59-66`).
- `getLineNumber` calls `text.substring(0, index)` and counts newlines for every finding (`:112-116`); `getContextLine` scans backwards/forwards per finding (`:119-124`).

**Impact:** Quadratic behaviour on many findings, and potential catastrophic backtracking on crafted input. OCR output of a large screen can easily be tens of thousands of characters.

**Fix plan:** Precompute a line-start index once per scan; cap quantifiers; anchor patterns; avoid nested unbounded groups; run the fuzz/ReDoS suite; benchmark 1 KB / 100 KB / 1 MB inputs.

### H-07 — Entropy and key-name heuristics are noisy

**Evidence:**
- `_sensitiveKeyNameRegex` is substring-based (`lib/services/scanner_service.dart:69-71`), so it matches `MONKEY`, `TOKENIZER`, `AUTHOR`, `KEYBOARD`, `PUBLIC_KEY` (maybe intended), etc.
- Entropy uses fixed 3.5/4.2 thresholds and only `val.length >= 12` (`:344-376`), with no charset normalisation, no placeholder exclusion, and no per-charset calibration.
- It scans only single-line `KEY=VALUE` (`:64-66`).

**Impact:** False positives erode trust ("SAFE TO PUSH" becomes meaningless); false negatives miss hex/base64 secrets and multi-line values.

**Fix plan:** Tokenise key names on separators and match whole segments; maintain an explicit allow-list/deny-list; calibrate entropy by charset; exclude placeholders (`example`, `xxxx`, `changeme`, `dummy`, `<...>`); add positive/negative fixtures per rule (5+ / 5−).

### H-08 — ML Kit recognizer and image resources leak

**Evidence:**
- `OcrService` is a singleton with a lazily created `TextRecognizer` (`lib/services/ocr_service.dart:6-15`); `dispose()` exists (`:30-33`) but is never called anywhere (grep: only definition).
- `ImagePreprocessor` disposes `image` and `outImage` only on the success path (`lib/services/image_preprocessor.dart:67-68`); `codec` and `picture` are never disposed, and the `throw` at `:58` skips cleanup.

**Impact:** Native memory growth and eventual crashes after repeated scans; camera preview can fail after several captures.

**Fix plan:** Make OCR lifecycle-owned by the scan session; call `close()` in `finally`; wrap preprocessing in `try/finally` and dispose `codec`, `picture`, `image`, `outImage` on every path. Add a leak/stress test.

### H-09 — Camera lifecycle bugs

**Evidence:** `dispose()` calls `_cameraController?.dispose()` but never nulls it (`lib/screens/camera_scan_screen.dart:52-57`). `didChangeAppLifecycleState` disposes on `inactive` but leaves the stale reference (`:59-67`); `resumed` calls `_initCamera()` which can race with an in-flight init, and `_isCameraInitialized` is not reset. `_initCamera` also requests permission before checking whether a camera exists (`:69-90`).

**Impact:** "Controller already initialized", black preview, use-after-dispose, and permission prompts on devices with no camera.

**Fix plan:** Null the controller after dispose; reset flags; use a generation token / single-flight guard; check `availableCameras()` before requesting permission; await disposal before re-init.

### H-10 — Exception text shown in the UI and logged

**Evidence:** `lib/screens/camera_scan_screen.dart:105-112,146-149,160-163,193-196`; `lib/services/ocr_service.dart:23-25`. UI strings interpolate `$e`.

**Impact:** Leaks file paths, plugin internals, and potentially text fragments to the screen; poor UX; makes localization impossible.

**Fix plan:** Introduce sealed typed failures (`ScanFailure.cameraUnavailable`, `.permissionDenied`, `.ocrFailed`, `.inputTooLarge`, …), map to localized messages, and log only non-sensitive codes in debug builds.

### H-11 — Android backup and cleartext are not disabled

**Evidence:** `android/app/src/main/AndroidManifest.xml:10-13` has no `android:allowBackup="false"`, `android:dataExtractionRules`, `android:fullBackupContent`, `android:usesCleartextTraffic="false"`, or `android:networkSecurityConfig`.

**Impact:** App data (including `SharedPreferences`, and any future cache) can be included in cloud/adb backups. Without a network security config, cleartext is not explicitly denied.

**Fix plan:** Add `allowBackup="false"`, `fullBackupContent="false"`, `dataExtractionRules` for API 31+, `usesCleartextTraffic="false"`, and a `network_security_config.xml` that denies cleartext for all domains. Add a manifest assertion test.

### H-12 — Release is debug-signed and unminified

**Evidence:** `android/app/build.gradle.kts:32-44` uses `signingConfigs.getByName("debug")`, `isMinifyEnabled = false`, `isShrinkResources = false`. `apksigner` reports cert DN `C=US, O=Android, CN=Android Debug`, v2 only.

**Impact:** The APK cannot be published or upgraded securely; it is larger and slower; R8 is disabled despite a previous R8-related crash fix (commit `6de1c02`).

**Fix plan:** Add a real signing config fed by CI secrets / a local keystore (never committed); enable R8 + resource shrinking with a minimal, tested keep-rule set; add an instrumented smoke test that exercises ML Kit after minification; verify with `apksigner`.

### H-13 — CI supply-chain and security gaps

**Evidence:** `.github/workflows/build-and-release.yml`
- Global `permissions: contents: write` (`:12-13`).
- Actions pinned by tag, not SHA: `actions/checkout@v4` (`:21,50,84`), `actions/setup-java@v4` (`:24,53`), `subosito/flutter-action@v2` (`:30,59`), `actions/upload-artifact@v4` (`:71`), `actions/download-artifact@v4` (`:87`), `softprops/action-gh-release@v2` (`:93`).
- No `dart format --set-exit-if-changed`, no coverage threshold, no `flutter analyze --fatal-infos`, no permission assertion, no OSV/dependency audit, no secret scan, no license scan, no SBOM, no checksums.
- `flutter build apk --release` (`:68`) produces a debug-signed artifact that is then published (`:92-98`).

**Impact:** Supply-chain risk, silent regressions, and distribution of an unsigned-for-production binary.

**Fix plan:** Pin every action to a full commit SHA; scope permissions per job (`contents: read` by default, `contents: write` only on the release job); add format/analyze/coverage/security/permission/SBOM/checksum gates; build with a real signing key from secrets; attach `SHA256SUMS` and an SBOM.

### H-14 — iOS cannot access the camera; build parity unverified

**Evidence:** `ios/Runner/Info.plist:1-70` has no `NSCameraUsageDescription` and no `NSPhotoLibraryUsageDescription`. There is no `ios/Podfile` in the repository. `camera_avfoundation` and `image_picker_ios` are resolved in the lockfile.

**Impact:** Accessing the camera without a usage string crashes the app on iOS; App Store review rejects it. The iOS target has never been built here.

**Fix plan:** Add honest usage strings (and `NSPhotoLibraryAddUsageDescription` if saving), add the Podfile, and verify a macOS build. Document iOS as "unverified" until then.

---

## 5. Medium findings

### M-01 — Font strategy contradicts the no-network principle

`lib/main.dart:11-12` disables runtime fetching, but no font assets are declared (`pubspec.yaml:76-94`), so `google_fonts` silently falls back to system fonts. If fetching is ever re-enabled, it will hit the network. The web shell loads Google Fonts from `fonts.googleapis.com` / `fonts.gstatic.com` (`web/index.html:36-39`). **Fix:** bundle the font files as assets, remove `google_fonts`, remove remote links, and add a test that no `http(s)` font URL exists.

### M-02 — README, UI, and trust dialog make false or unverifiable claims

- "physically impossible … to exfiltrate" (`README.md:52`) — false given C-01.
- "zero disk caching of raw secrets" (`README.md:145`) — false given C-04.
- "Local Gemma / MediaPipe Ready" (`README.md:127`) — only a prompt-builder string exists (`lib/services/risk_explainer_service.dart:78-88`); no model or inference.
- "scraped … in under 2.4 seconds" (`README.md:71`) — unsourced.
- v1.0 links (`README.md:16,289-293`) while the app is `1.1.0+2` (`pubspec.yaml:19`).
- Architecture filenames are stale: `terminal_theme.dart`, `floating_nav_bar.dart`, `terminal_app_bar.dart` (`README.md:189-195`) do not exist.
- "API level 21" (`README.md:224`) vs resolved `minSdk 24`.
- "Dart SDK ^3.13.2" (`README.md:223`) vs `pubspec.yaml:22` `^3.12.2`.
- "no Firebase Analytics" (`README.md:146`) while Firebase components are linked.
- Trust dialog claims "zero network permissions" (`lib/dialogs/trust_dialog.dart:100-102`) and "vanish when the app closes" (`:103-104`).
- In-app "100% on-device · ML Kit · Zero network" (`lib/screens/camera_scan_screen.dart:316`).

**Fix:** rewrite claims to match verified behaviour; add a "Claims & evidence" table; mark unshipped ideas as roadmap.

### M-03 — Metadata and version drift

`pubspec.yaml:2` still says "A new Flutter project."; `pubspec.yaml:22` `^3.12.2`; `compileSdk = 37`, `minSdk = flutter.minSdkVersion` (24), `targetSdk = flutter.targetSdkVersion` (36) (`android/app/build.gradle.kts:9,22-23`); version badge is hardcoded `v1.1` (`lib/widgets/neo_app_bar.dart:88`) while the package is `1.1.0+2`. **Fix:** single source of truth for version, real description, aligned SDK docs.

### M-04 — No localization or accessibility layer

All UI strings are hardcoded English. Icons lack `Semantics` labels in the camera controls (`lib/screens/camera_scan_screen.dart:339-363,366-407,410-451`). Severity is conveyed by colour and icon, but not always by text. No RTL, large-text, or contrast tests. **Fix:** `gen-l10n` with ARB files, `Semantics` on every icon-only control, text labels alongside colour, large-font and RTL golden tests.

### M-05 — No layered architecture; Flutter types leak into the model

`lib/models/finding.dart:1` imports `package:flutter/material.dart` for `Color`/`IconData`; the scanner is a singleton (`lib/services/scanner_service.dart:8-10`); screens call services directly. This makes the engine untestable in pure Dart and blocks isolate use. **Fix:** extract `packages/leaklens_engine` (pure Dart), immutable domain models, presentation mapping for colours/icons, Riverpod providers for DI.

### M-06 — Detector coverage and correctness gaps

Missing common providers: Azure, OpenAI/Anthropic, npm, PyPI, SendGrid, Twilio, Discord, Telegram, Heroku, Shopify, Square, Mailgun, Datadog, DigitalOcean, Cloudflare, GCP service-account JSON, HTTP Basic auth, `ASIA` temporary AWS keys. JWT detection only matches `eyJ` headers. Bearer tokens exclude `+`/`=`. Env parsing is single-line only. **Fix:** declarative rule catalogue with per-rule fixtures and severity/explanation metadata.

### M-07 — Unstable widget keys and missing model equality

`ValueKey('${f.type}_${f.startIndex}')` (`lib/screens/paste_scan_screen.dart:356-359`, `lib/screens/camera_scan_screen.dart:644-647`) can collide across documents and causes unnecessary rebuilds. `Finding` has no `==`/`hashCode`. **Fix:** stable finding IDs, value equality, keyed lists.

### M-08 — Clipboard handling is unsafe

`Clipboard.setData` copies the redacted document with no auto-clear, no Android 13 sensitive flag, and no warning on older versions (`lib/screens/paste_scan_screen.dart:105-133`; `lib/widgets/finding_card.dart:169-182`). **Fix:** mark clip as sensitive via platform channel on Android 13+, auto-clear after a short timeout where supported, warn otherwise, and never copy raw text.

### M-09 — No privacy screen on background

Only camera lifecycle is handled. **Fix:** cover content on `inactive/paused`, combined with C-03.

### M-10 — No data-retention policy or secure-storage strategy

`SharedPreferences` stores only the theme (`lib/main.dart:14-17,54-60`), which is fine, but there is no documented policy for future caches or scan history. **Fix:** document "no scan history by default"; if history is added, use encrypted storage with explicit retention controls.

### M-11 — Permission UX is incomplete

Permission is requested before checking camera availability (`lib/screens/camera_scan_screen.dart:69-90`); denied vs permanently denied is not distinguished; the "GRANT PERMISSION" button always opens settings (`:261-269`). **Fix:** check hardware first, use `PermissionStatus.permanentlyDenied`, show rationale, offer in-app retry.

### M-12 — Test suite is far below production grade

Only two test files. The engine tests assert unsafe redaction (`test/scanner_service_test.dart:26-39`). No detector 5+/5− matrices, no fuzz/ReDoS tests, no golden tests, no leak-regression tests, no permission assertion, no isolate test, no coverage gate. **Fix:** build the matrix in Phase 7; treat the existing redaction assertions as tests to change, not preserve.

### M-13 — R8/ProGuard posture is fragile

`android/app/proguard-rules.pro:1-20` keeps all of ML Kit, GMS, and Firebase; R8 is disabled anyway (`android/app/build.gradle.kts:37-38`). Commit `6de1c02` fixed a release crash caused by R8 stripping registrars. **Fix:** enable R8 with a minimal, tested keep set; add an instrumented post-minify smoke test.

### M-14 — Web target is not a supported product

`web/` exists and loads remote fonts (`web/index.html:36-39`), but the app depends on camera/ML Kit plugins that have no web implementation. `web/manifest.json` still uses the old theme. **Fix:** either remove the web target or implement web-safe fallbacks and local fonts, and publish a support matrix.

---

## 6. Low findings and hygiene

| ID | Finding | Evidence | Fix |
|:--|:--|:--|:--|
| L-01 | Placeholder package description | `pubspec.yaml:2` | Real description |
| L-02 | No `SECURITY.md`, `CONTRIBUTING.md`, `CHANGELOG.md`, issue templates | repo root | Add |
| L-03 | No dependency update automation | `.github/` | Dependabot/Renovate |
| L-04 | Weak analyzer config | `analysis_options.yaml:10-34` | Enable `strict-casts`, `strict-inference`, `strict-raw-types`, extra lints |
| L-05 | Haptics on every tap; no reduce-motion handling | `lib/screens/*`, `lib/widgets/*` | Respect `MediaQuery.disableAnimations` |
| L-06 | Theme write is unawaited and unguarded | `lib/main.dart:57-59` | Await/ignore with error handling |
| L-07 | `OcrTextCleaner` trims the whole document, losing leading indentation | `lib/services/ocr_text_cleaner.dart:27` | Trim per line only |
| L-08 | Line numbers count `\n` only | `lib/services/scanner_service.dart:112-116` | Handle `\r\n`/`\r` |
| L-09 | `buildGemmaPrompt` is dead code implying an unshipped feature | `lib/services/risk_explainer_service.dart:78-88` | Remove or mark roadmap |
| L-10 | Large unused image assets | `assets/images/app_icon*.png` (≈700 KB) | Remove or use for branding |
| L-11 | `cupertino_icons` appears unused | `pubspec.yaml:36` | Remove |
| L-12 | No adaptive/monochrome/round launcher icon | `android/app/src/main/res/mipmap-*` | Add per brand phase |
| L-13 | Legacy launch background, no branded splash | `android/app/src/main/res/drawable*/launch_background.xml` | Brand splash |
| L-14 | No `roundIcon` or Play Store 512 asset | manifest / assets | Add |
| L-15 | Version badge hardcoded | `lib/widgets/neo_app_bar.dart:88` | Read from package info |
| L-16 | No logging policy | `debugPrint` in services/screens | Structured, redacted diagnostics |
| L-17 | Web theme metadata stale | `web/manifest.json` | Update with brand |
| L-18 | No `.editorconfig` | repo root | Add |
| L-19 | No SBOM/checksums for releases | workflow | Add |
| L-20 | No crash/error reporting by design (acceptable) but no user-exportable diagnostics | — | Add opt-in, local-only export |

---

## 7. Claim verification matrix

| Claim | Source | Verified? | Reality |
|:--|:--|:--:|:--|
| No `INTERNET` permission | `README.md:143`, trust dialog | ❌ | Present in release APK (C-01) |
| Air-gapped / zero network | `README.md:5,52`, `neo_app_bar.dart:138` | ❌ | Network-capable SDK code linked (C-01) |
| Bundled on-device ML | `README.md:15,83` | ⚠️ | Both bundled and Play-Services ML Kit in graph; module-download meta-data present |
| Zero disk caching of secrets | `README.md:145` | ❌ | Temp PNGs and captured images persist (C-04) |
| Secrets vanish on close | `trust_dialog.dart:103-104` | ❌ | Files persist; widget state persists while app lives |
| First 4 + last 4 redaction | `README.md:108`, `finding.dart:103-121` | ✅ (implemented) | But unsafe (H-01) |
| Local Gemma / MediaPipe ready | `README.md:127` | ❌ | Only a prompt string; no model |
| No Firebase | `README.md:146` | ❌ | Firebase components linked via ML Kit |
| API 21 minimum | `README.md:224` | ❌ | Resolved `minSdk 24` |
| v1.0 release | `README.md:16,293` | ⚠️ | App is 1.1.0+2; links stale |
| 2.4-second scraping | `README.md:71` | ❌ | Unsourced |
| All tests pass | CI/README | ✅ | 21/21 |
| Static analysis clean | CI/README | ✅ | 0 issues |

---

## 8. Could not verify in this environment

These items are explicitly **unverified**, not assumed good:

1. **Runtime camera/OCR behaviour** — no Android device/emulator, `adb` unavailable. Camera permission flows, preview lifecycle, ML Kit inference, and memory behaviour were not exercised.
2. **Real-device permission prompts** — `RECORD_AUDIO`/storage prompt suppression after manifest edits cannot be confirmed without a device.
3. **iOS build and camera** — no macOS/Xcode. The missing usage strings are a static certainty, but the build itself is unverified.
4. **ML Kit model bundling at runtime** — the dependency graph and `DEPENDENCIES=ocr` meta-data strongly indicate Play Services module download, but actual first-run behaviour was not observed. Treat "bundled" as unproven.
5. **Network egress** — no packet capture was performed. The permission is present; whether the app actually calls out was not observed.
6. **Release signing / Play upload** — no production keystore; only the debug certificate was inspected.
7. **Web build** — not built or run.
8. **Accessibility** — no TalkBack/VoiceOver, large-font, or contrast testing.
9. **Performance/ReDoS** — no benchmarks were run against the current engine.
10. **APK install/launch** — not installed on any device.

---

## 9. Prioritized remediation plan

Ordered by risk reduction per unit of work. Phase mapping assumes the Phase 1–9 plan.

### Blockers (before any public release)

1. **C-01** Remove network-capable ML Kit/transport dependencies; assert permissions in CI.
2. **C-02** Introduce `SecretValue`; stop rendering raw secrets; redact context lines; disable IME/autofill.
3. **C-03** Add `FLAG_SECURE` + background privacy shield.
4. **C-04** Eliminate temp files; delete in `finally`; sweep on startup.
5. **C-05** Remove audio/storage permissions; keep INTERNET debug-only.
6. **H-01/H-02/H-03** Replace redaction with a length-aware, rune-safe, structure-preserving policy; update tests.
7. **H-11/H-12** Harden manifest; real signing; enable R8.

### Phase 1 (architecture foundation)

- Pure-Dart `packages/leaklens_engine` with immutable models, `SecretValue`, declarative rules, rune-safe redaction, overlap merging, input caps, and typed failures.
- Isolate-based scanning with cancellation and budgets.
- Riverpod DI; presentation layer maps domain → colours/icons.
- Strict analyzer settings; localization scaffolding; accessibility semantics.
- Tests for the new engine, including redaction safety and overlap behaviour.

### Phase 2 (security hardening)

- Manifest permission removal + CI assertions; `FLAG_SECURE`; backup/cleartext denial; clipboard sensitivity + auto-clear; lifecycle privacy shield; temp-file lifecycle; typed error mapping; secure logging policy.

### Phase 3 (OCR/AR/QR)

- Bundled-only OCR; in-memory image pipeline; camera lifecycle rewrite; QR/barcode scanning; AR overlay if feasible; permission UX; real-device test scripts.

### Phase 4 (features)

- Expanded rule catalogue; scan history (opt-in, encrypted, or none); export/SARIF; severity filtering; remediation links; rule configuration.

### Phase 5 (UI overhaul — "THE REDACTION BUREAU")

- Full design-system replacement per the approved brand direction; responsive layouts; motion spec; golden tests.

### Phase 6 (brand)

- Lens/aperture + redaction-bar mark; SVG masters; adaptive/monochrome/round icons; splash; banner; social preview.

### Phase 7 (tests)

- Detector 5+/5− matrices; fuzz/ReDoS; golden; leak-regression; permission assertions; isolate tests; coverage gate.

### Phase 8 (CI/CD)

- SHA-pinned actions; least privilege; format/analyze/coverage/security/SBOM/checksum gates; signed release; reproducible builds.

### Phase 9 (documentation)

- Honest README; `SECURITY.md`; architecture docs; threat model; claims matrix; `REPORT.md`.

---

## 10. Baseline evidence appendix

```
$ flutter --version
Flutter 3.47.2 • channel stable • Dart 3.13.2 • DevTools 2.60.0

$ flutter analyze
Analyzing Iqoo Hackathon...
No issues found! (ran in 25.5s)

$ flutter test
00:21 +21: All tests passed!

$ aapt2 dump permissions build/app/outputs/flutter-apk/app-release.apk
android.permission.CAMERA
android.permission.RECORD_AUDIO
android.permission.WRITE_EXTERNAL_STORAGE (maxSdkVersion=28)
android.permission.READ_EXTERNAL_STORAGE
com.leaklens.leak_lens.DYNAMIC_RECEIVER_NOT_EXPORTED_PERMISSION
android.permission.ACCESS_NETWORK_STATE
android.permission.INTERNET

$ apksigner verify --print-certs build/app/outputs/flutter-apk/app-release.apk
Signer #1 certificate DN: C=US, O=Android, CN=Android Debug
```

APK size: **91,322,935 bytes**.

Resolved direct dependency versions (`pubspec.lock`):

| Package | Resolved |
|:--|:--|
| `camera` | 0.12.1 |
| `cupertino_icons` | 1.0.9 |
| `flutter_lints` | 6.0.0 |
| `google_fonts` | 8.2.1 |
| `google_mlkit_text_recognition` | 0.17.1 |
| `image_picker` | 1.2.3 |
| `permission_handler` | 13.0.2 |
| `shared_preferences` | 2.5.5 |

---

*End of Phase 0 audit. No application source was modified in this phase.*
