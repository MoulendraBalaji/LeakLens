# OCR model attribution

The two ONNX models in this directory are the pre-trained Ocrs models published
by Robert Knight and licensed under CC BY-SA 4.0. They were downloaded once at
development time and are embedded into the Rust binary with `include_bytes!`.
The app never downloads, opens, or writes a model at runtime.

| File | Source | SHA-256 | Bytes |
|---|---|---|---:|
| `text-detection.onnx` | `https://ocrs-models.s3-accelerate.amazonaws.com/text-detection.onnx` | `a917b23dbd9524b465df7e922641b3ff2981623df4ded5a0234004ef2fee7cfe` | 2499479 |
| `text-recognition.onnx` | `https://ocrs-models.s3-accelerate.amazonaws.com/text-recognition.onnx` | `86c145c2edb96c8caed5b1ebb8f44d706408922211451c309c625157dd6061c5` | 9713177 |

Model card: `https://huggingface.co/robertknight/ocrs`. The models were trained
on HierText and synthetic data; the model card declares `cc-by-sa-4.0`. The full
license text is in `LICENSE-CC-BY-SA-4.0.txt`.

`crates/leaklens-ocr/build.rs` refuses to build if either committed file no
longer matches the reviewed hash above. `verify_embedded_models()` repeats the
check at runtime against the embedded bytes.
