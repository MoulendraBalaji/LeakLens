# Stage 13 Reality Sweep (`docs/evidence/ui-audit.md`)

**Date:** 2026-12-25
**Branch:** `rust-rewrite` (base commit `f30d90f`)
**Host Emulator Status:** `adb.exe` and `emulator.exe` exist under `%LOCALAPPDATA%\Android\Sdk`, **zero AVDs are created**, **`avdmanager.bat` is missing**, and **no physical Android device is attached**. Only `android-36` and `android-37.0` x86_64 system images are present (no API 29 or API 34 images). Therefore, **emulator verification could NOT be run on this host**; root causes below were verified directly against source files, and an exact manual emulator/device script is documented in `docs/evidence/e2e-sweep.md`.

## Confirmed Root Causes

| # | Claim | Verified? | Exact Source Evidence |
|---|---|---|---|
| 1 | Static zero-JS HTML in WebView with `app://` links; bloated host files | **CONFIRMED** | `android/app/src/main/java/com/leaklens/app/MainActivity.kt` is **1,187 lines**; `ios/LeakLens/LeakLensApp.swift` is **564 lines**; `crates/leaklens-app/src/render.rs` is **573 lines**. `crates/leaklens-app/Cargo.toml` still says `"Stage 1 stub"` / `"Dioxus app shell"`. |
| 2 | Every action performs a full-page reload (flash, lost scroll, no transitions) | **CONFIRMED** | `MainActivity.kt:1146` calls `webView?.loadUrl("https://$VIRTUAL_HOST/?r=$renderTick")`. |
| 3 | `reducedMotion` hardcoded `true` + hardcoded `aria-checked="true"` | **CONFIRMED** | `MainActivity.kt:139` (`private var reducedMotion = true`), `MainActivity.kt:173` (`prefs.getBoolean("reduced_motion", true)`), `render.rs` Settings toggles hardcoded `aria-checked="true"` / `"false"`. |
| 4 | Photo picker opens file manager; Camera unreachable from Home | **CONFIRMED** | `MainActivity.kt:540` uses `Intent.ACTION_OPEN_DOCUMENT` (`type = "image/*"`) instead of `MediaStore.ACTION_PICK_IMAGES` / `ACTION_PICK`. `LiveCameraActivity` (`378` lines) was only linked from `render_live_lens`, never from Home. |
| 5 | Scan box is stock `AlertDialog` + `EditText` with auto clipboard read (privacy defect) | **CONFIRMED** | `MainActivity.kt:444-445` pass `readClipboardText()` straight into `AlertDialog.Builder` (`MainActivity.kt:508`, `MainActivity.kt:1025`) with no `IME_FLAG_NO_PERSONALIZED_LEARNING` / `NO_SUGGESTIONS` flags. |
| 6 | Theme mismatch (hardcoded dark/orange, force-dark enabled, ignores System) | **CONFIRMED** | `MainActivity.kt:138,172` default to `"daylight"`; `MainActivity.kt:181` sets WebView bg `#0E0E0D`; `MainActivity.kt:223` sets root bg `#FF4B1F`; WebView algorithmic darkening is not disabled; `color-scheme` not declared per theme. |
| 7 | Unreliable insets on `targetSdk 35` + deprecated system bar colors | **CONFIRMED** | `MainActivity.kt:222` uses `fitsSystemWindows = true`; `MainActivity.kt:1161,1163` set deprecated `window.statusBarColor` / `window.navigationBarColor`. |
| 8 | Deprecated `startActivityForResult`; R8 minify disabled | **CONFIRMED** | `MainActivity.kt:331,536,544,549,701,721` call `startActivityForResult`; `android/app/build.gradle.kts` sets `isMinifyEnabled = false`, `isShrinkResources = false`. |
| 9 | No gate proving every control maps to a live handler | **CONFIRMED** | No `actions.toml` exists in the repository; `xtask/src/gates.rs` only checks `motion.toml`, `features.toml`, and `ocrs`. |
| 10 | Live `npx ui-skills` check on this host | **NOTE** | `npx --yes ui-skills start` produced no output before timeout; compliance update maps against the 14 saved skill files committed under `docs/ui-skills/`. |
