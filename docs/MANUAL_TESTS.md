# LeakLens Manual Test Script

These checks require a physical Android device or an emulator with a camera.
They cover behaviour that cannot be verified by `flutter test` in this
repository's CI environment (no `adb`, no emulator, no camera hardware).

Record the device model, Android version, and build type for each run. Use a
debug build for log inspection and a release build for permission/network
checks.

## 0. Build and install

```powershell
# From a path without spaces (native-assets hook limitation)
flutter build apk --debug
adb install -r build\app\outputs\flutter-apk\app-debug.apk
```

For a release check:

```powershell
flutter build apk --release
.\tool\assert_apk_permissions.ps1 -Apk build\app\outputs\flutter-apk\app-release.apk
adb install -r build\app\outputs\flutter-apk\app-release.apk
```

Expected: the permission assertion prints only `CAMERA` and the app's
`DYNAMIC_RECEIVER_NOT_EXPORTED_PERMISSION`.

## 1. First-run camera permission

1. Clear app data: **Settings → Apps → LeakLens → Storage → Clear data**.
2. Launch the app and open the camera tab.
3. Deny the permission prompt.

Expected:
- The preview area shows "Camera permission is required…" with a
  **GRANT PERMISSION** control.
- No crash and no preview frame is shown.
- Tapping **GRANT PERMISSION** opens the system app settings.

4. Grant the permission from settings and return to the app.

Expected: the preview initialises without restarting the app.

## 2. OCR scan

1. Put a credential on a second screen, e.g.
   `AWS_SECRET_ACCESS_KEY=wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY`.
2. Point the camera at it, keep the text inside the brackets, and capture.

Expected:
- The processing overlay says **EXTRACTING TEXT**.
- The results page shows a redacted document with the secret replaced by a
  fixed-length bullet mask (8/12/16 bullets by rune length).
- No prefix or suffix of the secret is visible anywhere.
- The findings list shows the matching rule, severity, and redacted snippet.
- Tapping **COPY REDACTED** copies only the masked document.

3. Repeat with a low-contrast or rotated screen.

Expected: either a result or the explicit "OCR could not read that image"
state. A blank or unreadable capture must never show a clean verdict.

## 3. QR scan

1. Generate a QR code containing a test credential, e.g.
   `postgres://admin:S3cretP%40ss@db.internal:5432/prod`.
2. On the camera tab, switch the mode tab to **QR · BARCODE**.
3. Align the code and capture.

Expected:
- The overlay says **DECODING CODE**.
- The results header says **REDACTED CODE PAYLOAD**.
- The database URI is detected and the password is masked.
- The raw payload is never shown before redaction.

4. Scan a QR code that contains no secret.

Expected: a redacted payload with zero findings. The header must not claim a
clean scan if the payload was truncated.

5. Scan a blank wall or a photo with no code.

Expected: "No QR code or barcode could be read…" state. No results page.

## 4. Barcode scan

1. Display an EAN-13, Code 128, or Data Matrix barcode.
2. In **QR · BARCODE** mode, capture it.

Expected: the decoded value is scanned and redacted the same way as a QR code.
A barcode whose value is not a credential shows zero findings.

## 5. Gallery import in both modes

1. In **TEXT · OCR** mode, use the overflow menu → **Import Screenshot** and
   pick a screenshot containing a token.

Expected: the same OCR result as a live capture, and the app-cache copy is
deleted (see §8).

2. Switch to **QR · BARCODE**, use overflow → **Import Image**, and pick a
   screenshot of a QR code.

Expected: the code is decoded and redacted.

## 6. Clipboard auto-clear

1. Scan a document and tap **COPY REDACTED**.
2. Immediately paste into another app. Confirm only the masked document is
   pasted.
3. Return to LeakLens, wait 45 seconds, then paste into a text field in another
   app.

Expected: the clipboard is empty (or holds whatever you copied elsewhere in
the meantime). The clear must not overwrite newer clipboard content.

## 7. Privacy shield and screenshots

1. With a result on screen, open the app switcher.

Expected: the LeakLens preview is an opaque **RECORDS SEALED** panel, not the
result.
2. Try to take a screenshot (Power + Volume Down) and open it.

Expected: the screenshot is black or blocked by `FLAG_SECURE`.
3. Background and foreground the app repeatedly while the camera tab is open.

Expected: the camera is released on pause and re-initialised on resume; no
preview stays live in the background.

## 8. Temp-file cleanup

1. Run a camera OCR scan.
2. While the app is in the foreground, inspect the app cache with
   `adb shell run-as com.leaklens.leak_lens ls cache` (debug build).

Expected: no `leaklens_ocr_*.png` file remains after the scan completes.

3. Force-stop the app during a scan, then relaunch it.

