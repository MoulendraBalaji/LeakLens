# Manual Android Device Measurement Procedure (Stage 3b — Section B.5)

No Android device was attached to the Windows build host during Stage 3b
(`adb devices -l` returned empty), so **no on-device Gate G1 numbers have been
measured**. Use this procedure on a real mid-range Android phone to collect the
evidence needed to evaluate Gate G1.

Always report results as:
`measured on <device model>, <SoC/RAM if known>, Android <version>, <build SHA>`.
Do not generalize results from one device to all Android phones.

## Prerequisites

- Physical Android phone (mid-range class, e.g. Snapdragon 6xx/7xx or Dimensity
  7xxx/8xxx, Android 12+), USB debugging enabled.
- `adb` available (`%LOCALAPPDATA%\Android\Sdk\platform-tools\adb.exe` on Windows).
- Airplane mode enabled during the run (air-gap sanity check).
- Screen brightness fixed (~50%), battery ≥ 50%, phone at room temperature,
  not plugged into a fast charger (use wireless/unplugged for thermal test).
- Confirm connection:
  ```powershell
  adb devices -l
  adb shell getprop ro.product.model
  adb shell getprop ro.build.version.release
  ```

## Proposed Gate G1 pass criteria

| Metric | Criterion |
|---|---|
| Live preview frame rate (with overlays) | ≥ 24 fps p50, ≥ 20 fps p95 |
| WebView/UI animation frame time | ≤ 20 ms in ≥ 98% of frames (≤ 2% > 20 ms) |
| Background OCR throughput & latency | ≥ 2 Hz effective rate, p95 ≤ 700 ms |
| 5-minute thermal/battery stability | No thermal throttling collapse; preview stays ≥ 20 fps p95 |
| Network capability | Zero `INTERNET` permission in merged manifest; works in Airplane Mode |

## Test 1 — Air-gap check before installing

```powershell
aapt2 dump permissions <path-to-apk>
```

Verify `android.permission.INTERNET` and `android.permission.ACCESS_NETWORK_STATE`
do **not** appear. Also test running the app with Airplane Mode ON and Wi-Fi OFF.

## Test 2 — Preview FPS and overlay frame-time jank (Perfetto / gfxinfo)

1. Reset frame stats:
   ```powershell
   adb shell dumpsys gfxinfo <package> reset
   ```
2. Point the phone at a monitor displaying fake-secret test text (see
   `docs/capture-protocol.md`) with overlays active and a continuous CSS
   `transform`/`opacity` animation running.
3. Hold steady for 60 seconds, moving slightly to keep OCR boxes updating.
4. Collect frame timings:
   ```powershell
   adb shell dumpsys gfxinfo <package> framestats
   ```
   (Or capture a 30-second Perfetto trace via `adb shell perfetto` with
   `gfx`, `view`, `webview`, `camera`, `sched`, and `power` categories.)
5. Record:
   - Total frames, janky frames, percentage of frames > 20 ms.
   - Preview frame delivery rate p50 / p95 (measured in the camera producer
     loop inside the app, logged as counts/timings only).
   - Confirm in Chrome DevTools (`chrome://inspect`) if WebView debugging is
     enabled in the debug prototype: record `PerformanceObserver`
     `long-animation-frame` entries for the 60 s window.

## Test 3 — Background OCR latency per backend

Run the prototype against the synthetic fake-secret display for 60 seconds with
each backend (`rust-ocrs`, `paddle-rten`, and if built, `platform-native` ML Kit
bundled model) on a throttled background thread (one in-flight frame at a time):
- Record OCR `p50`, `p95`, and `max` latency in ms.
- Record effective OCR rate (completed frames / elapsed seconds).
- Confirm **no recognized text** appears in `adb logcat`.

## Test 4 — Memory and 5-minute thermal/battery run

1. Start unplugged at room temperature. Record initial battery temp and %:
   ```powershell
   adb shell dumpsys battery | Select-String "level|temperature"
   adb shell dumpsys meminfo <package>
   ```
2. Run Live Lens continuously for **5 minutes**.
3. Sample every 60 seconds:
   ```powershell
   adb shell dumpsys meminfo <package> | Select-String "TOTAL PSS|Native Heap|Graphics"
   adb shell dumpsys battery | Select-String "level|temperature"
   adb shell dumpsys thermalservice
   ```
4. Compare minute 1 vs minute 5 preview fps (p50/p95) and OCR latency (p50/p95).
   Mark **FAIL** if throttling collapses preview below 20 fps p95 or causes OOM.

## Test 5 — Decision if WebView camera path fails

If the Dioxus WebView custom-protocol canvas path fails any Gate G1 criterion:
1. Do **not** lower the bar silently.
2. Record the failing trace summary and metrics in `docs/evidence/g1-frame-pacing.md`.
3. Prototype either **Dioxus Native/Blitz** or **Slint** with the same native
   camera capture path and repeat Tests 2–4.
4. Record the choice and trade-offs in a new ADR before starting Stage 4.
