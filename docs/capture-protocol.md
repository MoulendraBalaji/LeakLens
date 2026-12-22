# Real-World Sample Capture Protocol (Stage 3b — Section C)

This protocol defines how to capture real photographs and screenshots for
evaluating LeakLens OCR and recall-first secret-region detection without ever
putting real credentials or raw images in Git.

## Safety rules (non-negotiable)

1. **Fake secrets only.** Generate synthetic values shaped like credentials
   (for example, `AKIA` + 16 uppercase alphanumeric chars, `ghp_` + 36
   lowercase alphanumeric chars, synthetic `Bearer` tokens, or random 32-char
   base64 strings). **Never** photograph or screenshot real production,
   staging, personal, or work credentials.
2. **Git-ignored storage only.** Place captured images in `local-corpus/`
   (listed in `.gitignore`). Never commit images, OCR output, or sidecar text
   containing sample strings.
3. **Counts and hashes only in the repo.** Any committed manifest records only
   sample ID, SHA-256 of the image file, capture condition tags, and ground-truth
   bounding-box coordinates (never the token string itself).

## Directory layout

```text
local-corpus/
  screenshots/          # Direct OS/IDE/terminal screenshots (PNG)
  photos/               # Phone-camera photos of physical monitors (JPEG)
  manifest.json         # Local metadata (stays git-ignored)
```

## Target capture matrix (minimum 30 images)

| Group | Condition | Count | Notes |
|---|---|---:|---|
| Screenshots | Light + dark terminal, 10–16 px mono | 6 | 1× and 2× DPI if available |
| Screenshots | IDE (`.env`, JSON, YAML, diff) | 6 | Syntax highlighting enabled |
| Photos — straight-on | Distance ~25 cm, ~45 cm, ~70 cm | 6 | Bright room and dim room |
| Photos — angled | ~15–25° horizontal/vertical skew | 4 | Natural hand-held framing |
| Photos — glare/moiré | Glossy screen reflections, visible subpixel grid | 4 | No flash and with glare |
| Photos — tough | Slight motion blur, tiny text (<12 px), 4K monitor | 4 | Expect partial failure |

Use at least 2 different display types if available (e.g., matte laptop LCD and
glossy OLED/desktop monitor).

## Ground-truth annotation (local)

For each image, record:
- `id`: opaque identifier (`s01`, `p01`, …)
- `sha256`: lowercase hex SHA-256 of the image file
- `condition`: tags (`screenshot|photo`, `light|dark`, `font_size_est_px`,
  `distance_cm`, `angle_deg`, `glare`, `blur`, `moire`)
- `regions`: pixel rectangles `[x, y, width, height]` covering each fake secret
  (used to measure region recall ≥ 85% on real photos)
- `kind`: detector family label (`aws-access-key`, `github-token`, etc.)

Do **not** include the raw token string in `manifest.json` if the file might be
shared for debugging; keep any generator seed local.

## Reporting back

Commit only a summary table containing:
- total image count by group,
- file SHA-256 hashes (no filenames containing hints),
- region-recall counts (`covered / total`),
- CER bucket counts (never raw tokens or recognized text),
- device/camera model and OS version used to capture the photos.
