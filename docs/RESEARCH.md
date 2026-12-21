# Stage 0 Research (2026-12-20)

## Repo reconnaissance (existing Flutter app)
- Stack: Flutter/Dart app (`pubspec.yaml` v1.2.0+3), Android/iOS/web/linux/macos folders present.
- Core logic currently in `packages/leaklens_engine` (pure Dart) with regex + entropy detectors, redaction, isolate scan service.
- OCR: `google_mlkit_text_recognition` via `lib/services/ocr_service.dart` (on-device ML Kit). Barcode scanning also present.
- UI theme: "Redaction Bureau" (paper/ink) in `lib/theme/neo_theme.dart`.
- Air-gap controls exist in Flutter build: Android manifest removes INTERNET/ACCESS_NETWORK_STATE, network security config denies cleartext; CI asserts no forbidden permissions; `test/no_network_policy_test.dart` guards imports/deps.
- CI: GitHub Actions (`.github/workflows/build-and-release.yml`) runs analyze/test/build APK, asserts permissions, publishes release. Flutter 3.44.6 pinned.
- Docs already present: ARCHITECTURE, AUDIT, BRAND, MANUAL_TESTS, REPORT.

## UI skills (required)
- Ran and saved: `npx ui-skills start/categories/list/list --category motion/get baseline-ui`.
- Fetched relevant skills saved under `docs/ui-skills/`: `baseline-ui`, `fixing-motion-performance`, `fixing-accessibility`, `create-design-md`, `improve-ui`, `animation-systems`, `emilkowalski/animate`, `animation-performance`.
- Notes for Dioxus/webview mapping:
  - Tailwind rules apply directly.
  - `motion/react` -> CSS transitions/keyframes/Web Animations/View Transitions with Rust-driven state.
  - Radix/Base UI -> `dioxus-primitives` for keyboard/focus primitives.
  - Must produce `docs/UI_SKILLS_COMPLIANCE.md` mapping every MUST/NEVER/SHOULD.

## Toolchain / environment (this machine)
- Windows 11 host, git repo clean on `main` initially; branch `rust-rewrite` created.
- Node v24.13.0, npm 11.6.2, Python 3.14.2, GitHub CLI present.
- Rust toolchain installed during Stage 0: cargo/rustc/rustfmt/clippy 1.100.1 (stable).
- **Blocker:** no working native linker. MSVC `link.exe` missing; VS 2022 BuildTools C++ workload unattended install failed (exit 1602). GNU toolchain installed but existing MinGW ld is too old/incompatible (`--high-entropy-va` unsupported; dlltool fails), so Rust workspace cannot compile/test locally yet.
- `gh auth status` not checked (no release actions taken).

## Dioxus (mobile/webview) spike notes (docs/web)
- Dioxus 0.7.x is current line (0.7.0 release 2025-10-31; 0.7.12 patch noted 2026-12-10 in release listing). Mobile uses platform webview (wry/tao) with JNI/NDK on Android and WKWebView/objc2 on iOS. Dioxus supports Android/iOS targets, mobile device hot-reload, configurable AndroidManifest/Info.plist.
- Implication: feasible for Rust-only app logic/UI with platform shells; must verify no INTERNET/cleartext injected by templates/tooling in debug/release. Webview performance for Live Lens overlays must be measured (Gate G1).
- Tailwind support exists in Dioxus 0.7; pin and run offline in CI.

## OCR options (to benchmark, no decision yet)
- `ocrs` crate (robertknight/ocrs, MIT/Apache-2.0): pure-Rust OCR using rten models; currently Latin-focused and "early preview" per README; recent crate versions observed (0.14.x line). Good candidate for pure-Rust baseline.
- `rusto-rs` / RustO (byrizki/rusto-rs, MIT code; model licenses vary): pure-Rust MNN/RTen runtime, PP-OCR models; claims mobile bindings and C/FFI; heavier surface and model/license review required.
- `rust-paddle-ocr` / oar-ocr family: use MNN/C++ or ORT bindings in some variants; risk for "all Rust / no hidden networking / mobile build complexity" - needs careful evaluation.
- Platform-native fallback (Android ML Kit bundled / iOS Vision) behind `OcrEngine` trait is allowed by brief only if Rust OCR not accurate enough; still no network/Kotlin/Swift logic.
- Decision deferred to Stage 3 benchmark on synthetic corpus (secret-shaped strings, latency, memory, binary size).

## Existing similar apps / landscape (see NOVELTY.md)
- SecretScan (iOS App Store, Dmytro Polianskyi): on-device screenshot/photo scan for secrets/PII, redaction, local-only positioning. Closest consumer analogue for "scan screenshots for secrets".
- PDF Scanner / AutoRedact / local-redact / doc_redaction / SafeCheck / Keepser Secrets Scanner etc. cover adjacent spaces (PDF redaction, desktop screenshot redaction, repo secret scanning, cloud/mobile app scanning). Few mobile apps combine live camera OCR overlay + secret-specific detection + redaction proof + fingerprint vault + airgap proof.
- Need deeper store/GitHub evidence during implementation; current survey is sufficient for Stage 0/1 planning.

## Key risks identified
1. Local build verification blocked by missing linker (must resolve before any commit).
2. Dioxus mobile webview camera-to-overlay latency may miss Gate G1 (24fps) on mid-range class.
3. Pure-Rust OCR accuracy on secret-shaped strings (API keys, base64, symbols) may be insufficient; fallback plan needed.
4. "No networking crates" and "no INTERNET in merged manifest" must be enforced against Dioxus/wry/mobile template defaults.
5. Embedding ML models via `include_bytes!` impacts binary size; need budget and model choice.
6. iOS signing/IPA requires Apple secrets/macos runner; unsigned IPA limitations must be documented honestly.
