//! Candidate adapter for proprietary platform on-device OCR.
//!
//! This module defines the host-independent [`PlatformOcrBridge`] contract and
//! [`PlatformNativeOcr`] adapter behind [`OcrEngine`]. It does **not** bundle
//! or link Google ML Kit or Apple Vision by itself:
//!
//! - **Android candidate (not yet linked):** `com.google.mlkit:text-recognition`
//!   (bundled Latin model, no Play Services download) called through JNI from
//!   `leaklens-platform`. This is proprietary Google code and requires a Gradle
//!   dependency exception in `docs/EXCEPTIONS.md`.
//! - **iOS candidate (not yet linked):** Apple Vision `VNRecognizeTextRequest`
//!   called through `objc2-vision` from `leaklens-platform` (compilable only on
//!   macOS/iOS runners). This is proprietary Apple OS code.
//!
//! On either platform, adopting `PlatformNativeOcr` changes the product claim
//! from "100% pure-Rust OCR" to "pure-Rust engine and UI with a proprietary
//! on-device platform OCR library behind a masked Rust trait."

use crate::{
    OcrBackend, OcrEngine, OcrError, OcrErrorKind, OcrLineRegion, OcrOutput, OcrText, PixelRect,
};
use leaklens_core::secret::SecretInput;
use std::fmt;

/// Raw line result returned by a platform OCR bridge.
///
/// The text is immediately wrapped in [`SecretInput`] so debug output and error
/// formatting stay masked by construction.
#[derive(Clone)]
pub struct PlatformLine {
    /// Axis-aligned line bounding box in source pixel coordinates.
    pub rect: PixelRect,
    /// Word bounding boxes in source pixel coordinates.
    pub words: Vec<PixelRect>,
    /// Recognized text wrapped as a masked, zeroizing secret.
    pub text: SecretInput,
}

impl fmt::Debug for PlatformLine {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("PlatformLine")
            .field("rect", &self.rect)
            .field("word_count", &self.words.len())
            .field("text", &"[REDACTED]")
            .finish()
    }
}

/// Bridge implemented by a platform crate (Android ML Kit JNI or iOS Vision).
pub trait PlatformOcrBridge: Send + Sync {
    /// Stable identifier for receipts and evidence (e.g., `"android-mlkit-bundled"`).
    fn provider_label(&self) -> &'static str;

    /// Runs on-device platform OCR on an RGB8 pixel buffer.
    ///
    /// # Errors
    ///
    /// Implementations must return a masked [`OcrError`] without recognized text.
    fn recognize_rgb(
        &self,
        width: u32,
        height: u32,
        rgb: &[u8],
    ) -> Result<Vec<PlatformLine>, OcrError>;
}

/// [`OcrEngine`] adapter wrapping a [`PlatformOcrBridge`].
pub struct PlatformNativeOcr<B: PlatformOcrBridge> {
    bridge: B,
}

impl<B: PlatformOcrBridge> PlatformNativeOcr<B> {
    /// Wraps a platform OCR bridge in the shared masked [`OcrEngine`] contract.
    #[must_use]
    pub const fn new(bridge: B) -> Self {
        Self { bridge }
    }

    /// Provider label reported by the underlying platform bridge.
    #[must_use]
    pub fn provider_label(&self) -> &'static str {
        self.bridge.provider_label()
    }
}

