# Security Policy

## Reporting a Vulnerability

Please report security issues privately using GitHub Security Advisories on
`https://github.com/MoulendraBalaji/LeakLens/security/advisories/new`. Do not
open a public issue with exploit details or real credentials.

## Scope & Honest Limitations

- `LeakLens` is designed to operate **offline** with zero networking crates in
  its dependency tree, enforced by `deny.toml` and `cargo xtask verify`.
- No software is free of bugs or vulnerabilities. Please include reproduction
  steps, commit SHA, and host/device details in reports.
- While Gate G1 is `DEFERRED – unmeasured on device`, releases are labelled
  **Beta** pre-releases and OCR accuracy has not been validated on real-world
  photos.
