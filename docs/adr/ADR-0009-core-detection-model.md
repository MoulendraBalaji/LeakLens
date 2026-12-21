# ADR-0009 — Core detection, masking, and redaction model

- Status: Accepted
- Date: 2026-12-21
- Scope: Stage 2 (`leaklens-core`)

## Decision

1. Raw text enters through `SecretInput`, backed by `secrecy::SecretString` and
   explicitly zeroized on drop. `Debug` and `Display` are masked by construction.
2. A `Finding` stores only detector family, severity, byte span, signals, and a
   size-only `FindingPreview`. It never stores raw characters, prefixes, or
   suffixes.
3. Detectors return candidate spans with named signals (`Pattern`, `Validator`,
   `Structure`, `Context`, `Entropy`). `scan` resolves overlaps by severity,
   then signal count, then earlier start, then longer span.
4. Exposure scoring uses a published weight table capped at 100 with a
   per-severity breakdown. There is no hidden scaling.
5. Text redaction merges overlapping/adjacent spans, preserves Unicode scalar
   count, preserves byte length with the default ASCII replacement, and keeps
   line shape by default.
6. Evidence is synthetic corpus tests plus Proptest property tests. No
   real-world accuracy or recall claim is made without a measured corpus.

## Why

The air-gap and secret-handling rules require masking and zeroization to be
structural, not conventional. Deterministic scan/score/redaction makes receipts
and re-scans reproducible without storing secret material.

## Consequences

- Future UI and OCR paths must feed text through `SecretInput` and consume
  findings, never raw strings, to keep the invariant intact.
- Image redaction (P0.7) and proof receipts (P0.8) are separate stages; this ADR
  does not claim them.
- The entropy threshold and vendor patterns are initial heuristics and must be
  recalibrated against a measured corpus before quality claims are made.
