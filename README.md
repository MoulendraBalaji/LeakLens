<p align="center">
  <img src="assets/brand/rendered/readme-banner.png" alt="LeakLens — Measure what you expose." width="100%" />
</p>

<p align="center">
  <a href="REPORT.md"><img src="https://img.shields.io/badge/Gate%20G1-DEFERRED%20(unmeasured)-FF4B1F?style=flat-square" alt="Gate G1 Deferred" /></a>
  <a href="FEATURES.md"><img src="https://img.shields.io/badge/Status-Beta%20Pre--Release-1F3BFF?style=flat-square" alt="Beta Pre-Release" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-BFF3D2?style=flat-square&labelColor=111110" alt="MIT License" /></a>
</p>

> **Honest Status Notice**
> - **Gate G1:** `DEFERRED – unmeasured on device` (never marked passed).
> - **OCR accuracy:** not yet validated on real-world photos (`paddle-rten` synthetic `mono ≥ 12 px` held-out CER is `1.13%`).
> - **Mobile packages:** **Android APK (`9.50 MB`, `arm64-v8a` + `armeabi-v7a` + `x86_64`), Android AAB (`8.15 MB`), and iOS `.ipa` (`395 KB`, unsigned sideload-only) are all published in [`v0.1.0-beta.5`](https://github.com/MoulendraBalaji/LeakLens/releases/tag/v0.1.0-beta.5)** — air-gap, ELF `DT_NEEDED`, 16 KB alignment, `zipalign`, and `apksigner` verified in GitHub Actions run `51578846304` (zero permissions in `aapt2 dump permissions`; zero ATS exceptions in `Info.plist`). `v0.1.0-beta.5` fixes the WebView `data:text/html` `403` error from `v0.1.0-beta.4` by serving the UI from an in-memory `https://leaklens.local/` virtual origin (zero network access, zero JS, zero `allowFileAccess`), removes the duplicate bottom bar, tints system bars to match each pillar, and wires real interactive `app://` flows (`Paste`/`Look`, `File`, `Diff`, `Triage`, `Seal`/`Copy sealed`, `Receipt`/`Share`, `Device Check`, `Airplane Test` reading real OS permissions, `Runbooks`, `Vault` SHA-256 fingerprints, and `Settings`). Android is debug-signed until `ANDROID_KEYSTORE_*` secrets are added; iOS is unsigned until Apple signing secrets are added. CameraX/AVFoundation Live Lens OCR binding is not yet linked into the native shell.
> - **Redaction Proof:** labelled `best-effort` — cannot prove absence of text the OCR cannot read.

## Screens (Headless Chromium Preview)

<p align="center">
  <img src="docs/evidence/screenshots/measure-390x844-daylight.png" alt="MEASURE Daylight" width="196" />
  &nbsp;&nbsp;
  <img src="docs/evidence/screenshots/measure-390x844-night.png" alt="MEASURE Night" width="196" />
  &nbsp;&nbsp;
  <img src="docs/evidence/screenshots/seal-daylight.png" alt="SEAL Daylight" width="196" />
  &nbsp;&nbsp;
  <img src="docs/evidence/screenshots/prove-daylight.png" alt="PROVE Daylight" width="196" />
</p>

<p align="center">
  <img src="docs/evidence/screenshots/live-lens-daylight.png" alt="Live Lens" width="196" />
  &nbsp;&nbsp;
  <img src="docs/evidence/screenshots/triage-daylight.png" alt="Triage Deck" width="196" />
  &nbsp;&nbsp;
  <img src="docs/evidence/screenshots/receipt-daylight.png" alt="Redaction Receipt" width="196" />
  &nbsp;&nbsp;
  <img src="docs/evidence/screenshots/settings-daylight.png" alt="Service Panel Settings" width="196" />
</p>

### Motion Filmstrip (`iris-wipe`: MEASURE → SEAL, 0 → 700 ms)

<p align="center">
  <img src="assets/brand/rendered/motion-banner.png" alt="Iris wipe motion filmstrip — MEASURE orange to SEAL blue" width="100%" />
</p>

> The Klein blue (`#1F3BFF`) expanding circle at `060ms`–`240ms` is the **`.iris-wipe` pillar transition** (`transform: scale(0 → 1.05)` rising from the Lens Ring center) that carries the user from the **MEASURE** orange field into the **SEAL** blue field. Raw individual strips live under [`docs/evidence/motion/`](docs/evidence/motion/).

## Workspace Crates

| Crate | Purpose | Unsafe |
|---|---|---|
| `crates/leaklens-core` | 42-rule catalog, Luhn/Verhoeff/CRC32/JWT validators, diff parser, entropy topography, scoring, redaction, JSON/MD/SARIF 2.1.0 reports, custom rules | `#![forbid(unsafe_code)]` |
| `crates/leaklens-ocr` | `paddle-rten` (`ppocrv6-tiny`, Apache-2.0, 6.35 MB, SHA-pinned), live frame fusion, adaptive OCR controller, opaque pixel sealing, residual check, receipts | `#![forbid(unsafe_code)]` |
| `crates/leaklens-vault` | HKDF + OCR-normalized HMAC-SHA-256 fingerprints, min entropy/length gate, ChaCha20-Poly1305 AEAD storage | `#![forbid(unsafe_code)]` |
| `crates/leaklens-platform` | `KeyStore`, `PermissionInspector`, and desktop/test mocks | `#![forbid(unsafe_code)]` |
| `crates/leaklens-app` | SQUINT theme (WCAG AA checked), voice catalog, `EyeState`, `Presence`, `LensRingState`, strict-CSP HTML/SVG renderer, Triage Deck, Airlock, Burn, Device Check, Runbooks, Masked History | `#![forbid(unsafe_code)]` |
| `xtask` | `verify`, `gates`, `icons`, `screenshots`, `motion-film`, `ocr-bench`, `docs`, `sbom` | — |

## Verify Locally (Windows PowerShell)

```powershell
cargo xtask verify          # fmt, clippy -D warnings, tests, deny, audit, gates, Android check
cargo xtask docs            # regenerate FEATURES.md and DETECTORS.md
cargo xtask sbom            # emit CycloneDX 1.5 SBOM + SHA256SUMS.txt under dist/
cargo xtask icons           # render Android/iOS/splash/banner PNGs via resvg
cargo xtask screenshots     # capture 5 viewports x 2 themes via headless Chrome
cargo xtask motion-film     # capture 4 filmstrips and assert pixel delta > 0
```

## Documentation

| Doc | Contents |
|---|---|
| [REPORT.md](REPORT.md) | Verified vs unverified status & Gate G1 closeout checklist |
| [FEATURES.md](FEATURES.md) | Generated feature ledger (`beta` vs `done`) |
| [DETECTORS.md](DETECTORS.md) | Generated 42-rule detector catalog |
| [DESIGN.md](DESIGN.md) & [docs/DESIGN_SYSTEM.md](docs/DESIGN_SYSTEM.md) | SQUINT palette, contrast ratios, typography, components |
| [docs/MOTION.md](docs/MOTION.md) & [motion.toml](motion.toml) | Motion tokens, transitions, haptic map |
| [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) | Crate graph & air-gap enforcement |
| [docs/SECURITY.md](docs/SECURITY.md) & [SECURITY.md](SECURITY.md) | STRIDE threat model & disclosure policy |
| [PRIVACY.md](PRIVACY.md) | What is and is never stored |
| [docs/RELEASE.md](docs/RELEASE.md) | Verification, signing secrets, sideload limits |
| [docs/TESTING.md](docs/TESTING.md) & [docs/PERF.md](docs/PERF.md) | Test matrix & host-only timings |
| [docs/adr/](docs/adr/) | Architecture Decision Records (`0001`–`0013`) |

## License

MIT — see [LICENSE](LICENSE). Bundled OFL fonts live in `assets/fonts/squint/`. Default OCR weights (`ppocrv6-tiny`) are Apache-2.0 (`assets/models/ATTRIBUTION.md`). Legacy `rust-ocrs` (CC BY-SA 4.0) is gated behind non-default feature `legacy-ocrs` and is OFF in release builds.

<p align="center">
  <img src="assets/brand/rendered/logo-banner.png" alt="LeakLens logo banner" width="100%" />
</p>
