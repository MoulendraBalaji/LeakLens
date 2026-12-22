# ADR-0010 — Stage 3 on-device OCR backend

- Status: Accepted with measured limitations
- Date: 2026-12-21
- Scope: Stage 3 (`leaklens-ocr`, benchmark tooling)

## Decision

1. `leaklens-ocr` defines an `OcrEngine` trait that accepts decoded RGB8 pixels
   and returns `OcrText`, whose only text field is a `SecretInput`.
2. `OcrBackend::RustOcrs` is the implemented baseline. It uses `ocrs` 0.14 and
   `rten` 0.28 with the pre-trained Ocrs ONNX models embedded by
   `include_bytes!`.
3. `build.rs` rejects any model file whose SHA-256 differs from the reviewed
   pin, and `verify_embedded_models()` checks the embedded bytes again at
   runtime. No model is downloaded, opened, or written by the app.
4. `RustPaddle` and `PlatformNative` remain named but unimplemented backends.
   They are not claimed as selected or production-ready.
5. `cargo xtask ocr-bench` renders eight synthetic secret-shaped strings in
   memory with a locally embedded font, runs OCR off the UI path, scans masked
   output with `leaklens-core`, and prints metrics without recognized text.

## Evidence and decision basis

`docs/evidence/stage3-ocr.md` records the release-profile benchmark. On the
2026-12-21 Windows/MSVC host, token-exact recognition was 3/24 and the expected
detector family was found in 12/24 runs. This is enough to keep the embedded
Rust backend as a baseline, not enough to claim general OCR accuracy or to
close the platform-fallback question.

## Consequences

- Claiming "OCR works" without the benchmark numbers is not allowed.
- Live Lens (P0.3) and Gate G1 are still unproven; camera and overlay frame
  pacing are not part of this decision.
- The benchmark font pulls an unmaintained (not vulnerable) `ttf-parser`
  transitive dependency into `xtask` only. `cargo xtask verify` documents and
  ignores that single advisory; no app crate depends on it.
- If later real-device evidence fails, the fallback remains platform on-device
  OCR behind the same trait, with another ADR and benchmark evidence.
