#![forbid(unsafe_code)]
#![deny(missing_docs)]
//! On-device OCR with embedded, build-time hash-pinned models.
//!
//! The only implemented backend is [`OcrBackend::RustOcrs`]. Models are
//! embedded with `include_bytes!`; this crate never downloads, opens, or
//! writes a model file at runtime. OCR output is wrapped in
//! [`SecretInput`] immediately and is masked by construction.

use leaklens_core::secret::SecretInput;
use ocrs::{ImageSource, OcrEngine as OcrsEngine, OcrEngineParams};
use rten::Model;
use sha2::{Digest, Sha256};
use std::fmt;

include!(concat!(env!("OUT_DIR"), "/model_hashes.rs"));

const DETECTION_MODEL: &[u8] = include_bytes!("../../../assets/models/text-detection.onnx");
const RECOGNITION_MODEL: &[u8] = include_bytes!("../../../assets/models/text-recognition.onnx");

/// OCR backend identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OcrBackend {
    /// Pure-Rust `ocrs`/`rten` backend with embedded models (selected backend).
    RustOcrs,
    /// Pure-Rust Paddle/MNN path; benchmark candidate, not implemented.
    RustPaddle,
    /// Platform on-device OCR behind this trait; fallback, not implemented.
    PlatformNative,
}

impl OcrBackend {
    /// Stable short label for evidence and receipts.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::RustOcrs => "rust-ocrs",
            Self::RustPaddle => "rust-paddle",
            Self::PlatformNative => "platform-native",
        }
    }

    /// Returns `true` when this backend has an implementation in this crate.
    #[must_use]
    pub const fn is_implemented(self) -> bool {
        matches!(self, Self::RustOcrs)
    }
}

/// Error categories for on-device OCR.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OcrErrorKind {
    /// Embedded model bytes did not match the build-time hash pins.
    ModelHashMismatch,
    /// A model could not be parsed or initialized.
    ModelLoad,
    /// The requested backend has no implementation.
    UnsupportedBackend,
    /// Image dimensions or pixel buffer are invalid.
    InvalidImage,
    /// Recognition failed.
    Recognition,
}

/// Masked OCR error. It never contains recognized text or model paths.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OcrError {
    /// Error category.
    pub kind: OcrErrorKind,
    /// Backend that produced the error.
    pub backend: OcrBackend,
    detail: &'static str,
}

impl OcrError {
    const fn new(kind: OcrErrorKind, backend: OcrBackend, detail: &'static str) -> Self {
        Self {
            kind,
            backend,
            detail,
        }
    }
}

impl fmt::Display for OcrError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "ocr backend {} failed: {:?}: {}",
            self.backend.label(),
            self.kind,
            self.detail
        )
    }
}

impl std::error::Error for OcrError {}

/// Recognized text, held as a masked, zeroizing secret.
pub struct OcrText {
    text: SecretInput,
    backend: OcrBackend,
    line_count: usize,
}

impl OcrText {
    fn new(text: String, backend: OcrBackend) -> Self {
        let line_count = text.lines().count();
        Self {
            text: SecretInput::new(text),
            backend,
            line_count,
        }
    }

    /// Backend that produced this text.
    #[must_use]
    pub const fn backend(&self) -> OcrBackend {
        self.backend
    }

    /// Number of recognized lines.
    #[must_use]
    pub const fn line_count(&self) -> usize {
        self.line_count
    }

    /// Number of Unicode scalar values recognized.
    #[must_use]
    pub fn len(&self) -> usize {
        self.text.len()
    }

    /// Returns `true` when no text was recognized.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.text.is_empty()
    }

    /// Returns `true` when a masked needle occurs in the recognized text.
    #[must_use]
    pub fn contains_masked(&self, needle: &SecretInput) -> bool {
        self.text.contains_masked(needle)
    }

    /// Transfers recognized text into the core scanning pipeline.
    #[must_use]
    pub fn into_secret_input(self) -> SecretInput {
        self.text
    }
}

impl fmt::Debug for OcrText {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("OcrText")
            .field("backend", &self.backend.label())
            .field("line_count", &self.line_count)
            .field("len", &self.len())
            .field("text", &"[REDACTED]")
            .finish()
    }
}

impl Clone for OcrText {
    fn clone(&self) -> Self {
        Self {
            text: self.text.clone(),
            backend: self.backend,
            line_count: self.line_count,
        }
    }
}

/// On-device OCR engine contract.
///
/// Implementations run off the UI path and accept already-decoded RGB pixels.
pub trait OcrEngine: Send + Sync {
    /// Backend identifier.
    fn backend(&self) -> OcrBackend;

    /// Recognizes text in an RGB8 pixel buffer.
    ///
    /// # Errors
    ///
    /// Returns an error for invalid image dimensions, invalid buffer length,
    /// model failures, or unimplemented backends.
    fn recognize_rgb(&self, width: u32, height: u32, rgb: &[u8]) -> Result<OcrText, OcrError>;
}

/// Pure-Rust `ocrs` backend using only embedded models.
pub struct EmbeddedOcr {
    engine: OcrsEngine,
}

