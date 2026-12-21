# LeakLens

LeakLens is being rebuilt as a Rust-first, local-only secret exposure instrument.
The legacy Flutter implementation is preserved at tag `flutter-legacy-v1.0` and is
being removed from the active branch; only the product name is carried forward.

The product has three verbs:

- **MEASURE** — find secret-shaped text in pasted input or on-device OCR output.
- **SEAL** — produce irreversible redactions in text and images.
- **PROVE** — re-scan sealed output and show verifiable local evidence.

## Current status

Stage 1 (workspace, verification tooling, policy docs, and Flutter removal) is
complete on branch `rust-rewrite`. This is not a usable mobile app yet. Do not
interpret the current build as a shipped product.

## Development

All project commands run from PowerShell through the Rust `xtask`:

```powershell
cargo xtask verify
cargo xtask verify-history
cargo xtask android-check
cargo xtask ios-check
```

`cargo xtask verify` runs formatting, clippy, tests, dependency-policy checks,
advisory audit, and the Android target check. `cargo xtask verify-history`
repeats the suite for every commit on the branch before a PR. iOS checks are
skipped on Windows and run only on a GitHub Actions macOS runner.

Host evidence is recorded in `docs/toolchain-evidence.txt`.

## Policy

- No runtime network access and no networking crates in the app dependency tree.
- Models and assets are embedded at build time with pinned hashes.
- Raw secrets exist only in memory, behind masked types, and are zeroized.
- Every commit must pass `cargo xtask verify`.

See `docs/VISION.md`, `docs/adr/`, `docs/EXCEPTIONS.md`, and `docs/PROGRESS.md`.
