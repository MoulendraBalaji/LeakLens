//! Tiny in-memory text rasterizer used only by the synthetic OCR benchmark.
//!
//! It uses a locally embedded font and writes anti-aliased pixels directly into
//! an RGB8 buffer. No image codec, text layout engine, or runtime font lookup is
//! involved. Pixel-coordinate casts are deliberate in this rasterizer.

#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss
)]

use ab_glyph::{Font, FontRef, PxScale, ScaleFont, point};
use anyhow::{Context, Result};

/// RGB8 image generated entirely in memory.
pub struct BenchImage {
    /// Image width in pixels.
    pub width: u32,
    /// Image height in pixels.
    pub height: u32,
    /// Packed RGB8 pixels.
    pub pixels: Vec<u8>,
}

/// Renders one line of text on a white RGB8 background.
///
/// # Errors
///
/// Returns an error if the computed image dimensions overflow `u32`.
pub fn render(text: &str, font: &FontRef<'_>) -> Result<BenchImage> {
    let scale = PxScale::from(36.0);
    let scaled = font.as_scaled(scale);
    let padding = 24.0_f32;

    let text_width: f32 = text
        .chars()
        .map(|ch| scaled.h_advance(font.glyph_id(ch)))
        .sum();
    let line_height = scaled.ascent() - scaled.descent();
    let width = padding.mul_add(2.0, text_width).ceil() as usize;
    let height = padding.mul_add(2.0, line_height).ceil() as usize;
    let mut pixels = vec![255_u8; width * height * 3];

    let baseline = padding + scaled.ascent();
    let mut cursor_x = padding;
    for ch in text.chars() {
        let id = font.glyph_id(ch);
        let mut glyph = scaled.scaled_glyph(ch);
        glyph.position = point(cursor_x, baseline);
        cursor_x += scaled.h_advance(id);

        let Some(outline) = font.outline_glyph(glyph) else {
            continue;
        };
        let bounds = outline.px_bounds();
        outline.draw(|local_x, local_y, coverage| {
            let x = bounds.min.x as usize + local_x as usize;
            let y = bounds.min.y as usize + local_y as usize;
            if x >= width || y >= height {
                return;
            }
            let alpha = coverage.clamp(0.0, 1.0);
            let value = (255.0 * (1.0 - alpha)).round() as u8;
            let offset = (y * width + x) * 3;
            pixels[offset] = value;
            pixels[offset + 1] = value;
            pixels[offset + 2] = value;
        });
    }

    Ok(BenchImage {
        width: u32::try_from(width).context("image width overflow")?,
        height: u32::try_from(height).context("image height overflow")?,
        pixels,
    })
}
