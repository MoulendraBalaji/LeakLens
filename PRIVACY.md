# Privacy Policy (`PRIVACY.md`)

`LeakLens` runs **offline** with zero accounts, zero analytics, zero telemetry,
zero ads, and zero network crates.

## What Is Never Stored or Transmitted

- Raw scanned text, screenshots, camera frames, or clipboard contents
- Raw user secrets registered into the Fingerprint Vault
- Recognized OCR text in logs, receipts, reports, or error messages

## What Can Be Stored Locally

- **Fingerprint Vault (opt-in user action):** opaque labels, normalized token
  lengths, and keyed HMAC-SHA-256 digests encrypted with ChaCha20-Poly1305.
- **Masked History (OFF by default):** score, rule IDs, and timestamp only;
  auto-expires and supports one-tap wipe.
- **Redaction Receipts (explicit export):** input/output SHA-256 hashes, bar
  counts, build hash, timestamp, and `best-effort` proof status (no content).
- **Runbook Progress:** rule IDs only.
