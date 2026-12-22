# Stage 3b — OCR Decision Matrix & Evidence

## Summary

- **Gate G1 verdict:** **CLOSED** (no Android device was attached to the build
  host; `adb devices -l` returned empty, so real-device preview FPS, animation
  frame time, OCR throughput, memory, and 5-minute thermal stability are **not
  measured**).
- **Stage 4:** **NOT STARTED.**
- **OCR backend finding (synthetic host corpus):** Adding `paddle-rten`
  (`PP-OCRv6 Tiny` via `rusto-core` 0.4.1 + `rusto-rten` 0.4.1, Apache-2.0,
  embedded with SHA-256 build/runtime pins) **beat `rust-ocrs` decisively on
  every measured metric** once `det.limit_type` was changed from upstream's
  `"min"` (960 px) to `"max"` (960 px).
- **Output discipline:** Every benchmark run was counts-only. No fixture text or
  recognized text was printed or stored.

## Environment and exact commands

Host: Windows 11, MSVC toolchain, Rust 1.100.1, release profile, 2026-12-22.
All metrics below are **desktop host numbers, not mobile device measurements**.

```powershell
cargo run --release -p xtask -- ocr-bench --backend all --variants baseline --split both --iterations 1
cargo run --release -p xtask -- ocr-bench --backend rust-ocrs --variants upscale,contrast,line-crop,tile,pad,upscale-pad --split both --iterations 1
cargo run --release -p xtask -- ocr-bench --backend paddle-rten --variants baseline --split both --iterations 1
cargo run --release -p xtask -- ocr-bench --backend paddle-rten --variants upscale,contrast,line-crop,tile,pad,upscale-pad --split both --iterations 1
```

Corpus: 104 synthetic single-line renders (`dev=52`, `heldout=52`), covering
`mono`/`sans`, `10–28 px`, light/dark themes, terminal/IDE/`.env`/JSON/YAML
styles, and 9 degradations (clean, subpixel, JPEG 40, blur, rot +5°, rot −5°,
moiré, low contrast, combined).

Model pins:
- `rust-ocrs`: `text-detection.onnx` (2,499,479 B) + `text-recognition.onnx`
  (9,713,177 B) = **12,212,656 B** (11.65 MiB), CC BY-SA 4.0.
- `paddle-rten`: `det.onnx` (1,829,618 B) + `rec.onnx` (4,489,813 B) +
  `dict.txt` (27,156 B) = **6,346,587 B** (6.05 MiB), Apache-2.0 (**48% smaller**).

## Root-cause bug fixed during benchmarking

Upstream `rusto-core` `PPV6_MODEL_CONFIG` sets `det_limit_type = "min"` with
`det_limit_side_len = 960`. On thin horizontal single-line strips (e.g. ~600×48),
`"min"` upscales the short side to 960 px (~12,000×960, >11 MP), causing a
single blank frame to take >3 minutes in debug mode and stalling the first
release run past 300 s. Switching to `limit_type = "max"`, `limit_side_len = 960`
in `crates/leaklens-ocr/src/lib.rs` completed all 104 samples in ~15 s.

## Decision matrix

| Criterion | `rust-ocrs` (`ocrs` 0.14 + `rten` 0.28) | **`paddle-rten` (`rusto-core`/`rusto-rten` 0.4.1 + `ppocrv6-tiny`)** | `platform-native` (ML Kit bundled / iOS Vision) |
|---|---|---|---|
| Held-out CER (all, n=52) | 0.1610 (`tile`: 0.1289) | **0.0393** (`tile`: **0.0347**) | Not measured (no device) |
| Held-out `mono ≥ 12 px` CER (n=25) | 0.1088 (`tile`: 0.0831) | **0.0113** (`tile`: **0.0053**) | Not measured (no device) |
| Dev `mono ≥ 12 px` CER (n=25) | 0.1212 (`upscale2x-pad32`: 0.0892) | **0.0080** (`tile`: 0.0186) | Not measured (no device) |
| Held-out exact match | 7/52 (13.5%) | **23/52 (44.2%)** (`tile`: **27/52**) | Not measured |
| Held-out `detector_kind` | 22/52 (42.3%) | **33/52 (63.5%)** (`tile`: **39/52**) | Not measured |
| Held-out `region_recall` (synthetic) | 49/52 (94.2%) | **52/52 (100.0%)** | Not measured |
| Held-out `mean_word_coverage` | 0.597 | **1.000** | Not measured |
| Held-out `rot+5` / `rot-5` CER | 0.2692 / 0.4557 | **0.0165 / 0.0211** | Not measured |
| Real-photo `region_recall` (≥ 85% target) | Not measured | Not measured | Not measured |
| Host latency p50 / p95 (baseline) | 334.2 / 383.0 ms | **119.7 / 245.1 ms** (dev: 59.5 / 160.8 ms) | Not measured |
| Embedded asset size | 12.21 MB | **6.35 MB** | Android AAR adds proprietary binary; iOS 0 MB (OS) |
| Peak memory (mobile) | Not measured | Not measured | Not measured |
| License | MIT/Apache crates; **CC BY-SA 4.0** models | MIT/Apache crates; **Apache-2.0** models | **Proprietary** Google / Apple |
| Offline guarantee | 100% embedded, no I/O | 100% embedded, no I/O (downloader crate excluded) | Bundled ML Kit (no Play download) / OS Vision; harder to audit |
| Pure-Rust claim | Yes (100% Rust + embedded weights) | Yes (100% Rust + embedded weights) | **No** — proprietary Google/Apple native OCR |
| Maintenance risk | `ocrs` early preview; Latin only | `rusto-core` 0.4.x young crate; pins `rten` 0.27 (dup with 0.28 until `ocrs` dropped) | Vendor API/AAR churn; Gradle exception required |

