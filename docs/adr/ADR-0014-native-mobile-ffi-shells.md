# ADR-0014: Thin Native Mobile Shells + `leaklens-ffi` C-ABI Boundary

- **Status:** Partially superseded by `ADR-0015` (zero-JS `app://` transport replaced by audited `<= 400`-line local runtime + in-place DOM patching)
- **Date:** 2026-12-24

## Context

Stage 1 removed the legacy Flutter `android/` and `ios/` directories so the rewrite stayed pure Rust. Because no native Gradle/Android or Xcode/iOS host wrapper existed on `rust-rewrite`, `release.yml` could only emit a CycloneDX SBOM and checksums — no installable `.apk`, `.aab`, or `.ipa`.

## Decision

1. Add a minimal C-ABI boundary crate `crates/leaklens-ffi` (`cdylib` + `staticlib` + `rlib`) with zero new third-party dependencies. Only `extern "C"` pointer conversion and `CString::from_raw` deallocation use `unsafe` (documented in `docs/UNSAFE.md`); all five core crates (`leaklens-core`, `leaklens-ocr`, `leaklens-vault`, `leaklens-platform`, `leaklens-app`) keep `#![forbid(unsafe_code)]`.
2. Add the thinnest possible host shells under `android/` (Kotlin + 45-line NDK JNI trampoline `leaklens_jni.c`, Gradle 8.11.1, `tools:node="remove"` stripping `INTERNET` and `ACCESS_NETWORK_STATE`) and `ios/` (SwiftUI + `WKWebView`, XcodeGen `project.yml`, `NSAllowsArbitraryLoads = false` and `NSAllowsLocalNetworking = false`).
3. Keep 100% of detection, scoring, redaction, and SQUINT UI rendering in Rust (`leaklens_ffi`). Both webviews disable JavaScript and block every non-local navigation request. Single-source-of-truth CSS, OFL fonts, and rendered SQUINT icons are copied at build time from `assets/` rather than duplicated in git.
4. Build real APK/AAB artifacts on `ubuntu-latest` (`cargo-ndk` + `gradle`) and real `.ipa` artifacts on `macos-15` (`xcodegen` + `xcodebuild`), verifying zero `INTERNET` permission via `aapt2 dump permissions` and zero ATS exceptions via `plutil` before attaching to the GitHub pre-release.

## Consequences

- `LeakLens` ships real installable Beta APK/AAB (debug-signed until Android signing secrets are configured) and unsigned sideload-only `.ipa` (until Apple signing secrets are configured).
- Non-Rust wrapper files are recorded in `docs/EXCEPTIONS.md`; `unsafe` is recorded in `docs/UNSAFE.md`.
- Gate G1 remains `DEFERRED – unmeasured on device` until a physical-phone Device Check and real-photo OCR validation pass.