Expected: files matching `leaklens_ocr_*.png` older than one hour are swept at
startup. (Recent files may survive until the next launch by design.)

## 9. No-network verification

1. Put the device in airplane mode with Wi-Fi off.
2. Repeat an OCR scan and a QR scan.

Expected: both work fully offline.

3. With a debug build, run `adb shell dumpsys package com.leaklens.leak_lens`
   and check the `grantedPermissions` / `requested permissions` sections.

Expected: no `android.permission.INTERNET`, `ACCESS_NETWORK_STATE`,
`RECORD_AUDIO`, or storage permissions.

4. Optional: use `adb logcat` while scanning.

Expected: no raw secret, OCR text, decoded payload, file path, or exception
message is logged.

## 10. Accessibility and layout

1. Enable TalkBack and navigate the camera tab.

Expected: mode tabs announce selected state; capture, flash, and overflow
controls have labels; the result banner announces severity and count.

2. Set font scale to 200% and rotate the device.

Expected: the mode tabs, capture controls, and results remain reachable and do
not overflow. The results action row wraps instead of clipping.

3. Use a 360 dp-wide device (or set display size accordingly) with 200% font
   scale. Open **PASTE**, scan a secret, then open **RULES**.

Expected: no yellow/black overflow stripes anywhere. The buffer header
ellipsizes the filename and character/line count instead of clipping. The
masthead replaces the `v1.1` and `ON-DEVICE` stamps with a shield button that
still opens the on-device memo.

4. Toggle light/dark from the masthead, then force-stop and relaunch.

Expected: the first run is the light READING ROOM palette; the toggle persists.
Both palettes keep paper/ink contrast and the red severity accent, and the
stamp labels remain readable.

## 11. Detector selection

1. Open the **RULES** tab.

Expected: every bundled detector is listed with its rule ID and severity, the
header shows `N of N detectors active`, and a local-only privacy note is shown.

2. Disable `AWS Access Key ID`, go to **PASTE**, and scan
   `AWS_ACCESS_KEY_ID=AKIAIOSFODNN7EXAMPLE`.

Expected: no AWS finding is reported because that detector is off. Re-enable it
and rescan; the finding returns.

3. Try to disable every detector.

Expected: the last switch cannot be turned off (the app must never scan with zero
detectors and report a clean verdict).

4. Force-stop and relaunch the app.

Expected: the detector selection is restored. `adb shell run-as
com.leaklens.leak_lens cat shared_prefs/*.xml` must contain rule IDs only, never
scan text.

## 12. SARIF export

1. Scan a document with at least one finding and tap **COPY SARIF** on the
   paste or camera results page.

Expected: a floating confirmation appears and the clipboard contains a JSON
SARIF 2.1.0 document.

2. Paste the report into a text editor and search for the raw secret, the
   redacted document, and the context line.

Expected: none of them appear. Only rule metadata, severity, line, column/span,
`scannedCharacters`, and `truncated` are present.

3. Repeat with a truncated scan (paste more than the input cap).

Expected: `"truncated": true` in the report; the UI still shows the partial-scan
warning and never a clean verdict.

4. Wait 45 seconds without copying anything else, then paste again.

Expected: the clipboard is cleared (same policy as redacted text).

## 13. iOS (unverified here)

The same flows should be exercised on iOS once a macOS/Xcode environment is
available. iOS uses `ImageFormatGroup.bgra8888` and has no `FLAG_SECURE`
equivalent; the privacy shield covers the app-switcher snapshot, but screenshot
blocking is not implemented on iOS and must be documented as such.

## 14. Brand assets

1. Install the release APK and open the launcher.

Expected: the icon is the ink lens with a redaction bar on paper. No legacy
Flutter logo or `LL` monogram appears. The round icon matches the square icon.

2. Long-press the icon and enable **themed icons** (Android 13+).

Expected: the monochrome layer renders as a single-colour lens; it does not show
a coloured red bar.

3. Cold-start the app on Android 12+.

Expected: the system splash is paper with the lens mark, followed by the Flutter
first frame. There is no white flash and no dark-mode black flash.

4. Open the app switcher while a result is on screen.

Expected: the privacy shield shows the lens mark and the sealed-envelope memo,
not a snapshot of the results.

5. Serve the web build and open it on a throttled connection.

Expected: the loading sheet is paper with ink type and a red rule. It does not
flash a remote font, and the Network panel shows no request to
`fonts.googleapis.com` or `fonts.gstatic.com`.

6. Regenerate the assets and confirm a clean diff.

```powershell
python tool\generate_brand_assets.py
git status --short assets android/app/src/main/res ios/Runner/Assets.xcassets web
```

Expected: only timestamp-free asset bytes are rewritten; no source file changes.
