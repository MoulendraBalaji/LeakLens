# Benchmark font attribution

`DejaVuSans.ttf` and `DejaVuSansMono.ttf` are used only by
`cargo xtask ocr-bench` to render synthetic text images in memory. They are not
packaged into the app, not used for UI, and never fetched at runtime.

| File | Source | SHA-256 | Bytes | License |
|---|---|---|---:|---|
| `DejaVuSans.ttf` | `https://raw.githubusercontent.com/CompVis/latent-diffusion/main/data/DejaVuSans.ttf` | `7da195a74c55bef988d0d48f9508bd5d849425c1770dba5d7bfc6ce9ed848954` | 757076 | Bitstream Vera / DejaVu |
| `DejaVuSansMono.ttf` | `https://raw.githubusercontent.com/matplotlib/matplotlib/main/lib/matplotlib/mpl-data/fonts/ttf/DejaVuSansMono.ttf` | `602ec86b8948cfcd956482fe64f94c36c867770149ef2f791d4613f443bcecb3` | 340240 | Bitstream Vera / DejaVu |

The full upstream license text is in `LICENSE-DejaVu.txt`. The font is embedded
in the `xtask` binary with `include_bytes!` so the benchmark is offline.
