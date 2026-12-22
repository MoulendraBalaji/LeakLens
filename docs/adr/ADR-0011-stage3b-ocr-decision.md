# ADR-0011 — Stage 3b OCR backend comparison and Gate G1 status

- Status: Accepted (Gate G1 remains CLOSED pending real-device & real-photo evidence)
- Date: 2026-12-22
- Supersedes: updates [ADR-0010](ADR-0010-stage3-ocr.md)
- Scope: Stage 3b (`leaklens-ocr`, `xtask/src/ocr_bench`)

## Decision

1. **Pure-Rust `paddle-rten` backend implemented behind `OcrEngine`.** Uses
   `rusto-core` 0.4.1 and `rusto-rten` 0.4.1 directly (avoiding `rusto-rs`'s
   `download` module which shells out to `curl`/`wget`) with embedded
   `ppocrv6-tiny` ONNX models and character dictionary (Apache-2.0, 6.35 MB total,
   build-time and runtime SHA-256 pinned).
2. **Override upstream `PPV6_MODEL_CONFIG` scaling.** Upstream defaults to
   `det_limit_type = "min"`, `det_limit_side_len = 960`, which upscaled thin
   single-line strips to >11 MP. `PaddleRtenOcr::new()` sets
   `limit_type = "max"` and `limit_side_len = 960`, and clears
   `rec.rec_keys_path` so zero disk I/O occurs at runtime.
3. **Keep `baseline` as default preprocessing; `tile` as optional Seal-mode
   candidate.** Reject `contrast-bin`, `upscale2x`, `line-crop`, `pad32`, and
   `upscale2x-pad32` for `paddle-rten` because they worsen overall held-out CER.
4. **Platform-native OCR remains a trait contract only.**
   `leaklens_ocr::platform::PlatformNativeOcr` provides a masked, host-testable
   adapter behind `OcrEngine` without linking proprietary Google ML Kit or Apple
   Vision binaries yet. Adopting ML Kit (bundled AAR via Gradle exception in
   `docs/EXCEPTIONS.md`) or iOS Vision (`objc2-vision`) would change the
   product claim from "100% pure-Rust OCR" to "pure-Rust engine/UI with a
   proprietary on-device platform OCR library."
5. **Gate G1 remains CLOSED.** No Android device was attached to the Windows
   build host and no real-photo corpus has been supplied yet.

## Evidence

See `docs/evidence/stage3b-decision-matrix.md` for full tables:
- Held-out `mono ≥ 12 px` CER: `paddle-rten` **1.13%** (baseline) / **0.53%**
  (tiled) vs `rust-ocrs` 10.88% (baseline) / 8.31% (tiled).
- Held-out host latency p50 / p95: `paddle-rten` **119.7 / 245.1 ms** vs
  `rust-ocrs` 334.2 / 383.0 ms.
- Model footprint: `paddle-rten` **6.35 MB** (Apache-2.0) vs `rust-ocrs`
  12.21 MB (CC BY-SA 4.0).

## Consequences

- `rust-ocrs` remains temporarily in `leaklens-ocr` only for reproducible
  side-by-side comparison (`rten 0.27` and `0.28` both appear in `Cargo.lock`
  as `cargo deny` duplicate warnings). Removing `rust-ocrs` once `paddle-rten`
  passes real-photo evaluation will halve embedded model size and simplify the
  license set.
- `assets/models/LICENSE-Apache-2.0.txt` should be added when `ppocrv6-tiny` is
  finalized for shipping.
- Real-device measurements (`docs/manual-device-test.md`) and real-photo
  captures (`docs/capture-protocol.md`) are required before opening Gate G1 or
  starting Stage 4.
