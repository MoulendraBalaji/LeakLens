# Features Ledger (Generated from `features.toml`)

**Gate G1 Status:** `DEFERRED – unmeasured on device`

| ID | Pillar | Feature | Status | Acceptance | Evidence |
|---|---|---|---|---|---|
| `P0.1` | `MEASURE` | Multi-signal detection engine (42 rules + validators + optional PII) | `done` | 42-rule catalog, Luhn/Verhoeff/CRC32/JWT validators, placeholder suppression, OCR-confusable normalization, and explainable findings with zero I/O. | docs/evidence/p0.1-detectors.md, DETECTORS.md |
| `P0.2` | `MEASURE` | Exposure Score | `done` | Transparent 0-100 formula with monotonicity test and Doto odometer dial. | docs/evidence/p0.2-score.md |
| `P0.3` | `MEASURE` | Live Lens (adaptive OCR + fusion + stickers) | `beta` | Unverified on device (Gate G1 DEFERRED). FrameTransform, FindingFuser, AdaptiveOcrController, and sticker UI implemented and unit-tested. | docs/manual-device-test.md, docs/emulator-smoke-test.md |
| `P0.3a` | `MEASURE` | Embedded on-device OCR backend (`paddle-rten` primary) | `done` | SHA-pinned `ppocrv6-tiny` (Apache-2.0, 6.35 MB) runs offline with zero runtime I/O; `legacy-ocrs` gated OFF in release builds. | docs/evidence/stage3b-decision-matrix.md, docs/adr/ADR-0012-paddle-primary-deferred-g1.md |
| `P0.3b` | `MEASURE` | OCR accuracy acceptance (synthetic + real photos) | `beta` | Synthetic mono>=12px CER 1.13% passes; real-world photo recall >=85% NOT YET VALIDATED. | docs/evidence/stage3b-decision-matrix.md, docs/capture-protocol.md |
| `P0.4` | `MEASURE` | Secret Sonar | `beta` | Unverified on device (Gate G1 DEFERRED). Cadence mapper honors mute and reduced-sensory settings. | docs/manual-device-test.md |
| `P0.5` | `MEASURE` | Fingerprint Vault | `done` | Keyed OCR-normalized HMAC-SHA-256 digests, min entropy/length gate, ChaCha20-Poly1305 AEAD storage, no-recoverable-secret test. | crates/leaklens-vault/src/lib.rs |
| `P0.6` | `MEASURE` | Entropy Topography | `done` | Sliding-window Shannon entropy bands computed cleanly without retaining raw text. | docs/evidence/p0.6-entropy.md |
| `P0.7` | `SEAL` | Irreversible image redaction (opaque bars + metadata scrub) | `beta` | Unverified on device (Gate G1 DEFERRED). Solid opaque ink bars burned into metadata-free RGB buffers; manual bars always available. | crates/leaklens-ocr/src/seal.rs |
| `P0.8` | `PROVE` | Redaction Proof (best-effort, OCR + pixel residual check) | `beta` | Unverified on device. Secondary pixel-level residual check proven to catch half-redacted box even if OCR returns 0 findings; labelled best-effort. | crates/leaklens-ocr/src/seal.rs |
| `P0.9` | `SEAL` | Length-aware text redaction | `done` | Overlaps, Unicode, PEM blocks, and length preservation verified under property tests and canary regression. | docs/evidence/p0.9-text-redaction.md, crates/leaklens-core/tests/canary.rs |
| `P1.10` | `SEAL` | Airlock share target | `beta` | Unverified on device (Android intent host pending). Strict MIME allowlist and 256 KiB / 20 MiB limits unit-tested. | crates/leaklens-app/src/seal.rs |
| `P1.11` | `PROVE` | Burn Session | `done` | Transient buffers zeroized on burn with residue meter and secure-window flag contract. | crates/leaklens-app/src/seal.rs |
| `P1.12` | `MEASURE` | Picker import and diff-only scan | `done` | Bounded unified git-diff added-lines parser with file/line mapping implemented and tested. | crates/leaklens-core/src/diff.rs |
| `P1.13` | `PROVE` | Offline rotation runbooks | `done` | Embedded per-provider revoke/rotate checklists; never auto-opens links. | crates/leaklens-app/src/prove.rs |
| `P1.14` | `PROVE` | Reports (JSON, Markdown, SARIF 2.1.0) | `done` | Masked by default; unmasked requires explicit confirmation; canary test confirms zero secret leakage. | crates/leaklens-core/src/reports.rs, crates/leaklens-core/tests/canary.rs |
| `P2.15` | `PROVE` | PROVE screen + Device Check | `done` | Discloses deferred Gate G1, build hash, SBOM count, OS permission contract, and 2-min Device Check evaluator. | crates/leaklens-app/src/render.rs, crates/leaklens-app/src/prove.rs |
| `P2.16` | `MEASURE` | Custom rules and opt-in masked history | `done` | Bounded linear-time custom rules and disabled-by-default expiring wipeable masked history store. | crates/leaklens-core/src/custom_rules.rs, crates/leaklens-app/src/prove.rs |
