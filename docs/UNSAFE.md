# Unsafe Code Register

All five core workspace crates (`leaklens-core`, `leaklens-ocr`, `leaklens-vault`,
`leaklens-platform`, `leaklens-app`) enforce `unsafe_code = "forbid"`.

Only the thin C-ABI boundary crate `crates/leaklens-ffi` (ADR-0014) sets
`unsafe_code = "warn"` locally and confines `#[allow(unsafe_code)]` to two
pointer-boundary functions:

| Crate / Function | Rationale | Exact Invariant | Verification |
|---|---|---|---|
| `leaklens-ffi::from_c_str` | Read optional UTF-8 C string passed from Android JNI / iOS Swift | Caller guarantees non-null `ptr` points to a valid NUL-terminated C string outliving the call. Null returns `None`. | Unit test `c_abi_roundtrip_and_null_free` |
| `leaklens-ffi::slice_from_raw` | Borrow read-only RGB8 pixel buffer passed from Android JNI / iOS Swift | Caller guarantees non-null `ptr` is valid for reads of `len` bytes for the duration of the call. Null/zero returns `None`. | Unit test `scan_rgb_and_seal_rgb_reject_invalid_buffers_safely` |
| `leaklens-ffi::leaklens_free_string` | Reclaim heap buffer allocated by `CString::into_raw` inside `leaklens-ffi` | Caller passes either NULL (no-op) or a pointer returned by `leaklens_*` exactly once. | Unit test `c_abi_roundtrip_and_null_free` |

Every future FFI addition must follow the same rules: narrow scope, exact
`// SAFETY:` comment, ADR reference, and a test covering the invariant.