impl<B: PlatformOcrBridge> OcrEngine for PlatformNativeOcr<B> {
    fn backend(&self) -> OcrBackend {
        OcrBackend::PlatformNative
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
                    OcrBackend::PlatformNative,
                    "dimensions",
                )
            })?;
        if width == 0 || height == 0 || rgb.len() != expected {
            return Err(OcrError::new(
                OcrErrorKind::InvalidImage,
                OcrBackend::PlatformNative,
                "rgb buffer length",
            ));
        }
        let raw_lines = self.bridge.recognize_rgb(width, height, rgb)?;
        let mut word_rects = Vec::new();
        let mut lines = Vec::with_capacity(raw_lines.len());
        let mut text_lines = Vec::with_capacity(raw_lines.len());
        for line in raw_lines {
            if !rect_is_valid(line.rect) {
                continue;
            }
            let valid_words: Vec<PixelRect> = line
                .words
                .into_iter()
                .filter(|rect| rect_is_valid(*rect))
                .collect();
            word_rects.extend(valid_words.iter().copied());
            text_lines.push(line.text.clone());
            lines.push(OcrLineRegion {
                rect: line.rect,
                words: valid_words,
                text: line.text,
            });
        }
        Ok(OcrOutput {
            text: OcrText::from_masked_lines(&text_lines, OcrBackend::PlatformNative),
            word_rects,
            lines,
        })
    }
}

fn rect_is_valid(rect: PixelRect) -> bool {
    rect.x.is_finite()
        && rect.y.is_finite()
        && rect.width.is_finite()
        && rect.height.is_finite()
        && rect.width >= 0.0
        && rect.height >= 0.0
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod tests {
    use super::{PlatformLine, PlatformNativeOcr, PlatformOcrBridge};
    use crate::{OcrBackend, OcrEngine, OcrError, OcrErrorKind, PixelRect};
    use leaklens_core::secret::SecretInput;

    struct MockBridge {
        fail: bool,
    }

    impl PlatformOcrBridge for MockBridge {
        fn provider_label(&self) -> &'static str {
            "mock-platform-bridge"
        }

        fn recognize_rgb(
            &self,
            _width: u32,
            _height: u32,
            _rgb: &[u8],
        ) -> Result<Vec<PlatformLine>, OcrError> {
            if self.fail {
                return Err(OcrError::new(
                    OcrErrorKind::Recognition,
                    OcrBackend::PlatformNative,
                    "mock failure",
                ));
            }
            let secret = SecretInput::new("CANARY_FAKE_SECRET_123456");
            Ok(vec![
                PlatformLine {
                    rect: PixelRect {
                        x: 4.0,
                        y: 6.0,
                        width: 120.0,
                        height: 18.0,
                    },
                    words: vec![PixelRect {
                        x: 4.0,
                        y: 6.0,
                        width: 120.0,
                        height: 18.0,
                    }],
                    text: secret,
                },
                PlatformLine {
                    rect: PixelRect {
                        x: f32::NAN,
                        y: 0.0,
                        width: 10.0,
                        height: 10.0,
                    },
                    words: Vec::new(),
                    text: SecretInput::new("SHOULD_DROP"),
                },
            ])
        }
    }

    #[test]
    fn platform_adapter_masks_output_and_drops_invalid_boxes() {
        let engine = PlatformNativeOcr::new(MockBridge { fail: false });
        assert_eq!(engine.backend(), OcrBackend::PlatformNative);
        assert_eq!(engine.provider_label(), "mock-platform-bridge");
        assert!(engine.recognize_rgb(0, 4, &[]).is_err());
        assert!(engine.recognize_rgb(2, 2, &[0; 3]).is_err());
        let output = engine
            .recognize_regions(16, 16, &[0; 16 * 16 * 3])
            .expect("mock bridge should succeed");
        assert_eq!(output.lines.len(), 1);
        assert_eq!(output.word_rects.len(), 1);
        let debug = format!("{output:?}");
        assert!(debug.contains("[REDACTED]"));
        assert!(!debug.contains("CANARY_FAKE_SECRET"));
        assert!(!debug.contains("SHOULD_DROP"));
    }

    #[test]
    fn platform_adapter_propagates_masked_error() {
        let engine = PlatformNativeOcr::new(MockBridge { fail: true });
        let err = engine
            .recognize_rgb(4, 4, &[0; 4 * 4 * 3])
            .expect_err("mock failure must propagate");
        assert_eq!(err.kind, OcrErrorKind::Recognition);
        assert_eq!(err.backend, OcrBackend::PlatformNative);
    }
}
