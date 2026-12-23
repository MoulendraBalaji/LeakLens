<p align="center">
  <img src="assets/brand/rendered/readme-banner.png" alt="LeakLens — Measure what you expose." width="100%">
</p>

# LeakLens (Rust Rewrite — Beta)

**Measure what you expose.**

An offline-first, pure-Rust pocket exposure instrument built around **SQUINT**:
an eye whose pupil is a horizontal redaction bar. Three pillars own the whole
screen in one flat color: **MEASURE** (Flare `#FF4B1F`), **SEAL** (Klein
`#1F3BFF`), and **PROVE** (Lab mint `#BFF3D2`).

> **Status: Beta Pre-Release**
> - **Gate G1:** `DEFERRED – unmeasured on device` (never passed)
> - **OCR accuracy not yet validated on real-world photos.**
> - **Redaction Proof is `best-effort`:** it cannot prove absence of text the OCR cannot read.

## Screenshots (Headless Chromium — Desktop Harness)

| MEASURE (Daylight) | MEASURE (Night) | SEAL (Daylight) | PROVE (Daylight) |
|---|---|---|---|
| ![MEASURE Daylight](docs/evidence/screenshots/measure-390x844-daylight.png) | ![MEASURE Night](docs/evidence/screenshots/measure-390x844-night.png) | ![SEAL Daylight](docs/evidence/screenshots/seal-daylight.png) | ![PROVE Daylight](docs/evidence/screenshots/prove-daylight.png) |

Iris wipe filmstrip (`0, 60, 120, 240, 420, 700 ms`):

![Iris wipe filmstrip](docs/evidence/motion/iris-wipe-filmstrip.png)

## Architecture

| Crate | Purpose | Unsafe |
|---|---|---|
| `crates/leaklens-core` | 42-rule catalog, Luhn/Verhoeff/CRC32/JWT validators, entropy topography, diff parser, scoring, redaction, JSON/MD/SARIF 2.1.0 reports, custom rules | `#![forbid(unsafe_code)]` |
| `crates/leaklens-ocr` | `paddle-rten` (`ppocrv6-tiny`, Apache-2.0, 6.35 MB, SHA-pinned), `FrameTransform`, `FindingFuser`, `AdaptiveOcrController`, opaque pixel sealing, residual check, receipts | `#![forbid(unsafe_code)]` |
| `crates/leaklens-vault` | Keyed OCR-normalized HMAC-SHA-256 fingerprints, min length/entropy checks, ChaCha20-Poly1305 AEAD storage | `#![forbid(unsafe_code)]` |
| `crates/leaklens-platform` | `KeyStore`, `PermissionInspector`, and desktop/test mocks | `#![forbid(unsafe_code)]` |
| `crates/leaklens-app` | SQUINT theme (WCAG AA checked), voice catalog, `EyeState`, `Presence`, `LensRingState`, strict-CSP HTML/SVG renderer, Triage Deck, Airlock, Burn, Device Check, Runbooks, Masked History | `#![forbid(unsafe_code)]` |
| `xtask` | `verify`, `verify-history`, `gates`, `icons`, `screenshots`, `motion-film`, `ocr-bench`, `docs`, `sbom` | — |

## Verify Locally (Windows / PowerShell)

```powershell
cargo xtask verify          # fmt, clippy -D warnings, tests, deny, audit, gates, Android check
cargo xtask docs            # regenerate FEATURES.md and DETECTORS.md
cargo xtask sbom            # emit CycloneDX 1.5 SBOM + SHA256SUMS.txt under dist/
cargo xtask icons           # render Android/iOS/splash/banner PNGs via resvg
cargo xtask screenshots     # capture 5 viewports x 2 themes via headless Chrome
cargo xtask motion-film     # capture 4 filmstrips and assert pixel delta > 0
```

## Key Docs

- [REPORT.md](REPORT.md) — Final verification status and Gate G1 closeout checklist
- [FEATURES.md](FEATURES.md) — Generated from `features.toml`
- [DETECTORS.md](DETECTORS.md) — Generated from the 42-rule registry
- [DESIGN.md](DESIGN.md) & [docs/DESIGN_SYSTEM.md](docs/DESIGN_SYSTEM.md)
- [docs/MOTION.md](docs/MOTION.md) & [motion.toml](motion.toml)
- [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md)
- [docs/SECURITY.md](docs/SECURITY.md) & [SECURITY.md](SECURITY.md)
- [PRIVACY.md](PRIVACY.md)
- [docs/RELEASE.md](docs/RELEASE.md)
- [docs/TESTING.md](docs/TESTING.md) & [docs/PERF.md](docs/PERF.md)
- [docs/UI_SKILLS_COMPLIANCE.md](docs/UI_SKILLS_COMPLIANCE.md)
- [docs/adr/](docs/adr/) — Architecture Decision Records (`0001`–`0013`)

## License

MIT — see [LICENSE](LICENSE). Bundled OFL font licenses live in
`assets/fonts/squint/`. Default OCR weights (`ppocrv6-tiny`) are Apache-2.0
(see `assets/models/ATTRIBUTION.md`). Legacy `rust-ocrs` (CC BY-SA 4.0) is
gated behind non-default feature `legacy-ocrs` and is OFF in release builds.
