#![forbid(unsafe_code)]
#![deny(missing_docs)]
//! On-device OCR with embedded, build-time hash-pinned models.
//!
//! Two pure-Rust backends are implemented: [`OcrBackend::RustOcrs`] and
//! [`OcrBackend::RustPaddle`]. Models are embedded with `include_bytes!`; this
//! crate never downloads, opens, or writes a model file at runtime. OCR output
//! is wrapped in [`SecretInput`] immediately and is masked by construction.

pub mod live;
pub mod platform;
pub mod seal;

use leaklens_core::secret::SecretInput;
#[cfg(feature = "legacy-ocrs")]
use ocrs::{ImageSource, OcrEngine as OcrsEngine, OcrEngineParams, OcrInput};
#[cfg(feature = "legacy-ocrs")]
use rten::Model;
#[cfg(feature = "legacy-ocrs")]
use rten_imageproc::RotatedRect;
use rusto_core::config::InitializeConfig;
use rusto_core::ctc::CtcDecoder;
use rusto_core::engine::{EngineSession, RustO};
use rusto_core::pipeline::OcrPipeline;
use rusto_core::types::{DetectTextResult, OcrRunOptions};
use rusto_rten::RtenSession;
use sha2::{Digest, Sha256};
use std::fmt;
use std::sync::Mutex;

include!(concat!(env!("OUT_DIR"), "/model_hashes.rs"));

#[cfg(feature = "legacy-ocrs")]
const DETECTION_MODEL: &[u8] = include_bytes!("../../../assets/models/text-detection.onnx");
#[cfg(feature = "legacy-ocrs")]
const RECOGNITION_MODEL: &[u8] = include_bytes!("../../../assets/models/text-recognition.onnx");
const PADDLE_DETECTION: &[u8] = include_bytes!("../../../assets/models/ppocrv6-tiny/det.onnx");
const PADDLE_RECOGNITION: &[u8] = include_bytes!("../../../assets/models/ppocrv6-tiny/rec.onnx");
const PADDLE_DICT: &[u8] = include_bytes!("../../../assets/models/ppocrv6-tiny/dict.txt");