impl EmbeddedOcr {
    /// Builds the engine after verifying embedded model hashes and parsing models.
    ///
    /// # Errors
    ///
    /// Returns [`OcrError`] if a hash pin or model load fails.
    pub fn new() -> Result<Self, OcrError> {
        verify_embedded_models()?;
        let detection = Model::load_static_slice(DETECTION_MODEL).map_err(|error| {
            let _ = error;
            OcrError::new(
                OcrErrorKind::ModelLoad,
                OcrBackend::RustOcrs,
                "detection model",
            )
        })?;
        let recognition = Model::load_static_slice(RECOGNITION_MODEL).map_err(|error| {
            let _ = error;
            OcrError::new(
                OcrErrorKind::ModelLoad,
                OcrBackend::RustOcrs,
                "recognition model",
            )
        })?;
        let engine = OcrsEngine::new(OcrEngineParams {
            detection_model: Some(detection),
            recognition_model: Some(recognition),
            ..OcrEngineParams::default()
        })
        .map_err(|error| {
            let _ = error;
            OcrError::new(
                OcrErrorKind::ModelLoad,
                OcrBackend::RustOcrs,
                "engine initialization",
            )
        })?;
        Ok(Self { engine })
    }

    /// Size in bytes of the embedded detection model.
    #[must_use]
    pub const fn detection_model_len() -> usize {
        DETECTION_MODEL_LEN
    }

    /// Size in bytes of the embedded recognition model.
    #[must_use]
    pub const fn recognition_model_len() -> usize {
        RECOGNITION_MODEL_LEN
    }

    /// Build-time pinned detection model hash, lowercase hex.
    #[must_use]
    pub const fn detection_model_hash() -> &'static str {
        DETECTION_MODEL_SHA256
    }

    /// Build-time pinned recognition model hash, lowercase hex.
    #[must_use]
    pub const fn recognition_model_hash() -> &'static str {
        RECOGNITION_MODEL_SHA256
    }
}

impl OcrEngine for EmbeddedOcr {
    fn backend(&self) -> OcrBackend {
        OcrBackend::RustOcrs
    }

    fn recognize_rgb(&self, width: u32, height: u32, rgb: &[u8]) -> Result<OcrText, OcrError> {
        let expected = usize::try_from(width)
            .and_then(|w| usize::try_from(height).map(|h| w * h * 3))
            .map_err(|_| {
                OcrError::new(
                    OcrErrorKind::InvalidImage,
                    OcrBackend::RustOcrs,
                    "dimensions",
                )
            })?;
        if width == 0 || height == 0 || rgb.len() != expected {
            return Err(OcrError::new(
                OcrErrorKind::InvalidImage,
                OcrBackend::RustOcrs,
                "rgb buffer length",
            ));
        }
        let source = ImageSource::from_bytes(rgb, (width, height)).map_err(|error| {
            let _ = error;
            OcrError::new(
                OcrErrorKind::InvalidImage,
                OcrBackend::RustOcrs,
                "image source",
            )
        })?;
        let input = self.engine.prepare_input(source).map_err(|error| {
            let _ = error;
            OcrError::new(
                OcrErrorKind::Recognition,
                OcrBackend::RustOcrs,
                "preprocess",
            )
        })?;
        let text = self.engine.get_text(&input).map_err(|error| {
            let _ = error;
            OcrError::new(
                OcrErrorKind::Recognition,
                OcrBackend::RustOcrs,
                "recognition",
            )
        })?;
        Ok(OcrText::new(text, OcrBackend::RustOcrs))
    }
}

/// Verifies embedded bytes against the hashes pinned by `build.rs`.
///
/// # Errors
///
/// Returns [`OcrErrorKind::ModelHashMismatch`] when either embedded model is
/// not the reviewed asset.
pub fn verify_embedded_models() -> Result<(), OcrError> {
    let detection = format!("{:x}", Sha256::digest(DETECTION_MODEL));
    let recognition = format!("{:x}", Sha256::digest(RECOGNITION_MODEL));
    if detection != DETECTION_MODEL_SHA256 || recognition != RECOGNITION_MODEL_SHA256 {
        return Err(OcrError::new(
            OcrErrorKind::ModelHashMismatch,
            OcrBackend::RustOcrs,
            "embedded model hash",
        ));
    }
    Ok(())
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod tests {
    use super::{
        DETECTION_MODEL, DETECTION_MODEL_LEN, EmbeddedOcr, OcrBackend, OcrEngine,
        RECOGNITION_MODEL, RECOGNITION_MODEL_LEN, verify_embedded_models,
    };
    use leaklens_core::secret::SecretInput;

    #[test]
    fn embedded_models_match_build_pins() {
        assert_eq!(DETECTION_MODEL.len(), DETECTION_MODEL_LEN);
        assert_eq!(RECOGNITION_MODEL.len(), RECOGNITION_MODEL_LEN);
        assert!(verify_embedded_models().is_ok());
    }

    #[test]
    fn only_rust_ocrs_is_implemented() {
        assert!(OcrBackend::RustOcrs.is_implemented());
        assert!(!OcrBackend::RustPaddle.is_implemented());
        assert!(!OcrBackend::PlatformNative.is_implemented());
    }

    #[test]
    fn invalid_images_are_rejected_without_engine_construction() {
        let engine = EmbeddedOcr::new().expect("embedded models must load");
        assert_eq!(engine.backend(), OcrBackend::RustOcrs);
        assert!(engine.recognize_rgb(0, 10, &[]).is_err());
        assert!(engine.recognize_rgb(2, 2, &[0; 4]).is_err());
    }

    #[test]
    fn ocr_text_is_masked() {
        // Construct through the OCR path with an empty white frame, then check
        // the debug output only. No raw text is logged or asserted.
        let engine = EmbeddedOcr::new().expect("embedded models must load");
        let output = engine
            .recognize_rgb(32, 32, &[255; 32 * 32 * 3])
            .expect("blank frame must OCR");
        let debug = format!("{output:?}");
        assert!(debug.contains("[REDACTED]"));
        let needle = SecretInput::new("AKIAIOSFODNN7EXAMPLE");
        assert!(!output.contains_masked(&needle));
    }
}
