# Contributing

All contributions must keep `cargo xtask verify` green on every commit:

1. Rust-only app logic and UI; zero networking crates.
2. Wrap raw secrets in `SecretInput` / `Zeroizing`; never log or expose raw values.
3. Update `motion.toml` for any route/overlay/component motion change.
4. Keep device-dependent features `beta` in `features.toml` until real-device
   Gate G1 evidence is committed.
5. Use Conventional Commits.
