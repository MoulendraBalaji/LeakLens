# ADR-0012 — Adopt `paddle-rten` as primary OCR, feature-gate `rust-ocrs`, defer Gate G1

- Status: Accepted (user decision, 2026-12-23)
- Date: 2026-12-23
- Updates: [ADR-0011](ADR-0011-stage3b-ocr-decision.md)
- Scope: Stage 3b closeout → Stages 4–11

## Decision

1. **`paddle-rten` is the primary OCR backend** (`baseline` default; `tile`
   optional for Seal mode). `platform-native` remains an unlinked contract.
2. **`rust-ocrs` is retained behind a non-default cargo feature
   (`legacy-ocrs`)** that is **OFF** in all default and release builds. When
   `legacy-ocrs` is off, `ocrs`, `rten 0.28`, `rten-imageproc`, and the
   CC BY-SA 4.0 ONNX weights are neither compiled nor embedded.
   `cargo xtask verify` continues to compile/test `--all-features` so the
   fallback path stays green until real-photo validation allows removal.
3. **Gate G1 is DEFERRED – unmeasured on device** (not passed). The user chose
   to skip fake-secret photo capture and physical-device testing for now and
   proceed through Stage 4 → Stage 11 with mandatory mitigations:
   - Never claim Gate G1 "passed" anywhere.
   - Features depending on real-world OCR accuracy or device frame pacing (Live
     Lens, Secret Sonar overlays, Redaction Proof, image Seal, Airlock) are
     marked `beta` ("Unverified on device") in `features.toml`; CI rejects
     `stable` without recorded device evidence.
   - Releases are published as **pre-releases (Beta)** with a visible
     "OCR accuracy not yet validated on real-world photos" notice.
   - Build and test desktop-verifiable mitigations: recall-first
     over-redaction, manual redaction fallback, secondary pixel-level residual
     check for "best-effort" Redaction Proof, honest OCR confidence + verify
     step, adaptive-rate OCR worker, emulator smoke-test script, and an in-app
     local-only Device Check diagnostic.

## Consequences

- Default release builds embed only `ppocrv6-tiny` (Apache-2.0, 6.35 MB) and
  never distribute CC BY-SA 4.0 weights.
- `rust-ocrs` stays buildable under `--features legacy-ocrs` for comparison
  until real-photo validation passes.
- Real-device and real-photo validation remain an explicit closeout checklist
  in `REPORT.md`.
