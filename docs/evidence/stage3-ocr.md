# Stage 3 — Embedded on-device OCR evidence

## What was built

- `crates/leaklens-ocr`: `OcrEngine` trait, masked `OcrText`, masked
  `OcrError`, and the implemented `EmbeddedOcr` backend using `ocrs` 0.14.0 and
  `rten` 0.28.0.
- Two ONNX models are committed under `assets/models/` and embedded with
  `include_bytes!`. `build.rs` pins their SHA-256 hashes and refuses to build on
  mismatch; `verify_embedded_models()` repeats the check at runtime.
- `crates/leaklens-core::SecretInput` gained masked `contains_masked` and
  `eq_masked` comparisons so OCR checks can compare expected tokens without
  exposing raw text.
- `cargo xtask ocr-bench` renders synthetic images in memory with a locally
  embedded DejaVu Sans font, runs one warm-up frame plus N OCR passes per
  sample, scans masked OCR output with `leaklens-core`, and prints only counts.

## Exact benchmark command and environment

```text
cargo run --release -p xtask -- ocr-bench --iterations 3
```

Host: Windows 11, MSVC toolchain, Rust 1.100.1, release profile, 2026-12-21.
The command was run after `cargo xtask verify` was green.

## Measured results

```text
sample aws-access-key token_exact=0/3 detector_kind=3/3
sample github-token token_exact=0/3 detector_kind=0/3
sample slack-token token_exact=0/3 detector_kind=0/3
sample google-api-key token_exact=0/3 detector_kind=0/3
sample bearer-token token_exact=0/3 detector_kind=3/3
sample generic-credential token_exact=0/3 detector_kind=0/3
sample basic-auth-url token_exact=3/3 detector_kind=3/3
sample high-entropy-token token_exact=0/3 detector_kind=3/3
ocr_bench backend=rust-ocrs detector_version=core-0.1.0-stage2 samples=8 iterations_each=3 total_runs=24
models detection_sha256=a917b23dbd9524b465df7e922641b3ff2981623df4ded5a0234004ef2fee7cfe detection_bytes=2499479 recognition_sha256=86c145c2edb96c8caed5b1ebb8f44d706408922211451c309c625157dd6061c5 recognition_bytes=9713177
engine_build_ms=30.4
recognition_latency_ms p50=240.7 p95=263.4 max=417.7
detection token_exact=3/24 detector_kind=12/24
output=masked; no recognized text or fixture text is printed
```

A second identical release run produced the same detection counts and
`engine_build_ms=30.2`,
`recognition_latency_ms p50=253.8 p95=277.6 max=300.7`. Latency varies with
host load; the detection counts are the stable metric used in ADR-0010.

## Interpretation

- `token_exact` requires the recognized string to contain the fixture exactly.
  It is deliberately strict: OCR substitutions, insertions, or case changes all
  count as failures.
- `detector_kind` asks `leaklens-core` whether the expected detector family was
  found in masked OCR output. This is the more product-relevant metric but is
  still only 12/24 on this synthetic corpus.
- The embedded Rust backend is therefore a baseline. These numbers do not
  support a claim of production OCR accuracy, mobile frame pacing, or Live Lens
  readiness.

## Air-gap and secret-handling evidence

- Model source URLs in `assets/models/ATTRIBUTION.md` were used once at
  development time. The app has no download path and no model file I/O.
- Font source URL in `assets/fonts/ATTRIBUTION.md` was used once at development
  time for the benchmark only; the font is not used by the app UI.
- Build and runtime hash checks are covered by the `embedded_models_match_build_pins`
  unit test. `OcrText` debug output is masked by the `ocr_text_is_masked` test.
- `cargo xtask verify` was green: fmt, clippy `-D warnings`, tests, cargo-deny,
  cargo-audit, Android target check, iOS skipped on Windows.
- `cargo audit --deny warnings` ignores `RUSTSEC-2026-0192` (unmaintained, not
  vulnerable `ttf-parser`) because it is a dev-only transitive dependency of the
  benchmark font rasterizer and is absent from every app crate. This is an
  explicit, documented exception, not a claim that the dependency graph has no
  advisories.

## Limitations

- Synthetic screenshots only; no camera frames, real photos, low light, motion
  blur, rotations, or non-Latin scripts.
- Desktop host only; latency numbers are not mobile device numbers and are not
  Gate G1 frame-pacing evidence.
- Memory usage, binary-size delta, and real-device power were not measured.
- Platform-native and Paddle/MNN backends were not benchmarked; no claim is made
  about them being better or worse.
- Debug OCR tests are intentionally slower than release because RTen/ONNX
  inference is unoptimized in debug builds.
