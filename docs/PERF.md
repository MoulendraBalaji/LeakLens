# Performance & Motion Measurements (`docs/PERF.md`)

**Important:** All metrics below were measured on the **Windows 11 MSVC desktop
build host** or **headless Chromium**. They are **not** physical mobile device
measurements. Gate G1 remains **`DEFERRED – unmeasured on device`**.

## OCR Latency (Release Profile, 104 Synthetic Samples)

| Backend | Variant | Dev p50 / p95 (ms) | Held-out p50 / p95 (ms) | Model Bytes |
|---|---|---:|---:|---:|
| `paddle-rten` (primary) | `baseline` | **59.5 / 160.8** | **119.7 / 245.1** | 6,346,587 B |
| `paddle-rten` (primary) | `tile` | 157.9 / 369.9 | 251.8 / 546.2 | 6,346,587 B |
| `rust-ocrs` (`legacy-ocrs`) | `baseline` | 301.9 / 344.5 | 334.2 / 383.0 | 12,212,656 B |
| `rust-ocrs` (`legacy-ocrs`) | `tile` | 770.3 / 1083.1 | 1054.3 / 1234.8 | 12,212,656 B |

Source: `docs/evidence/stage3b-decision-matrix.md`.

## Motion Filmstrip Verification (Headless Chrome, `cargo xtask motion-film`)

| Transition | Frames (ms) | Pixel Delta | Result |
|---|---|---:|---|
| `iris-wipe` | 0, 60, 120, 240, 420, 700 | > 0 | PASS |
| `scene-entry` | 0, 60, 120, 240, 420, 700 | > 0 | PASS |
| `seal-slam` | 0, 60, 120, 240, 420, 700 | 21,092 | PASS |
| `receipt-print` | 0, 60, 120, 240, 420, 700 | 18,094 | PASS |

## Physical-Device Budgets (NOT YET MEASURED — Gate G1 Deferred)

| Metric | Target | Status |
|---|---|---|
| Live Lens preview fps | ≥ 24 fps p50 / ≥ 20 fps p95 | Not measured |
| Animation frames > 20 ms | ≤ 2% | Not measured |
| Mobile OCR latency (mid-range) | ≥ 2 Hz, p95 ≤ 700 ms | Not measured |
| 5-minute thermal/battery run | No collapse below 20 fps p95 | Not measured |
