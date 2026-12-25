# Stage 13 End-to-End Sweep & Manual Device/Emulator Script

> **Honest Status Notice:** Automated Android emulator execution could **not** run on this Windows host during Stage 13:
> - `adb.exe` and `emulator.exe` are present under `%LOCALAPPDATA%\Android\Sdk`.
> - **Zero AVDs** are configured (`emulator -list-avds` returned empty).
> - **`avdmanager.bat` is missing** from the SDK installation; only `android-36` / `android-37.0` x86_64 images exist (no API 29 or API 34 images).
> - **Zero physical phones** are connected over ADB.
>
> Therefore, NO emulator or device verification is claimed for Stage 13. Build verification, air-gap checks, R8 shrinking, 16 KB ELF alignment, and iOS compile checks run in GitHub Actions CI. Physical phone verification of Gate G1 remains **`DEFERRED – unmeasured on device`**.

## Manual Sweep Checklist (API 29, API 34, Notch, Gesture Nav, 3-Button Nav)

Install the latest `v0.1.0-beta.7` APK:

```powershell
adb install -r leaklens-universal-debug-signed.apk
adb shell am start -n com.leaklens.app/.MainActivity
```

### 1. Launch, Theme & Insets
- [ ] Cold start shows matching field background (`#FF4B1F` Daylight / `#0E0E0D` Night) with zero white/black flash.
- [ ] Follow system theme by default; switch `Settings -> SYSTEM / DAYLIGHT / NIGHT` with zero page reload.
- [ ] Verify WebView force-dark does NOT invert Daylight colors when Android Dark Theme is enabled.
- [ ] Test **3-button nav**, **gesture nav**, **display cutout/notch**, and **landscape**: floating 64 px Rotary Dial hub never overlaps system bars or covers content.
- [ ] Drag the 64 px hub horizontally across the screen; verify it snaps left/right and persists after closing and reopening.

### 2. Rotary Dial (10 holes)
- [ ] Tap hub -> scrim + 300 px disc opens smoothly without full-page reload.
- [ ] Drag hole clockwise -> disc rotates 1:1 with haptic ticks every ~30°, clamps at finger stop (lower-right), commits at >= 80%, springs back, and fires action.
- [ ] Release below 80% -> cancels cleanly without firing.
- [ ] Drag counter-clockwise -> rubber-bands without firing.
- [ ] Tap each hole directly (`1 Look · 2 Paste · 3 Camera · 4 Gallery · 5 File · 6 Diff · 7 Seal · 8 Vault · 9 Prove · 0 Settings`) — verify TalkBack announces each `"Action: description"`.
- [ ] Enable `Settings -> Show actions as list` and `Reduced motion` -> verify static button list renders with zero rotation.

### 3. Native Actions & Permissions
- [ ] **Camera (`#camera-action`)**: Opens Camera2 Live Lens in portrait, in-memory only. Deny permission -> friendly copy (`"No camera, no eyes. Your call."`). Permanently deny -> `"Open settings"` button opens App Info. Cancel returns cleanly.
- [ ] **Gallery (`#gallery-action`)**: Opens **Android Photo Picker** (`ACTION_PICK_IMAGES` on API 33+, `ACTION_PICK` on API 26–32), NOT the file manager. Cancel returns cleanly.
- [ ] **File (`#file-action`)**: Opens `ACTION_OPEN_DOCUMENT` filtered to text/json/yaml/env/pem; picks a file up to 1 MB and scans it in memory. Cancel returns cleanly.

### 4. Editor & Clipboard Privacy
- [ ] Open Measure screen: full-width in-page editor with Martian Mono, line-number gutter, sticky bar (`Clear`, `Paste`, `LOOK`) above the IME keyboard.
- [ ] **`#clipboard-explicit-paste`**: Copy a fake secret (`AKIAIOSFODNN7EXAMPLE`) before launching — verify app does NOT auto-read it on launch. Tap `Paste` -> populates editor and highlights finding inline.
- [ ] Tap `Try sample` -> inserts synthetic fake secrets only; verify highlights stay aligned on long wrapped lines.
- [ ] Keyboard never covers the active input or `Clear`/`Paste`/`LOOK` bar.
- [ ] **`#clipboard-sensitive-copy`**: Copy sealed text -> verify clipboard marks content sensitive (`EXTRA_IS_SENSITIVE`) and auto-clears after 60 s.

### 5. Triage Swipe Deck, Vault, Receipt & Prove
- [ ] Swipe card RIGHT (Seal), LEFT (It's fine), UP (Why flagged), DOWN (Skip) — verify equivalent buttons work and 5 s `UNDO` toast restores item status.
- [ ] **`#vault-register`**: Open Vault -> Register fingerprint -> enter label + >= 8-char fake secret -> verify SHA-256 hash prefix only is listed and raw secret is discarded.
- [ ] **`#share-receipt`**: Verify Redaction Receipt shows `best-effort`, zig-zag edge, and `Gate G1 DEFERRED`.
- [ ] **`#device-check-export`**: Run Device Check on PROVE -> verify counts-only report and `Save .txt` / `Share .txt`.
- [ ] **`#settings-toggles`**: Toggle `Reduced motion`, `Show actions as list`, `Local sound`, `PII pack`, `Second-opinion OCR` — verify state reflects real persisted preference (never hardcoded `aria-checked="true"`).
- [ ] Toggle Airplane Mode -> PROVE reflects OS airplane mode state and declared permissions accurately.

## Automated Desktop / CI Verification Executed
- `cargo xtask verify` (fmt, clippy `-D warnings`, unit/integration tests, `cargo deny`, `cargo audit`, `motion.toml`, `actions.toml`, `assets/js/app.js` `<= 400`-line & zero-network gate, CSS token lint, WCAG AA contrast check, default OCR no-`ocrs` check).
- `cargo xtask motion-film` (filmstrips for `iris-wipe`, `dial-open`, `triage-swipe`, `receipt-print` under `docs/evidence/motion/`).
- GitHub Actions `release-beta`: Gradle R8 minify + resource shrink, `aapt2 dump permissions` (zero `INTERNET`/`ACCESS_NETWORK_STATE`), `llvm-readelf` `DT_NEEDED` & 16 KB alignment, `apksigner verify`, and `macos-15-intel` XcodeGen iOS compile check.
