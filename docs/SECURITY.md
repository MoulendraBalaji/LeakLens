# Threat Model (STRIDE) — `LeakLens`

Scope: `leaklens-core`, `leaklens-ocr`, `leaklens-vault`, `leaklens-platform`,
and `leaklens-app` (offline Rust rewrite, Gate G1 deferred).

| Threat | Surface | Mitigation | Residual Risk / Status |
|---|---|---|---|
| **Spoofing** | Tampered OCR model weights | Build-time and runtime SHA-256 pins in `crates/leaklens-ocr/build.rs` and `verify_paddle_models()` | Verified by unit tests |
| **Tampering** | Modified Vault blob | ChaCha20-Poly1305 AEAD tag verification (`open_from_bytes`) | Verified by unit test; wrong/tampered blob rejected |
| **Tampering** | Incomplete image redaction | Opaque `#111110` solid bars + secondary pixel-level residual check (`residual_contrast_check`) + `"best-effort"` disclosure | Proven to catch half-redacted box even if OCR reports 0 findings |
| **Repudiation** | Disputed redaction event | Local `RedactionReceipt` with input/output SHA-256, bar count, build hash, timestamp (never content) | Verified by unit test |
| **Information Disclosure** | Raw secret leaking to logs/errors/reports | `SecretInput` + `FindingPreview` size-only + `Zeroizing` + masked `Debug`/`Display` + canary regression test | Verified by `crates/leaklens-core/tests/canary.rs` |
| **Information Disclosure** | Stolen Fingerprint Vault file | Keyed HMAC-SHA-256 digests only + ChaCha20-Poly1305 + min length/entropy checks | Low-entropy user secrets remain brute-forceable if device key is extracted |
| **Information Disclosure** | Remote network exfiltration | Zero networking crates (`deny.toml`), strict CSP `default-src 'none'`, local OFL fonts, downloader excluded | Verified on host/Android check; merged APK manifest check required in device/CI build |
| **Information Disclosure** | Screenshot metadata (EXIF/GPS) | Pixel redaction operates solely on decoded raw RGB8 buffers | Re-encode path verified; real OS share integration pending device build |
| **Denial of Service** | Hostile regex / huge diff / share payload | Linear-time Rust `regex`, `256 KiB` text limit, `20 MiB` image limit, `64 KiB` custom-rule test limit, `limit_type="max"` `960 px` OCR bound | Verified by unit tests and `paddle-rten` benchmark fix |
| **Elevation of Privilege** | Memory safety / FFI bugs | `#![forbid(unsafe_code)]` across all 5 crates (`leaklens-core`, `ocr`, `vault`, `platform`, `app`) | Zero `unsafe` in workspace source (`docs/UNSAFE.md`) |

## Known Limitations

- Real-world photo OCR accuracy and physical-device runtime memory/thermal
  behavior are unverified while Gate G1 is `DEFERRED – unmeasured on device`.
- Android OS-level clipboard history, keyboard telemetry, and iOS screenshot
  blocking cannot be fully prevented by user-space apps.
- Redaction Proof is explicitly **best-effort**: it cannot prove absence of
  text the OCR cannot read.