## Preprocessing variants (A.3 — before/after)

### `rust-ocrs`

| Variant | Dev CER | Dev `mono≥12` CER | Held-out CER | Held-out `mono≥12` CER | Held-out exact | Held-out `detector_kind` | Held-out `region_recall` | Held-out p50 / p95 ms |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| `baseline` | 0.1580 | 0.1212 | 0.1610 | 0.1088 | 7/52 | 22/52 | 49/52 | 334.2 / 383.0 |
| `upscale2x` | 0.1444 | 0.1185 | 0.1340 | 0.1042 | 8/52 | 22/52 | 49/52 | 346.8 / 437.2 |
| `contrast-bin` | 0.4793 | 0.3609 | 0.3986 | 0.3255 | 3/52 | 7/52 | 48/52 | 340.9 / 379.9 |
| `line-crop` | 0.1663 | 0.1119 | 0.1467 | 0.1110 | 4/52 | 21/52 | 48/52 | 713.8 / 895.5 |
| `tile` | 0.1438 | 0.1225 | **0.1289** | **0.0831** | 4/52 | **27/52** | **50/52** | 1054.3 / 1234.8 |
| `pad32` | 0.1515 | 0.1158 | 0.1560 | 0.1118 | 6/52 | 22/52 | 49/52 | 249.9 / 408.6 |
| `upscale2x-pad32` | **0.1308** | **0.0892** | 0.1420 | 0.1080 | **8/52** | 23/52 | 49/52 | 332.9 / 393.1 |

No `rust-ocrs` variant meets the proposed `≤ 5%` held-out `mono ≥ 12 px` CER
criterion.

### `paddle-rten`

| Variant | Dev CER | Dev `mono≥12` CER | Held-out CER | Held-out `mono≥12` CER | Held-out exact | Held-out `detector_kind` | Held-out `region_recall` | Held-out p50 / p95 ms |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| **`baseline`** | **0.0349** | **0.0080** | 0.0393 | 0.0113 | 23/52 | 33/52 | **52/52** | 119.7 / 245.1 |
| `upscale2x` | 0.0621 | 0.0479 | 0.0507 | 0.0083 | 24/52 | 35/52 | 52/52 | 178.2 / 208.4 |
| `contrast-bin` | 0.2941 | 0.1944 | 0.2874 | 0.2500 | 4/52 | 15/52 | 51/52 | 89.5 / 178.4 |
| `line-crop` | 0.0450 | 0.0146 | 0.0600 | 0.0151 | 19/52 | 33/52 | 52/52 | 264.8 / 356.9 |
| `tile` | 0.0391 | 0.0186 | **0.0347** | **0.0053** | **27/52** | **39/52** | **52/52** | 251.8 / 546.2 |
| `pad32` | 0.0438 | 0.0107 | 0.0456 | 0.0106 | 20/52 | 33/52 | 52/52 | **89.2 / 125.3** |
| `upscale2x-pad32` | 0.0598 | 0.0479 | 0.0516 | 0.0166 | 21/52 | 33/52 | 51/52 | 157.3 / 187.8 |

Preprocessing rule ("keep only what improves held-out CER"):
- **Keep `baseline`** as the default fast path for `paddle-rten` (`119.7 ms`
  p50, `0.0393` held-out CER, `0.0113` `mono ≥ 12 px`).
