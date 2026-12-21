# LeakLens Product Vision (Stage 1)

## Purpose

LeakLens is a pocket instrument for discovering exposed secrets in text and
screens, removing them irreversibly, and proving the result locally. It is not
a password manager, not a cloud scanner, and not a reporting service.

## Product shape

| Verb | User outcome | Honest constraint |
|---|---|---|
| MEASURE | See where secret-shaped text appears and why it was flagged | Confidence is explainable, not absolute; OCR confusions are possible |
| SEAL | Export text or images with secrets replaced by solid bars | Only regions we detect can be sealed; manual review is required |
| PROVE | Re-scan sealed output and present a local receipt | A pass is evidence for the tested input, not a guarantee for all copies |

## Non-goals

- No account, telemetry, update check, analytics, remote font, or remote model.
- No claim of "no vulnerabilities", "first", or "unbreakable" without a test,
  scan, benchmark, or cited evidence attached to the claim.
- No client-side network permission and no networking dependency in the app
  feature graph.
- No raw secret in logs, disk, clipboard (except explicit user action), recent
  thumbnails, notifications, or crash output.

## Stage gates

- **G1 (UI)**: measured webview/native frame pacing and accessible focus path;
  fallback stack decision recorded before Stage 4 UI work expands.
- **G2 (engine)**: detector false-positive/false-negative corpus results and
  redaction invariants committed with the implementation.
- **G3 (air gap)**: merged manifest, dependency graph, CSP, and binary evidence
  all pass automated assertions.
- **G4 (release)**: Android artifact built and permission-asserted; iOS artifact
  built only on GitHub Actions macOS runner with signing limitations recorded.

## Feature ledger

Feature IDs and acceptance criteria live in `features.toml`. A feature may not
be marked `done` until its evidence path is checked in under `docs/evidence/`.
