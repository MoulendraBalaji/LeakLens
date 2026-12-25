# ADR Index

| ADR | Topic | Status |
|---|---|---|
| [0001](ADR-0001-stage0-foundation.md) | Product scope reset, UI stack, camera, OCR, air gap, secrets, automation | Accepted (0002 Gate G1 dependent; 0004 benchmark dependent; 0007 superseded) |
| [0009](ADR-0009-core-detection-model.md) | Core detection, masking, scoring, and redaction model | Accepted |
| [0010](ADR-0010-stage3-ocr.md) | Stage 3 embedded on-device OCR backend | Accepted with measured limitations |
| [0011](ADR-0011-stage3b-ocr-decision.md) | Stage 3b OCR backend comparison (`paddle-rten` vs `rust-ocrs`) and Gate G1 status | Accepted (Gate G1 CLOSED) |
| [0012](ADR-0012-paddle-primary-deferred-g1.md) | Adopt `paddle-rten`, feature-gate `rust-ocrs`, defer Gate G1 with mitigations | Accepted (Gate G1 DEFERRED) |
| [0013](ADR-0013-squint-design-and-ui-stack.md) | SQUINT design system, Night Klein AA fix (UI transport superseded by 0015) | Partially superseded by 0015 |
| [0014](ADR-0014-native-mobile-ffi-shells.md) | Thin native mobile shells + `leaklens-ffi` C-ABI (zero-JS transport superseded by 0015) | Partially superseded by 0015 |
| [0015](ADR-0015-ui-layer-replacement.md) | Stage 13 UI-layer replacement (Path B: audited `<= 400`-line local JS runtime + in-place DOM patching) | Accepted |

Stage 2+ ADRs are added as separate numbered files. A superseded ADR remains in
history with its new status.