- **Keep `tile` as an optional high-accuracy/Seal-mode candidate** (improves
  held-out CER `0.0393 → 0.0347`, `mono ≥ 12 px` `0.0113 → 0.0053`, and
  `detector_kind` `33/52 → 39/52`, at 2.1× latency).
- **Reject** `contrast-bin` (severe degradation on both backends), `upscale2x`,
  `line-crop`, `pad32`, and `upscale2x-pad32` (all worsen overall held-out CER
  on `paddle-rten`).

## Failure diagnosis & recall-first caveat

- **Failure breakdown (`baseline`, held-out, n=52):**
  - `rust-ocrs`: `detection=4`, `segmentation=0`, `recognition=41`.
  - `paddle-rten`: `detection=0`, `segmentation=0`, `recognition=29`.
- **Weakest slices for `paddle-rten` (held-out):**
  - `lt12` px text: `cer=0.1538` (`12-15`: `0.0191`, `16-20`: `0.0264`, `21-28`: `0.0094`).
  - `blur`: `cer=0.1102`; `combined`: `cer=0.1099`.
  - `dark` theme: `cer=0.0677` vs `light`: `0.0137` — worth watching on real OLED/IDE photos.
- **Honest caveat on `flagged_area_pct`:** Synthetic samples are tight
  single-line strips, so `flagged_area_pct` is `98.1–100.0%` for recall-first
  proposals on both backends. That confirms the conservative fallback avoids
  missed secrets on single-line renders, **but it does not measure over-redaction
  precision on full multi-line screens**. A multi-line synthetic suite and the
  real-photo capture set (`docs/capture-protocol.md`) are required before
  claiming good region precision.

## Gate G1 pass/fail checklist

| Criterion | Status | Evidence |
|---|---|---|
| Held-out `mono ≥ 12 px` CER ≤ 5% (synthetic) | **PASS** (`paddle-rten`: 1.13% baseline / 0.53% tiled) | This doc |
| Synthetic secret-region recall ≥ 95% | **PASS** (`paddle-rten`: 52/52 = 100%, *tight single-line caveat*) | This doc |
| Real-photo secret-region recall ≥ 85% | **NOT MEASURED** | Pending user captures (`docs/capture-protocol.md`) |
| No network capability (crates/build) | **PASS** (`cargo deny` + `cargo audit` green; downloader excluded) | `xtask verify` |
| Preview ≥ 24 fps p50 / ≥ 20 fps p95 (real device) | **NOT MEASURED** | No device attached (`docs/manual-device-test.md`) |
| Animation frames ≤ 20 ms in ≥ 98% (real device) | **NOT MEASURED** | No device attached |
| OCR ≥ 2 Hz, p95 ≤ 700 ms (mid-range device) | **NOT MEASURED** (host-only: 119.7 / 245.1 ms) | No device attached |
| 5-min thermal/battery stability (real device) | **NOT MEASURED** | No device attached |

## Critique of proposed acceptance criteria

1. **Add a max-area / precision bound** alongside `region_recall ≥ 95%` (for
   example, multi-line screen `flagged_area_pct ≤ 35%` on clean screenshots),
   because whole-frame redaction trivially hits 100% recall.
2. **Track `dark` theme separately** — `paddle-rten` had 5× higher held-out CER
   on `dark` (`0.0677`) than `light` (`0.0137`).
3. **Require `detector_kind` recall** (or OCR-confusable-tolerant matching in
   `leaklens-core`) alongside raw CER, because a single substituted character in
   a prefix (e.g. `ghp_` or `AKIA`) breaks regex detectors even at 2% CER.

## Recommendation

- **OCR stack:** Promote **`paddle-rten`** (`PP-OCRv6 Tiny`, Apache-2.0,
  embedded, SHA-pinned) as the primary pure-Rust OCR candidate and drop
  `rust-ocrs` (and its duplicate `rten 0.28` + CC BY-SA 4.0 models) once
  real-photo validation confirms it.
- **Platform fallback:** Keep `leaklens_ocr::platform::PlatformNativeOcr` as a
  documented contract only; do **not** add proprietary Google ML Kit or Apple
  Vision dependencies unless real-photo/device benchmarks show `paddle-rten`
  fails the 85% real-photo recall or 700 ms mobile latency bar.
- **Gate G1:** Keep **CLOSED** until real-device measurements (`docs/manual-device-test.md`)
  and real-photo captures (`docs/capture-protocol.md`) are completed.