/// OCR backend identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OcrBackend {
    /// Pure-Rust `ocrs`/`rten` backend with embedded models (selected backend).
    RustOcrs,
    /// Pure-Rust `PaddleOCR` PP-OCRv6 + `rusto-core`/`rusto-rten` backend.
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
            Self::RustPaddle => "paddle-rten",
            Self::PlatformNative => "platform-native",
        }
    }

    /// Returns `true` when this backend has an implementation in this build.
    #[must_use]
    pub const fn is_implemented(self) -> bool {
        match self {
            Self::RustPaddle => true,
            Self::RustOcrs => cfg!(feature = "legacy-ocrs"),
            Self::PlatformNative => false,
        }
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

    /// Combines masked line inputs into one OCR text value.
    #[must_use]
    pub fn from_masked_lines(lines: &[SecretInput], backend: OcrBackend) -> Self {
        let line_count = lines.len();
        Self {
            text: SecretInput::join_masked(lines, "\n"),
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

    /// Levenshtein distance to a masked expected string, in Unicode scalars.
    #[must_use]
    pub fn edit_distance_masked(&self, expected: &SecretInput) -> usize {
        self.text.edit_distance_masked(expected)
    }

    /// Smallest edit distance to a masked expected token inside context.
    #[must_use]
    pub fn best_substring_edit_distance_masked(&self, expected: &SecretInput) -> usize {
        self.text.best_substring_edit_distance_masked(expected)
    }

    /// Borrows the masked recognized text for scanning.
    #[must_use]
    pub const fn as_secret_input(&self) -> &SecretInput {
        &self.text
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

/// Axis-aligned bounding rectangle in pixel coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PixelRect {
    /// Left coordinate.
    pub x: f32,
    /// Top coordinate.
    pub y: f32,
    /// Width in pixels.
    pub width: f32,
    /// Height in pixels.
    pub height: f32,
}

impl PixelRect {
    /// Fraction of `other` covered by this rectangle (0.0..=1.0).
    #[must_use]
    pub fn coverage_of(&self, other: Self) -> f32 {
        let overlap_x = (self.x + self.width).min(other.x + other.width) - self.x.max(other.x);
        let overlap_y = (self.y + self.height).min(other.y + other.height) - self.y.max(other.y);
        if overlap_x <= 0.0 || overlap_y <= 0.0 || other.width <= 0.0 || other.height <= 0.0 {
            return 0.0;
        }
        (overlap_x * overlap_y) / (other.width * other.height)
    }

    /// Returns a copy expanded by `padding` pixels on all sides.
    #[must_use]
    pub const fn expanded(self, padding: f32) -> Self {
        Self {
            x: self.x - padding,
            y: self.y - padding,
            width: self.width + 2.0 * padding,
            height: self.height + 2.0 * padding,
        }
    }
}

/// One recognized text line with its pixel region and masked text.
#[derive(Clone)]
pub struct OcrLineRegion {
    /// Axis-aligned line box.
    pub rect: PixelRect,
    /// Word boxes inside the line.
    pub words: Vec<PixelRect>,
    /// Recognized text, masked by construction.
    pub text: SecretInput,
}

impl fmt::Debug for OcrLineRegion {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("OcrLineRegion")
            .field("rect", &self.rect)
            .field("word_count", &self.words.len())
            .field("text", &"[REDACTED]")
            .finish()
    }
}

/// OCR output with masked text and pixel regions for redaction diagnostics.
#[derive(Clone)]
pub struct OcrOutput {
    /// Whole-image recognized text.
    pub text: OcrText,
    /// Word boxes produced by detection, before line grouping.
    pub word_rects: Vec<PixelRect>,
    /// Recognized lines with their boxes.
    pub lines: Vec<OcrLineRegion>,
}

impl fmt::Debug for OcrOutput {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("OcrOutput")
            .field("text", &self.text)
            .field("word_rect_count", &self.word_rects.len())
            .field("line_count", &self.lines.len())
            .finish()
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

    /// Recognizes text and pixel regions in an RGB8 pixel buffer.
    ///
    /// Backends without region support fall back to [`Self::recognize_rgb`]
    /// with empty regions.
    ///
    /// # Errors
    ///
    /// Returns the same errors as [`Self::recognize_rgb`].
    fn recognize_regions(
        &self,
        width: u32,
        height: u32,
        rgb: &[u8],
    ) -> Result<OcrOutput, OcrError> {
        Ok(OcrOutput {
            text: self.recognize_rgb(width, height, rgb)?,
            word_rects: Vec::new(),
            lines: Vec::new(),
        })
    }
}

/// Pure-Rust `ocrs` backend using only embedded models (non-default feature `legacy-ocrs`).
#[cfg(feature = "legacy-ocrs")]
pub struct EmbeddedOcr {
    engine: OcrsEngine,
}

#[cfg(feature = "legacy-ocrs")]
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

#[cfg(feature = "legacy-ocrs")]
fn axis_aligned(rect: &RotatedRect) -> PixelRect {
    let corners = rect.corners();
    let min_x = corners
        .iter()
        .map(|point| point.x)
        .fold(f32::INFINITY, f32::min);
    let min_y = corners
        .iter()
        .map(|point| point.y)
        .fold(f32::INFINITY, f32::min);
    let max_x = corners
        .iter()
        .map(|point| point.x)
        .fold(f32::NEG_INFINITY, f32::max);
    let max_y = corners
        .iter()
        .map(|point| point.y)
        .fold(f32::NEG_INFINITY, f32::max);
    PixelRect {
        x: min_x,
        y: min_y,
        width: max_x - min_x,
        height: max_y - min_y,
    }
}

#[cfg(feature = "legacy-ocrs")]
impl EmbeddedOcr {
    fn prepare_rgb(&self, width: u32, height: u32, rgb: &[u8]) -> Result<OcrInput, OcrError> {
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
        self.engine.prepare_input(source).map_err(|error| {
            let _ = error;
            OcrError::new(
                OcrErrorKind::Recognition,
                OcrBackend::RustOcrs,
                "preprocess",
            )
        })
    }
}

#[cfg(feature = "legacy-ocrs")]
impl OcrEngine for EmbeddedOcr {
    fn backend(&self) -> OcrBackend {
        OcrBackend::RustOcrs
    }

    fn recognize_rgb(&self, width: u32, height: u32, rgb: &[u8]) -> Result<OcrText, OcrError> {
        let input = self.prepare_rgb(width, height, rgb)?;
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

    fn recognize_regions(
        &self,
        width: u32,
        height: u32,
        rgb: &[u8],
    ) -> Result<OcrOutput, OcrError> {
        let input = self.prepare_rgb(width, height, rgb)?;
        let word_rects = self.engine.detect_words(&input).map_err(|error| {
            let _ = error;
            OcrError::new(OcrErrorKind::Recognition, OcrBackend::RustOcrs, "detection")
        })?;
        let line_rects = self.engine.find_text_lines(&input, &word_rects);
        let recognized = self
            .engine
            .recognize_text(&input, &line_rects)
            .map_err(|error| {
                let _ = error;
                OcrError::new(
                    OcrErrorKind::Recognition,
                    OcrBackend::RustOcrs,
                    "recognition",
                )
            })?;

        let word_pixels: Vec<PixelRect> = word_rects.iter().map(axis_aligned).collect();
        let mut lines = Vec::with_capacity(line_rects.len());
        let mut text_parts = Vec::with_capacity(line_rects.len());
        for (words, line_text) in line_rects.iter().zip(recognized) {
            let Some(line_text) = line_text else { continue };
            let word_boxes: Vec<PixelRect> = words.iter().map(axis_aligned).collect();
            let rect = union_rects(&word_boxes);
            let line = line_text.to_string();
            text_parts.push(line.clone());
            lines.push(OcrLineRegion {
                rect,
                words: word_boxes,
                text: SecretInput::new(line),
            });
        }
        Ok(OcrOutput {
            text: OcrText::new(text_parts.join("\n"), OcrBackend::RustOcrs),
            word_rects: word_pixels,
            lines,
        })
    }
}

#[cfg(feature = "legacy-ocrs")]
fn union_rects(rects: &[PixelRect]) -> PixelRect {
    let mut min_x = f32::INFINITY;
    let mut min_y = f32::INFINITY;
    let mut max_x = f32::NEG_INFINITY;
    let mut max_y = f32::NEG_INFINITY;
    for rect in rects {
        min_x = min_x.min(rect.x);
        min_y = min_y.min(rect.y);
        max_x = max_x.max(rect.x + rect.width);
        max_y = max_y.max(rect.y + rect.height);
    }
    if rects.is_empty() {
        PixelRect {
            x: 0.0,
            y: 0.0,
            width: 0.0,
            height: 0.0,
        }
    } else {
        PixelRect {
            x: min_x,
            y: min_y,
            width: max_x - min_x,
            height: max_y - min_y,
        }
    }
}

/// Pure-Rust `PaddleOCR` PP-OCRv6 backend using `rusto-core`/`rusto-rten`.
///
/// All three assets (detection, recognition and character dictionary) are
/// embedded with `include_bytes!` and verified against build-time SHA-256
/// pins. No file I/O or downloader is used at runtime.
pub struct PaddleRtenOcr {
    engine: Mutex<RustO>,
}

impl PaddleRtenOcr {
    /// Builds the engine after verifying embedded asset hashes and parsing models.
    ///
    /// # Errors
    ///
    /// Returns [`OcrError`] if a hash pin or model load fails.
    pub fn new() -> Result<Self, OcrError> {
        verify_paddle_models()?;
        let det = RtenSession::from_static_slice(PADDLE_DETECTION, 1).map_err(|error| {
            let _ = error;
            OcrError::new(
                OcrErrorKind::ModelLoad,
                OcrBackend::RustPaddle,
                "detection model",
            )
        })?;
        let rec = RtenSession::from_static_slice(PADDLE_RECOGNITION, 1).map_err(|error| {
            let _ = error;
            OcrError::new(
                OcrErrorKind::ModelLoad,
                OcrBackend::RustPaddle,
                "recognition model",
            )
        })?;
        let dict = std::str::from_utf8(PADDLE_DICT).map_err(|_| {
            OcrError::new(
                OcrErrorKind::ModelLoad,
                OcrBackend::RustPaddle,
                "character dictionary",
            )
        })?;
        let config = InitializeConfig::ppv6(
            "embedded-det.onnx",
            "embedded-rec.onnx",
            "embedded-dict.txt",
        );
        // `InitializeConfig::ppv6` sets a disk path for the dictionary; clear
        // it so the pipeline reads only the embedded decoder below.
        let mut config = config;
        config.rec.rec_keys_path = None;
        // Upstream `PPV6_MODEL_CONFIG` sets `limit_type = "min"` with 960 px,
        // which blows up thin single-line crops (e.g. 600x48 -> 12000x960).
        // Bounding the long side to 960 px prevents runaway DBNet latency and
        // memory on wide/short text strips while keeping full scenes readable.
        config.det.limit_type = "max".to_string();
        config.det.limit_side_len = 960;
        config.global.validate().map_err(|error| {
            let _ = error;
            OcrError::new(
                OcrErrorKind::ModelLoad,
                OcrBackend::RustPaddle,
                "config validation",
            )
        })?;
        let mut pipeline = OcrPipeline::new(
            Box::new(EngineSession::Custom(Box::new(det))),
            Box::new(EngineSession::Custom(Box::new(rec))),
            CtcDecoder::from_string(dict),
            config.global,
        )
        .with_det_config(config.det);
        pipeline.rec_batch_num = usize::try_from(config.rec.rec_batch_num.max(1)).unwrap_or(1);
        Ok(Self {
            engine: Mutex::new(RustO { pipeline }),
        })
    }

    /// Size in bytes of the embedded detection model.
    #[must_use]
    pub const fn detection_model_len() -> usize {
        PADDLE_DETECTION_LEN
    }

    /// Size in bytes of the embedded recognition model.
    #[must_use]
    pub const fn recognition_model_len() -> usize {
        PADDLE_RECOGNITION_LEN
    }

    /// Size in bytes of the embedded character dictionary.
    #[must_use]
    pub const fn dict_len() -> usize {
        PADDLE_DICT_LEN
    }

    /// Build-time pinned detection model hash, lowercase hex.
    #[must_use]
    pub const fn detection_model_hash() -> &'static str {
        PADDLE_DETECTION_SHA256
    }

    /// Build-time pinned recognition model hash, lowercase hex.
    #[must_use]
    pub const fn recognition_model_hash() -> &'static str {
        PADDLE_RECOGNITION_SHA256
    }

    /// Build-time pinned character dictionary hash, lowercase hex.
    #[must_use]
    pub const fn dict_hash() -> &'static str {
        PADDLE_DICT_SHA256
    }
}

