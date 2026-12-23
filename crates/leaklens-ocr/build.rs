//! Pins embedded OCR models by SHA-256 at build time.
//!
//! `ppocrv6-tiny` (Apache-2.0) is always pinned and embedded. The legacy
//! `ocrs` models (CC BY-SA 4.0) are pinned only when feature `legacy-ocrs` is
//! enabled, so default and release builds never read or embed them.

// A build script must fail loudly: these are deliberate build-time failures.
#![allow(clippy::expect_used, clippy::manual_assert, clippy::panic)]

use sha2::{Digest, Sha256};
use std::env;
#[cfg(feature = "legacy-ocrs")]
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

#[cfg(feature = "legacy-ocrs")]
const DETECTION_EXPECTED_SHA256: &str =
    "a917b23dbd9524b465df7e922641b3ff2981623df4ded5a0234004ef2fee7cfe";
#[cfg(feature = "legacy-ocrs")]
const RECOGNITION_EXPECTED_SHA256: &str =
    "86c145c2edb96c8caed5b1ebb8f44d706408922211451c309c625157dd6061c5";
const PADDLE_DETECTION_EXPECTED_SHA256: &str =
    "f42c0fbd294d95eac1a550e131b277dac97462c8025fa4b6c3cec1b7894bd3d5";
const PADDLE_RECOGNITION_EXPECTED_SHA256: &str =
    "e16e242de5937ad92609223f19bc2aff3727ee40b095f996907c24749bad251b";
const PADDLE_DICT_EXPECTED_SHA256: &str =
    "c5cbe34ef40c29c4df07ed012bf96569cb69a2d2a01a07027e9f13cb832bd9cd";

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("assets")
        .join("models");

    let paddle_detection = read_pinned(
        &root.join("ppocrv6-tiny").join("det.onnx"),
        PADDLE_DETECTION_EXPECTED_SHA256,
    );
    let paddle_recognition = read_pinned(
        &root.join("ppocrv6-tiny").join("rec.onnx"),
        PADDLE_RECOGNITION_EXPECTED_SHA256,
    );
    let paddle_dict = read_pinned(
        &root.join("ppocrv6-tiny").join("dict.txt"),
        PADDLE_DICT_EXPECTED_SHA256,
    );

    let mut generated = format!(
        "const PADDLE_DETECTION_SHA256: &str = \"{PADDLE_DETECTION_EXPECTED_SHA256}\";\n\
         const PADDLE_RECOGNITION_SHA256: &str = \"{PADDLE_RECOGNITION_EXPECTED_SHA256}\";\n\
         const PADDLE_DICT_SHA256: &str = \"{PADDLE_DICT_EXPECTED_SHA256}\";\n\
         #[allow(clippy::unreadable_literal)]\n\
         const PADDLE_DETECTION_LEN: usize = {}usize;\n\
         #[allow(clippy::unreadable_literal)]\n\
         const PADDLE_RECOGNITION_LEN: usize = {}usize;\n\
         #[allow(clippy::unreadable_literal)]\n\
         const PADDLE_DICT_LEN: usize = {}usize;\n",
        paddle_detection.len(),
        paddle_recognition.len(),
        paddle_dict.len()
    );

    #[cfg(feature = "legacy-ocrs")]
    {
        let detection = read_pinned(&root.join("text-detection.onnx"), DETECTION_EXPECTED_SHA256);
        let recognition = read_pinned(
            &root.join("text-recognition.onnx"),
            RECOGNITION_EXPECTED_SHA256,
        );
        writeln!(
            generated,
            "const DETECTION_MODEL_SHA256: &str = \"{DETECTION_EXPECTED_SHA256}\";\n\
             const RECOGNITION_MODEL_SHA256: &str = \"{RECOGNITION_EXPECTED_SHA256}\";\n\
             #[allow(clippy::unreadable_literal)]\n\
             const DETECTION_MODEL_LEN: usize = {}usize;\n\
             #[allow(clippy::unreadable_literal)]\n\
             const RECOGNITION_MODEL_LEN: usize = {}usize;",
            detection.len(),
            recognition.len()
        )
        .expect("writing to String cannot fail");
    }

    let _ = &mut generated;
    let out = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR must be set by Cargo"));
    fs::write(out.join("model_hashes.rs"), generated).expect("cannot write generated model pins");
}

fn read_pinned(path: &Path, expected: &str) -> Vec<u8> {
    println!("cargo:rerun-if-changed={}", path.display());
    let bytes =
        fs::read(path).unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()));
    let digest = format!("{:x}", Sha256::digest(&bytes));
    if digest != expected {
        panic!(
            "model hash mismatch for {}: expected {expected}, found {digest}",
            path.display()
        );
    }
    bytes
}
