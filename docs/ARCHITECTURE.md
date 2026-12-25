# Architecture (`LeakLens` Rust Rewrite)

```mermaid
flowchart TD
    UI["leaklens-app (SQUINT HTML/SVG, Presence, Eye, LensRing, Triage, Burn, PROVE)"]
    CORE["leaklens-core (42 rules, validators, diff, topography, scoring, redaction, SARIF/JSON/MD)"]
    OCR["leaklens-ocr (paddle-rten PP-OCRv6 Tiny, live fusion, adaptive rate, seal + pixel residual check)"]
    VAULT["leaklens-vault (HKDF, HMAC-SHA-256 fingerprints, ChaCha20-Poly1305 AEAD)"]
    PLAT["leaklens-platform (KeyStore, PermissionInspector, desktop mocks)"]
    XTASK["xtask (verify, gates, icons, screenshots, motion-film, ocr-bench, docs, sbom)"]

    UI --> CORE
    OCR --> CORE
    VAULT --> CORE
    UI --> PLAT
    VAULT --> PLAT
    XTASK --> UI
    XTASK --> OCR
    XTASK --> CORE
```

## Air-Gap Enforcement & UI Layer (`ADR-0015` Path B)

- Zero networking crates permitted (`deny.toml`).
- `rusto-core` + `rusto-rten` used directly (excluding `rusto-rs`'s `curl`/`wget` downloader).
- Strict CSP on mobile WebViews: `default-src 'none'; script-src 'self'; style-src 'self' 'unsafe-inline'; font-src 'self'; img-src 'self' data:;`.
- Mobile UI loads `https://leaklens.local/` (Android) or bundle origin (iOS) **once** at cold start; **zero full-page reloads**. State transitions patch the DOM in place via an audited 359-line local JS runtime (`assets/js/app.js`, capped `<= 400` lines and scanned for network APIs by `cargo xtask verify`).
- Native shells (`MainActivity.kt` / `LeakLensApp.swift`) provide Camera2/AVFoundation, Photo Picker/PHPicker, Document Picker, explicit-only clipboard, `WindowInsets`, haptics, and R8/air-gap enforcement; see `docs/EXCEPTIONS.md` for line counts.
- Local OFL fonts and SHA-256-pinned embedded models only.
- `legacy-ocrs` (`ocrs` / CC BY-SA 4.0 weights) stays behind a non-default feature OFF in release builds (checked by `cargo xtask gates`).

## Safety & Unsafe Code

All five library/app crates declare `#![forbid(unsafe_code)]`. Zero `unsafe`
blocks exist in the workspace (`docs/UNSAFE.md`).