impl OcrEngine for PaddleRtenOcr {
    fn backend(&self) -> OcrBackend {
        OcrBackend::RustPaddle
    }

    fn recognize_rgb(&self, width: u32, height: u32, rgb: &[u8]) -> Result<OcrText, OcrError> {
        Ok(self.recognize_regions(width, height, rgb)?.text)
    }

    fn recognize_regions(
        &self,
        width: u32,
        height: u32,
        rgb: &[u8],
    ) -> Result<OcrOutput, OcrError> {
        let expected = usize::try_from(width)
            .and_then(|w| usize::try_from(height).map(|h| w * h * 3))
            .map_err(|_| {
                OcrError::new(
                    OcrErrorKind::InvalidImage,
                    OcrBackend::RustPaddle,
                    "dimensions",
                )
            })?;
        if width == 0 || height == 0 || rgb.len() != expected {
            return Err(OcrError::new(
                OcrErrorKind::InvalidImage,
                OcrBackend::RustPaddle,
                "rgb buffer length",
            ));
        }
        let mut engine = self.engine.lock().map_err(|_| {
            OcrError::new(
                OcrErrorKind::Recognition,
                OcrBackend::RustPaddle,
                "pipeline lock",
            )
        })?;
        let output = engine
            .detect_text_rgb(
                rgb,
                width,
                height,
                width as usize * 3,
                &OcrRunOptions::default(),
            )
            .map_err(|error| {
                let _ = error;
                OcrError::new(
                    OcrErrorKind::Recognition,
                    OcrBackend::RustPaddle,
                    "recognition",
                )
            })?;
        drop(engine);
        let DetectTextResult::Structured(results) = output else {
            return Err(OcrError::new(
                OcrErrorKind::Recognition,
                OcrBackend::RustPaddle,
                "unexpected output granularity",
            ));
        };
        let mut lines = Vec::with_capacity(results.len());
        let mut text_parts = Vec::with_capacity(results.len());
        let mut word_rects = Vec::new();
        for item in &results {
            let rect = PixelRect {
                x: item.frame.left,
                y: item.frame.top,
                width: item.frame.width,
                height: item.frame.height,
            };
            word_rects.push(rect);
            text_parts.push(item.text.clone());
            lines.push(OcrLineRegion {
                rect,
                words: vec![rect],
                text: SecretInput::new(item.text.clone()),
            });
        }
        Ok(OcrOutput {
            text: OcrText::new(text_parts.join("\n"), OcrBackend::RustPaddle),
            word_rects,
            lines,
        })
    }
}

