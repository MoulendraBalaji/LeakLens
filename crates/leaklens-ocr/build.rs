//! Pins embedded OCR models by SHA-256 at build time.
//!
//! The model files are development-time assets committed under `assets/models`.
//! This script fails the build if either file differs from the reviewed hash,
//! then emits the reviewed hashes into the crate for a runtime check against
//! the bytes embedded with `include_bytes!`.

// A build script must fail loudly: these are deliberate build-time failures.
#![allow(clippy::expect_used, clippy::manual_assert, clippy::panic)]

use sha2::{Digest, Sha256};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

const DETECTION_EXPECTED_SHA256: &str =
    "a917b23dbd9524b465df7e922641b3ff2981623df4ded5a0234004ef2fee7cfe";
const RECOGNITION_EXPECTED_SHA256: &str =
    "86c145c2edb96c8caed5b1ebb8f44d706408922211451c309c625157dd6061c5";

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("assets")
        .join("models");

    let detection = read_pinned(&root.join("text-detection.onnx"), DETECTION_EXPECTED_SHA256);
    let recognition = read_pinned(
        &root.join("text-recognition.onnx"),
        RECOGNITION_EXPECTED_SHA256,
    );

    let generated = format!(
        "const DETECTION_MODEL_SHA256: &str = \"{DETECTION_EXPECTED_SHA256}\";\n\
         const RECOGNITION_MODEL_SHA256: &str = \"{RECOGNITION_EXPECTED_SHA256}\";\n\
         #[allow(clippy::unreadable_literal)]\n\
         const DETECTION_MODEL_LEN: usize = {}usize;\n\
         #[allow(clippy::unreadable_literal)]\n\
         const RECOGNITION_MODEL_LEN: usize = {}usize;\n",
        detection.len(),
        recognition.len()
    );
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
