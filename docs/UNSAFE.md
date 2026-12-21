# Unsafe Code Register

Stage 1 policy: `unsafe_code = "forbid"` at workspace level. There is no unsafe
Rust in the Stage 1 workspace.

Any future FFI module must:

1. Be confined to `leaklens-platform` (or another crate with an explicit ADR).
2. Add a crate-level or module-level `#[allow(unsafe_code)]` with a safety
   comment naming the exact invariant.
3. Record the module, rationale, invariant, reviewer, and commit in this file.
4. Add a test or static assertion that covers the invariant where possible.

No exceptions are currently registered.