/// Verifies embedded legacy `ocrs` bytes against the hashes pinned by `build.rs`.
///
/// # Errors
///
/// Returns [`OcrErrorKind::ModelHashMismatch`] when either embedded model is
/// not the reviewed asset.
#[cfg(feature = "legacy-ocrs")]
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

/// Verifies embedded `PaddleOCR` assets against the hashes pinned by `build.rs`.
///
/// # Errors
///
/// Returns [`OcrErrorKind::ModelHashMismatch`] when any embedded asset is not
/// the reviewed artifact.
pub fn verify_paddle_models() -> Result<(), OcrError> {
    let checks = [
        (PADDLE_DETECTION, PADDLE_DETECTION_SHA256),
        (PADDLE_RECOGNITION, PADDLE_RECOGNITION_SHA256),
        (PADDLE_DICT, PADDLE_DICT_SHA256),
    ];
    for (bytes, expected) in checks {
        if format!("{:x}", Sha256::digest(bytes)) != expected {
            return Err(OcrError::new(
                OcrErrorKind::ModelHashMismatch,
                OcrBackend::RustPaddle,
                "embedded paddle asset hash",
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod tests {
    #[cfg(feature = "legacy-ocrs")]
    use super::{
        DETECTION_MODEL, DETECTION_MODEL_LEN, EmbeddedOcr, RECOGNITION_MODEL,
        RECOGNITION_MODEL_LEN, verify_embedded_models,
    };
    use super::{
        OcrBackend, OcrEngine, PADDLE_DETECTION, PADDLE_DETECTION_LEN, PADDLE_DICT,
        PADDLE_DICT_LEN, PADDLE_RECOGNITION, PADDLE_RECOGNITION_LEN, PaddleRtenOcr,
        verify_paddle_models,
    };
    #[cfg(feature = "legacy-ocrs")]
    use leaklens_core::secret::SecretInput;

    #[cfg(feature = "legacy-ocrs")]
    #[test]
    fn embedded_models_match_build_pins() {
        assert_eq!(DETECTION_MODEL.len(), DETECTION_MODEL_LEN);
        assert_eq!(RECOGNITION_MODEL.len(), RECOGNITION_MODEL_LEN);
        assert!(verify_embedded_models().is_ok());
    }

    #[test]
    fn paddle_models_match_build_pins() {
        assert_eq!(PADDLE_DETECTION.len(), PADDLE_DETECTION_LEN);
        assert_eq!(PADDLE_RECOGNITION.len(), PADDLE_RECOGNITION_LEN);
        assert_eq!(PADDLE_DICT.len(), PADDLE_DICT_LEN);
        assert!(verify_paddle_models().is_ok());
    }

    #[test]
    fn paddle_engine_loads_and_masks_blank_frame() {
        let engine = PaddleRtenOcr::new().expect("embedded paddle models must load");
        assert_eq!(engine.backend(), OcrBackend::RustPaddle);
        assert!(engine.recognize_rgb(0, 10, &[]).is_err());
        assert!(engine.recognize_rgb(2, 2, &[0; 4]).is_err());
        let output = engine
            .recognize_regions(64, 32, &[255; 64 * 32 * 3])
            .expect("blank frame must OCR with paddle-rten");
        assert!(format!("{output:?}").contains("[REDACTED]"));
        assert!(format!("{:?}", output.text).contains("[REDACTED]"));
        for rect in &output.word_rects {
            assert!(rect.x.is_finite() && rect.y.is_finite());
            assert!(rect.width.is_finite() && rect.width >= 0.0);
            assert!(rect.height.is_finite() && rect.height >= 0.0);
        }
    }

    #[test]
    fn implemented_backends_match_expected() {
        assert_eq!(
            OcrBackend::RustOcrs.is_implemented(),
            cfg!(feature = "legacy-ocrs")
        );
        assert!(OcrBackend::RustPaddle.is_implemented());
        assert!(!OcrBackend::PlatformNative.is_implemented());
    }

    #[cfg(feature = "legacy-ocrs")]
    #[test]
    fn invalid_images_are_rejected_without_engine_construction() {
        let engine = EmbeddedOcr::new().expect("embedded models must load");
        assert_eq!(engine.backend(), OcrBackend::RustOcrs);
        assert!(engine.recognize_rgb(0, 10, &[]).is_err());
        assert!(engine.recognize_rgb(2, 2, &[0; 4]).is_err());
    }

    #[cfg(feature = "legacy-ocrs")]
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

    #[cfg(feature = "legacy-ocrs")]
    #[test]
    fn region_output_is_masked_and_bounded() {
        let engine = EmbeddedOcr::new().expect("embedded models must load");
        let output = engine
            .recognize_regions(32, 32, &[255; 32 * 32 * 3])
            .expect("blank frame must OCR");
        let debug = format!("{output:?}");
        assert!(debug.contains("[REDACTED]"));
        assert!(format!("{:?}", output.text).contains("[REDACTED]"));
        for rect in &output.word_rects {
            assert!(rect.x.is_finite() && rect.y.is_finite());
            assert!(rect.width.is_finite() && rect.width >= 0.0);
            assert!(rect.height.is_finite() && rect.height >= 0.0);
        }
        for line in &output.lines {
            assert!(format!("{:?}", line.text).contains("[REDACTED]"));
        }
    }
}
