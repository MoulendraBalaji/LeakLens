# LeakLens Delivery Report (Phases 0-9)

Status: **complete and verified to the limit of this environment**.

- Date: 2026-11-05
- Repository: `https://github.com/MoulendraBalaji/LeakLens`
- Branch delivered to `main`: release commit `864d965` (`release: bump version to 1.2.0 (3)`), followed by this documentation update
- Published release: `v1.2.0` with a CI-built, permission-verified APK
- Local OS: Windows 11 Home Single Language
- Toolchain: Flutter 3.44.6 (stable), Dart 3.12.2, JDK 24 local (CI pins JDK 17),
  Android SDK build-tools 37.0.0
- Build path: `C:\leaklens_build` (space-free copy; the original OneDrive path
  contains spaces and breaks the native-assets hook)

This report records what was actually built and tested. Claims that could not be
verified here are listed in [Known limitations](#5-known-limitations), not
presented as facts.

---

## 1. Outcome

LeakLens is now a layered, on-device credential scanner:

- A dependency-free, pure-Dart detection engine in
  `packages/leaklens_engine` with 26 rules, deterministic overlap resolution,
  bounded scans, and non-reversible redaction.
- A Flutter app with paste, OCR, QR/barcode, gallery import, detector settings,
  severity filtering, SARIF export, clipboard auto-clear, a privacy shield, and
  a branded "Redaction Bureau" interface.
- Android screenshot/recording protection (`FLAG_SECURE`), no `INTERNET`
  permission in the merged release manifest, no cleartext traffic, and no
  backup/device-transfer of app data.
- 112 app tests and 55 engine tests, plus a source-level air-gap policy test.
- A CI workflow that checks formatting, analysis, both test suites, the air-gap
  policy, and the package/version/permissions of the release APK.

---

## 2. What shipped by phase

| Phase | Deliverable | Representative commits |
|---|---|---|
| 0 | Security and architecture audit (`docs/AUDIT.md`) | `48db8dc` |
| 1 | Pure-Dart engine, pinned dependencies, i18n, isolate scanning, Riverpod state, `FLAG_SECURE`, architecture docs | `9a2da5a`, `cf17ce6`, `5fe7a15`, `4a1235d`, `4e20921`, `c5b42f7`, `ae8351b`, `baf8706` |
| 2 | Permission strips, backup/cleartext policy, secure clipboard, privacy shield, temp-file janitor, manifest policy tests | `b01529c`, `a5fc610`, `0aa9d8d` |
| 3 | Bundled ML Kit OCR and barcode scanning, QR/gallery capture, manual device script | `8bd6efe`, `bdd9e12` |
| 4 | 26-rule catalogue, detector settings, SARIF export, severity filtering | `26d1727`, `7d2e13c`, `8df37c1`, `a3a9497` |
| 5 | THE REDACTION BUREAU theme, motifs, responsive restyle, tests | `bb79889`, `2439c6d`, `9eba0d6` |
| 6 | Brand mark, platform launcher/splash assets, local-only web entry, 38 asset tests | `61b7f44`, `030fc39`, `4fb47c3`, `4b139f3`, `50a875a` |
| 7 | Theme-aware severity presentation, banner/filter/privacy-shield tests, air-gap policy test, engine catalogue test | `75674e3`, `4821fe0` |
| 8 | CI quality gate, release-APK verification, pinned toolchain, pinned engine dev dependencies | `8441b80` |
| 9 | README/architecture refresh and this report | final docs commit |

---

## 3. Verification evidence

### 3.1 Formatting, analysis, and tests

All commands were run from `C:\leaklens` (space-free junction to the repository).

| Command | Result |
|---|---|
| `dart format --output=none --set-exit-if-changed lib test packages/leaklens_engine/lib packages/leaklens_engine/test` | 57 files checked, 0 changed |
| `flutter analyze` | **No issues found** |
| `flutter test` | **112/112 passing** |
| `dart analyze` (engine) | **No issues found** |
| `dart test` (engine) | **55/55 passing** |
| `python -c "import yaml; yaml.safe_load(open('.github/workflows/build-and-release.yml'))"` | YAML parses successfully |

The app suite includes:

- 38 brand-asset checks (SVG purity/geometry, PNG dimensions, Android/iOS/web
  asset coverage, local-only web entry).
- Manifest policy checks (permissions, logging, backup, cleartext).
- Scan service, controller, detector-settings, SARIF, and OCR-cleaner tests.
- Status-banner state machine, severity presentation/filtering, and privacy
  shield widget tests.
- The air-gap policy test described below.

The engine suite includes rule-family fixtures, redaction/overlap/limit tests,
and a catalogue test that proves every one of the 26 rules detects its sample
and leaves no raw sample in the result.

### 3.2 Release APK

Built with:

```powershell
flutter build apk --release
```

| Property | Value |
|---|---|
| Artifact | `build/app/outputs/flutter-apk/app-release.apk` |
| Published release | [`v1.2.0`](https://github.com/MoulendraBalaji/LeakLens/releases/tag/v1.2.0) (CI-built APK, downloaded and re-verified locally) |
| Size | 105,949,123 bytes (101.0 MiB) |
| SHA-256 | `9a3a20c4e86d3edcc4661d0f52e2cb43fe01ca58324243176becd31706f4d2db` |
| Package | `com.leaklens.leak_lens` |
| Version | `1.2.0` (versionCode `3`) |
| Application label | `LeakLens` |
| Signing | **Android debug key** (no production keystore exists) |

Permission dump (`aapt2 dump permissions`):

```text
package: com.leaklens.leak_lens
uses-permission: name='android.permission.CAMERA'
permission: com.leaklens.leak_lens.DYNAMIC_RECEIVER_NOT_EXPORTED_PERMISSION
uses-permission: name='com.leaklens.leak_lens.DYNAMIC_RECEIVER_NOT_EXPORTED_PERMISSION'
```

`tool/assert_apk_permissions.ps1` result: **OK: no forbidden permissions**.

Merged release manifest:

- `android:allowBackup="false"`
- `android:fullBackupContent="false"`
- `android:usesCleartextTraffic="false"`
- `android:networkSecurityConfig="@xml/network_security_config"`
- No `INTERNET`, `ACCESS_NETWORK_STATE`, `RECORD_AUDIO`, or legacy storage
  permissions.

### 3.3 Air-gap evidence

`test/no_network_policy_test.dart` enforces all of the following and passes:

- No `lib/` source imports `http`, `dio`, `web_socket_channel`, `grpc`,
  `socket_io_client`, or `graphql`.
- No `lib/` source uses `dart:html`, `dart:js`, `HttpClient`, `WebSocket`,
  `Socket.connect`, `InternetAddress`, or `NetworkInterface`.
- The only remote URL in `lib/` is the SARIF 2.1.0 schema identifier
  `https://json.schemastore.org/sarif-2.1.0.json`; it is a string in the report,
  not a request.
- No direct networking package is declared in `pubspec.yaml`.
- `INTERNET` and `ACCESS_NETWORK_STATE` are explicitly removed from the merged
  manifest with `tools:node="remove"`.
- Cleartext is denied and backup/device transfer are excluded.
- `web/index.html` loads no remote font, script, or stylesheet and contains no
  `http://` or `https://` reference.
- `web/manifest.json` starts at `"."` and contains no remote URL.

`http` appears in `pubspec.lock` only as a transitive dependency of the
desktop/web `image_picker` platform interfaces. It is not imported by app code,
and the Android manifest has no `INTERNET` permission, so the shipped APK
cannot open a socket.

### 3.4 CI workflow

`.github/workflows/build-and-release.yml`:

- Runs on pushes to `main`/`master`, pull requests, tags matching `v*`, and
  manual dispatch.
- `quality` job: format check, app analyze, 112 app tests with coverage, engine
  analyze, 55 engine tests, explicit air-gap test.
- `build-android` job (non-PR): release APK build, package/version assertion,
  permission assertion, artifact upload.
- `release` job (tags): publishes the verified APK as a GitHub Release.
- Pins Flutter 3.44.6 and Java 17; uses least-privilege permissions and
  concurrency cancellation.

The workflow has run on GitHub:

- `42025937301` (push to `main`) — **success** after fixing the engine
  dependency ordering (`f6ea224`).
- `42028226855` (tag `v1.2.0`) — **success**; quality gate, release build,
  package/version/permission assertions, artifact upload, and GitHub Release
  publication all passed. The release asset was downloaded and its package,
  version, permissions, size, and SHA-256 were re-verified locally.

---

## 4. Security model summary

| Concern | Control |
|---|---|
| Raw secrets | Enter as `SecretValue`; `Finding` stores only redacted text, spans, and metadata |
| Redaction | Fixed 8/12/16-bullet masks; no prefix, suffix, or partial character |
| Persistence | No scan data in files, databases, or preferences; only rule IDs and theme preference are stored |
| Logging | No `print`/`debugPrint` in `lib/`; exceptions map to stable codes |
| Screenshots | `FLAG_SECURE` on Android |
| App switcher | Opaque `PrivacyShield` when the app is not resumed |
| Clipboard | Only redacted text/SARIF; cleared after 45 seconds if unchanged |
| SARIF | Rule metadata, severity, line, span, counts only; no raw/masked text or context |
| Temp images | Deleted in `finally`; stale files swept at startup |
| Network | No HTTP client imports, no `INTERNET` permission, cleartext denied |
| Detector settings | Only rule IDs persisted; the last detector cannot be disabled |
| False "clean" verdicts | Explicit idle, scanning, clean, partial, and error banner states |

---

## 5. Known limitations

These are real gaps, not implementation claims:

1. **No physical Android device or emulator** was available (`adb` missing), so
   camera permission flow, live ML Kit OCR/barcode accuracy, thermal behaviour,
   and TalkBack were not exercised on hardware. `docs/MANUAL_TESTS.md` is the
   script to run on a device.
2. **No live AR overlay.** The app captures a still, decodes it, and deletes it.
   A frame-stream overlay was deliberately deferred and is documented in
   `docs/ARCHITECTURE.md` §3.
3. **No iOS build.** There is no macOS/Xcode here; iOS icons/splash/storyboard
   are generated but not compiled or run.
4. **Release APK is debug-signed.** No production keystore is present. CI
   verifies content but cannot make the artifact store-ready.
5. **No packet capture.** The source/manifest policy proves there is no
   `INTERNET` permission and no network client, but runtime egress was not
   observed on a device.
6. **OneDrive path with spaces.** Building directly from the original path fails
   in the `objective_c` native-assets hook. Use a space-free copy such as
   `C:\leaklens_build`.
7. **Temp PNG during OCR.** `InputImage.fromBytes` in the bundled ML Kit path
   does not accept PNG/JPEG bytes, so an ephemeral temp PNG is written and
   deleted immediately after inference. It is covered by the janitor but is a
   transient on-disk artifact.
8. **Brand PNGs are Windows-rendered.** No SVG rasterizer is available, so the
   generated PNG exports use the local Windows Georgia/Consolas fonts. The SVG
   masters are the source of truth.

---

## 6. Reproduction

```powershell
# Space-free copy for Windows builds
robocopy "<repo>" C:\leaklens_build /MIR /XD .git build .dart_tool .idea android\.gradle

cd C:\leaklens_build
flutter pub get
dart format --output=none --set-exit-if-changed lib test packages/leaklens_engine/lib packages/leaklens_engine/test
flutter analyze
flutter test
cd packages\leaklens_engine
dart pub get
dart analyze
dart test
cd ..\..
flutter build apk --release
.\tool\assert_apk_permissions.ps1 -Apk build\app\outputs\flutter-apk\app-release.apk
```

Manual device checks: `docs/MANUAL_TESTS.md`.
Architecture and invariants: `docs/ARCHITECTURE.md`.
Brand system: `docs/BRAND.md`.
Original audit: `docs/AUDIT.md`.
