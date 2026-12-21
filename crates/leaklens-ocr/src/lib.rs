#![forbid(unsafe_code)]
#![deny(missing_docs)]
//! OCR trait and backend stubs.

/// OCR backend identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OcrBackend {
    /// Pure-Rust OCR backend (ocrs/rten family), to be benchmarked.
    RustOcrs,
    /// Pure-Rust Paddle/MNN path, to be benchmarked.
    RustPaddle,
    /// Platform on-device OCR behind trait (Android ML Kit / iOS Vision) if needed.
    PlatformNative,
}

/// Minimal OCR result stub.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OcrText {
    /// Recognized text.
    pub text: String,
}

#[cfg(test)]
mod tests {
    use super::OcrBackend;

    #[test]
    fn backend_enum_exists() {
        assert_ne!(OcrBackend::RustOcrs, OcrBackend::PlatformNative);
    }
}
