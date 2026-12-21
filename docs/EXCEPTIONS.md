# Non-Rust Exceptions Register

All application logic and UI in the Rust rewrite is Rust. The files below are
allowed exceptions: generated/templated platform or build files, documentation,
styles/assets, and tool configuration. They contain no Kotlin/Swift/Dart app
logic and no runtime network behavior.

Line counts are recorded for the Stage 1 foundation state. They must be
refreshed in the same commit that changes a listed file.

## Current exceptions

| File | Lines | Justification |
|---|---:|---|
| `.cargo\config.toml` | 8 | Cargo alias/config; build tooling only. |
| `.github\workflows\rust.yml` | 72 | GitHub Actions workflow; generated/templated CI config, `pwsh` only. |
| `.gitignore` | 10 | VCS config; no app logic. |
| `Cargo.toml` | 42 | Workspace manifest; build metadata only. |
| `Cargo.lock` | 213 | Pinned dependency graph for reproducible verification. |
| `LICENSE` | 21 | Legal text. |
| `README.md` | 44 | Project documentation. |
| `deny.toml` | 46 | Dependency-policy config; enforces the air gap. |
| `rust-toolchain.toml` | 5 | Toolchain pin; build config only. |
| `DESIGN.md` | 35 | Design decisions; YAML frontmatter validated by `@google/design.md`. |
| `features.toml` | 133 | Feature ledger and acceptance criteria. |
| `docs\VISION.md` | 41 | Product documentation. |
| `docs\PROGRESS.md` | 53 | Progress ledger. |
| `docs\RESEARCH.md` | 51 | Stage 0 research record. |
| `docs\NOVELTY.md` | 26 | Novelty survey; prevents unsupported marketing claims. |
| `docs\EXCEPTIONS.md` | 72 | This register; self count filled after write. |
| `docs\UNSAFE.md` | 14 | Unsafe-code register; currently empty. |
| `docs\UI_SKILLS_COMPLIANCE.md` | 189 | Required UI-skill mapping. |
| `docs\toolchain-evidence.txt` | 50 | Toolchain and hello-world evidence. |
| `docs\adr\ADR-0001-stage0-foundation.md` | 49 | ADR record. |
| `docs\adr\README.md` | 9 | ADR index. |
| `docs\adr\ADR-0009-core-detection-model.md` | 38 | Stage 2 architecture decision record. |
| `docs\ui-skills\start.txt` | 65 | Saved required command output. |
| `docs\ui-skills\categories.txt` | 27 | Saved required command output. |
| `docs\ui-skills\list.txt` | 120 | Saved required command output. |
| `docs\ui-skills\list-motion.txt` | 222 | Saved required command output. |
| `docs\ui-skills\baseline-ui.txt` | 85 | Saved UI skill. |
| `docs\ui-skills\fixing-motion-performance.txt` | 151 | Saved UI skill. |
| `docs\ui-skills\fixing-accessibility.txt` | 136 | Saved UI skill. |
| `docs\ui-skills\create-design-md.txt` | 254 | Saved UI skill. |
| `docs\ui-skills\improve-ui.txt` | 116 | Saved UI skill. |
| `docs\ui-skills\animation-systems.txt` | 187 | Saved UI skill. |
| `docs\ui-skills\animate.txt` | 5 | Saved disambiguation output for `animate`. |
| `docs\ui-skills\animate-emilkowalski.txt` | 213 | Saved UI skill. |
| `docs\ui-skills\animation-performance.txt` | 226 | Saved UI skill. |
| `docs\ui-skills\improve-ui-audit-stage1.txt` | 16 | Saved Stage 1 UI audit. |
| `docs\evidence\p0.1-detectors.md` | 61 | Stage 2 detector evidence. |
| `docs\evidence\p0.2-score.md` | 43 | Stage 2 scoring evidence. |
| `docs\evidence\p0.6-entropy.md` | 24 | Stage 2 entropy evidence. |
| `docs\evidence\p0.9-text-redaction.md` | 39 | Stage 2 text-redaction evidence. |

## Planned exceptions (not present in Stage 1)

These files are permitted when a later stage adds them. Each must be added to
the table above with its actual line count in the introducing commit.

| File pattern | Justification |
|---|---|
| `android/**/AndroidManifest.xml`, `ios/**/Info.plist` | Generated/templated platform project files; must be asserted network-free. |
| Local Tailwind CSS / compiled CSS | Styling asset; no remote CSS or fonts. |
| Local SVG, font, and embedded model assets | Static assets; models hashed at build time. |
| Tiny audited JS shim | Only if a webview requirement cannot be met from Rust/CSS; must be listed with line count and audit note. |

## Non-exceptions

Legacy Flutter/Dart/Kotlin/Swift files are not exceptions. They are removed from
the active branch in their own commit and remain available only under the
`flutter-legacy-v1.0` tag.
