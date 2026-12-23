# Android Emulator Smoke Test (Functional Only)

**Important:** Emulator runs validate **launch, camera frame flow, overlay
rendering, and crash-free navigation only**. Emulator performance numbers do
**NOT** count as physical-device evidence and must **never** be used to mark
Gate G1 passed. Gate G1 remains `DEFERRED – unmeasured on device`.

## Steps (Windows PowerShell)

1. Start an Android AVD with the virtual scene camera enabled:
   ```powershell
   & "$env:LOCALAPPDATA\Android\Sdk\emulator\emulator.exe" -avd <avd-name> -camera-back virtualscene
   ```
2. Verify the emulator is attached:
   ```powershell
   & "$env:LOCALAPPDATA\Android\Sdk\platform-tools\adb.exe" devices -l
   ```
3. Inspect the APK before installing (confirm zero `INTERNET` permission):
   ```powershell
   & "$env:LOCALAPPDATA\Android\Sdk\build-tools\36.0.0\aapt2.exe" dump permissions <path-to-apk>
   ```
4. Install and launch with Airplane Mode enabled:
   ```powershell
   & "$env:LOCALAPPDATA\Android\Sdk\platform-tools\adb.exe" install -r <path-to-apk>
   & "$env:LOCALAPPDATA\Android\Sdk\platform-tools\adb.exe" shell cmd connectivity airplane-mode enable
   & "$env:LOCALAPPDATA\Android\Sdk\platform-tools\adb.exe" shell am start -n <package>/.MainActivity
   ```
5. Functional checklist:
   - App launches cleanly with zero crashes in `adb logcat`.
   - Switching `MEASURE` / `SEAL` / `PROVE` renders each pillar cleanly.
   - Virtual camera scene displays frames inside Live Lens brackets and
     overlays do not freeze the UI.
   - Manual redaction bar can be added, resized, and sealed offline.
   - `PROVE` screen shows `GATE G1: DEFERRED – unmeasured on device`.

*Status on this host:* Not executed (no AVD booted and no Gradle on `PATH`).
