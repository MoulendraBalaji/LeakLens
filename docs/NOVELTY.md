# Novelty Survey (Stage 0, 2026-12-20)

Evidence is based on quick web/store/GitHub survey; this is not exhaustive. Re-validate before marketing claims.

| Feature | Status | Evidence (initial) | Notes / bar to beat |
|---|---|---|---|
| P0.1 Multi-signal secret detection engine (regex+validators+entropy+context) in a mobile app | Common (concept) / Rare (mobile-local) | Secret scanners are common in repos/CI (Gitleaks/TruffleHog class) and mobile security scanners exist (MobSF/static scanners). Mobile on-device text-secret scanners less common. | Make it on-device, explainable, and tuned for OCR/camera text with confidence reasons. |
| P0.2 Exposure Score with transparent formula | Rare | No direct mainstream mobile equivalent found in quick survey; security tools usually use severity counts. | Must show formula/breakdown; avoid "risk score" dark patterns. |
| P0.3 Live Lens real-time camera OCR with stabilized overlays | Rare | OCR camera apps common; secret-detection overlays over live camera not common in surveyed apps. | Needs frame-stable boxes + low false-positive flicker; Gate G1 perf critical. |
| P0.4 Secret Sonar haptic/audio density feedback | Novel (niche) | No direct equivalent found in quick survey. | Must be accessibility-respecting, subtle, optional audio. |
| P0.5 Fingerprint Vault (user-known secrets, keyed hashes only, OCR-confusable tolerant) | Rare/Novel | Password managers store secrets; secret scanners match patterns. Hash-only local fingerprint matching for camera/OCR text appears uncommon. | Strong threat-model docs required; min-entropy warning. |
| P0.6 Entropy Topography heat map | Rare | Entropy visualization exists in security research/tools, uncommon in mobile UX. | Must explain what it means; avoid scary/noisy visuals. |
| P0.7 Irreversible image redaction (solid bars, metadata stripped) | Common | Many redaction apps/tools exist (Redactify, iOS/Android markup, desktop tools). | Beat by being secret-aware, irreversible, metadata-scrubbed, integrated with detection. |
| P0.8 Redaction Proof (re-OCR/re-detect output + receipt) | Rare | Manual review common; automatic post-redaction re-scan proof not commonly marketed. | Strong trust feature; must fail loudly. |
| P0.9 Text redaction with length-aware policy | Common | Common in secret scanners/log redaction. | Must handle overlaps, PEM blocks, Unicode, property-tested invariant. |
| P1.10 Airlock share target (clean before sharing) | Rare | Share sheets common; "scan+redact secrets then forward" flow not common. | Android first; iOS extension stretch with honest status. |
| P1.11 Burn Session (ephemeral, zeroize, residue meter) | Rare | Ephemeral notes exist; secret-scan-specific burn workspace uncommon. | Must be honest about OS limitations (keyboard/backups/thumbnails). |
| P1.12 Import/picker/diff-only scan | Common | File import and scanners common. | Beat with local-only, no broad storage permission, diff-added-lines mode. |
| P1.13 Rotation Runbooks offline | Common | Provider docs common; in-app offline checklist tied to detected types less common. | No links auto-opened; no secrets stored. |
| P1.14 Reports JSON/MD/SARIF | Common | SARIF/JSON common in security tools. | Must validate SARIF 2.1.0; masked by default. |
| P2.15 PROVE screen (runtime attestation/airplane challenge/SBOM/how-to-verify) | Rare | Security/privacy apps make claims; runtime evidence + guided verification is uncommon. | Must be evidence-based, not marketing. |
| P2.16 Custom rules + encrypted opt-in masked-only history | Common/Rare mix | Custom rules common in scanners; encrypted local masked-only history with wipe/expiry is less emphasized. | Default OFF; never store raw secrets. |

## Marketing constraint
- Do not claim "first/only/never before" unless this table is updated with strong evidence.
- Current safe positioning: "local-first secret exposure instrument" with verifiable air-gap and redaction-proof workflow.
