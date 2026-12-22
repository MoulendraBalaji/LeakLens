# OCR model attribution

All models in this directory were downloaded once at development time and are
embedded into the Rust binary with `include_bytes!`. The app never downloads,
opens, or writes a model at runtime.

## Ocrs models (`OcrBackend::RustOcrs`)

Pre-trained Ocrs models published by Robert Knight and licensed under
CC BY-SA 4.0.

| File | Source | SHA-256 | Bytes |
|---|---|---|---:|
| `text-detection.onnx` | `https://ocrs-models.s3-accelerate.amazonaws.com/text-detection.onnx` | `a917b23dbd9524b465df7e922641b3ff2981623df4ded5a0234004ef2fee7cfe` | 2499479 |
| `text-recognition.onnx` | `https://ocrs-models.s3-accelerate.amazonaws.com/text-recognition.onnx` | `86c145c2edb96c8caed5b1ebb8f44d706408922211451c309c625157dd6061c5` | 9713177 |

Model card: `https://huggingface.co/robertknight/ocrs`. The models were trained
on HierText and synthetic data; the model card declares `cc-by-sa-4.0`. The full
license text is in `LICENSE-CC-BY-SA-4.0.txt`.

## PP-OCRv6 Tiny models (`OcrBackend::RustPaddle`)

Pre-converted `ppocrv6-tiny` ONNX models and character dictionary hosted by
`byrizki/rusto-models` (PaddleOCR PP-OCRv6, Apache-2.0).

| File | Source | SHA-256 | Bytes |
|---|---|---|---:|
| `ppocrv6-tiny/det.onnx` | `https://huggingface.co/byrizki/rusto-models/resolve/main/ppocrv6-tiny/det.onnx` | `f42c0fbd294d95eac1a550e131b277dac97462c8025fa4b6c3cec1b7894bd3d5` | 1829618 |
| `ppocrv6-tiny/rec.onnx` | `https://huggingface.co/byrizki/rusto-models/resolve/main/ppocrv6-tiny/rec.onnx` | `e16e242de5937ad92609223f19bc2aff3727ee40b095f996907c24749bad251b` | 4489813 |
| `ppocrv6-tiny/dict.txt` | `https://huggingface.co/byrizki/rusto-models/resolve/main/ppocrv6-tiny/dict.txt` | `c5cbe34ef40c29c4df07ed012bf96569cb69a2d2a01a07027e9f13cb832bd9cd` | 27156 |

Model repo: `https://huggingface.co/byrizki/rusto-models` (Apache-2.0). If
`ppocrv6-tiny` is selected for shipping, add the full Apache-2.0 license text
file to this directory.

`crates/leaklens-ocr/build.rs` refuses to build if any committed model or
dictionary file no longer matches the reviewed hash above.
`verify_embedded_models()` and `verify_paddle_models()` repeat the checks at
runtime against the embedded bytes.
