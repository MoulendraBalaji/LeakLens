# Changelog

## 0.1.0-beta.1 (2026-12-23) — `rust-rewrite` Beta Pre-Release

**Gate G1:** `DEFERRED – unmeasured on device`.
**OCR accuracy not yet validated on real-world photos.**

- Rolled back uncommitted Field Instrument drafts and implemented **SQUINT**
  design system (`Bricolage Grotesque`, `Doto`, `Martian Mono`, Flare/Klein/Mint,
  Daylight & Night with WCAG AA `#5C73FF` fix, Eye, Lens Ring, Presence,
  `motion.toml` + `xtask` gates, `resvg` icons, screenshot pack, motion
  filmstrips).
- Adopted `paddle-rten` (`ppocrv6-tiny`, Apache-2.0, 6.35 MB) as primary OCR;
  gated `legacy-ocrs` OFF in default/release builds (`ADR-0012`).
- Expanded `leaklens-core` to 42 rules (36 secret + 6 opt-in PII), Luhn,
  Verhoeff, GitHub CRC32, JWT validators, placeholder suppression, unified diff
  parser, Entropy Topography, custom rules, and JSON/Markdown/SARIF 2.1.0
  reports.
- Implemented `leaklens-vault` (HKDF, OCR-normalized HMAC-SHA-256,
  ChaCha20-Poly1305 AEAD).
- Implemented opaque pixel sealing, secondary pixel-level residual contrast
  check, `"best-effort"` Redaction Proof, content-free Receipts, Airlock
  MIME/size gate, and zeroizing Burn Session.
- Added PROVE Device Check evaluator, offline rotation runbooks, opt-in masked
  history, canary leak-regression test, STRIDE threat model, SHA-pinned CI and
  release workflows, Dependabot, and CycloneDX 1.5 SBOM generator.
