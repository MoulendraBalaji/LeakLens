# Testing Strategy & Manual Device Plan

## Automated Checks (`cargo xtask verify`)

- `cargo fmt --all --check`
- `cargo clippy --workspace --all-targets --all-features -- -D warnings`
- `cargo test --workspace --all-features` (unit, corpus, proptest, canary leak regression)
- `cargo deny check` (banned networking crates, licenses, sources, advisories)
- `cargo audit --deny warnings --ignore RUSTSEC-2026-0192`
- `cargo xtask gates` (`motion.toml` + compositor-only CSS, deferred-G1 `features.toml`, default OCR graph free of `legacy-ocrs`)
- `cargo check --target aarch64-linux-android` (all 5 crates)
- `cargo xtask motion-film` & `cargo xtask screenshots` (headless Chromium)

## Manual Physical-Device Test Matrix (Not Verified Here)

Run alongside `docs/manual-device-test.md` and `docs/capture-protocol.md` (fake
secrets only):

1. **Lighting & optics:** dim room, overhead glare, glossy OLED reflections, moiré subpixel grid, 25–70 cm distances, ±25° angles.
2. **Display sizes & text:** 10–28 px mono, 4K monitors, dark vs light IDE themes, split-screen/tablet.
3. **Permissions & lifecycle:** deny camera permission → verify dry copy (`"No camera, no eyes. Your call."`), process death during Burn Session, app backgrounding.
4. **Offline check:** Airplane Mode ON + Wi-Fi OFF; inspect APK with `aapt2 dump permissions` confirming zero `INTERNET`.
5. **In-app Device Check:** run the 2-minute PROVE diagnostic on at least one mid-range Android device and one iPhone class before promoting any `beta` feature to `stable`.
