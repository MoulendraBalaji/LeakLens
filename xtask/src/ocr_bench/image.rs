//! In-memory RGB8 image generation, degradations, and OCR preprocessing.
//!
//! Pixel-coordinate arithmetic intentionally casts between `usize`, `u32`,
//! and `f32`; the casts are bounded by the generated image dimensions.

#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    clippy::cast_possible_wrap,
    clippy::cast_lossless,
    clippy::suboptimal_flops,
    clippy::match_same_arms,
    clippy::missing_const_for_fn
)]

use ab_glyph::{Font, FontRef, PxScale, ScaleFont, point};
use anyhow::{Context, Result};
use image::codecs::jpeg::JpegEncoder;
use image::{ImageEncoder, RgbImage};
use leaklens_ocr::PixelRect;
use std::io::Cursor;

/// Generated RGB8 image plus the expected region of the embedded token.
pub struct RenderedSample {
    /// Image width.
    pub width: u32,
    /// Image height.
    pub height: u32,
    /// Packed RGB8 bytes.
    pub pixels: Vec<u8>,
    /// Expected pixel box of the embedded token.
    pub token_rect: PixelRect,
    /// Background color used by the theme.
    pub background: [u8; 3],
}

/// Degradation applied to a rendered screen image.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Degradation {
    /// Clean antialiased text.
    None,
    /// Simulated RGB subpixel antialiasing.
    Subpixel,
    /// JPEG compression artifacts at quality 40.
    Jpeg,
    /// Box blur.
    Blur,
    /// Clockwise rotation by +5 degrees.
    RotatePlus5,
    /// Counter-clockwise rotation by -5 degrees.
    RotateMinus5,
    /// Sinusoidal moire-like interference bands.
    Moire,
    /// Reduced foreground/background contrast.
    LowContrast,
    /// Combined JPEG, blur, and low contrast.
    Combined,
}

impl Degradation {
    /// Stable short label for breakdown tables.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::None => "clean",
            Self::Subpixel => "subpixel",
            Self::Jpeg => "jpeg40",
            Self::Blur => "blur",
            Self::RotatePlus5 => "rot+5",
            Self::RotateMinus5 => "rot-5",
            Self::Moire => "moire",
            Self::LowContrast => "low-contrast",
            Self::Combined => "combined",
        }
    }
}

struct Mask {
    width: usize,
    height: usize,
    values: Vec<f32>,
}

impl Mask {
    fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            values: vec![0.0; width * height],
        }
    }

    fn blend(&mut self, x: usize, y: usize, coverage: f32) {
        if x < self.width && y < self.height {
            let index = y * self.width + x;
            self.values[index] = self.values[index].max(coverage);
        }
    }
}

fn glyph_mask(text: &str, font: &FontRef<'_>, scale: PxScale, shift_x: f32) -> (Mask, f32) {
    let scaled = font.as_scaled(scale);
    let padding = 20.0_f32;
    let width = (padding.mul_add(2.0, text_width(text, font, scale))).ceil() as usize;
    let height = (padding.mul_add(2.0, scaled.ascent() - scaled.descent())).ceil() as usize;
    let mut mask = Mask::new(width, height);
    let baseline = padding + scaled.ascent();
    let mut cursor_x = padding + shift_x;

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
            mask.blend(x, y, coverage.clamp(0.0, 1.0));
        });
    }
    (mask, cursor_x - padding - shift_x)
}

fn text_width(text: &str, font: &FontRef<'_>, scale: PxScale) -> f32 {
    let scaled = font.as_scaled(scale);
    text.chars()
        .map(|ch| scaled.h_advance(font.glyph_id(ch)))
        .sum()
}

/// Renders `prefix + token + suffix` at the requested size and theme.
///
/// # Errors
///
/// Returns an error if the resulting image dimensions overflow `u32`.
pub fn render_line(
    prefix: &str,
    token: &str,
    suffix: &str,
    font: &FontRef<'_>,
    size_px: f32,
    dark: bool,
    subpixel: bool,
) -> Result<RenderedSample> {
    let scale = PxScale::from(size_px);
    let scaled = font.as_scaled(scale);
    let padding = 20.0_f32;
    let full_text = format!("{prefix}{token}{suffix}");
    let (mask, _) = glyph_mask(&full_text, font, scale, 0.0);
    let width = mask.width;
    let height = mask.height;
    let background = if dark { [24, 26, 32] } else { [255, 255, 255] };
    let foreground = if dark { [216, 220, 228] } else { [16, 18, 22] };

    let mut pixels = vec![0_u8; width * height * 3];
    if subpixel {
        let (left, _) = glyph_mask(&full_text, font, scale, -0.33);
        let (right, _) = glyph_mask(&full_text, font, scale, 0.33);
        for y in 0..height {
            for x in 0..width {
                let i = y * width + x;
                let offset = i * 3;
                for channel in 0..3 {
                    let alpha = match channel {
                        0 => left.values[i],
                        1 => mask.values[i],
                        _ => right.values[i],
                    };
                    pixels[offset + channel] =
                        blend_channel(background[channel], foreground[channel], alpha);
                }
            }
        }
    } else {
        for (i, &alpha) in mask.values.iter().enumerate() {
            let offset = i * 3;
            for channel in 0..3 {
                pixels[offset + channel] =
                    blend_channel(background[channel], foreground[channel], alpha);
            }
        }
    }

    let prefix_width = text_width(prefix, font, scale);
    let token_width = text_width(token, font, scale);
    let baseline = padding + scaled.ascent();
    let token_rect = PixelRect {
        x: padding + prefix_width,
        y: baseline - scaled.ascent(),
        width: token_width,
        height: scaled.ascent() - scaled.descent(),
    };

    Ok(RenderedSample {
        width: u32::try_from(width).context("render width overflow")?,
        height: u32::try_from(height).context("render height overflow")?,
        pixels,
        token_rect,
        background,
    })
}

fn blend_channel(background: u8, foreground: u8, alpha: f32) -> u8 {
    let back = f32::from(background);
    let front = f32::from(foreground);
    (back + alpha * (front - back)).round() as u8
}

/// Applies a deterministic degradation to an RGB8 buffer.
///
/// # Errors
///
/// Returns an error if JPEG encoding or decoding fails.
pub fn degrade(sample: &mut RenderedSample, kind: Degradation) -> Result<()> {
    let width = sample.width as usize;
    let height = sample.height as usize;
    match kind {
        Degradation::None | Degradation::Subpixel => {}
        Degradation::Jpeg => jpeg_roundtrip(sample, 40)?,
        Degradation::Blur => {
            sample.pixels = box_blur(&sample.pixels, width, height, 2);
        }
        Degradation::RotatePlus5 => rotate(sample, 5.0_f32.to_radians()),
        Degradation::RotateMinus5 => rotate(sample, -5.0_f32.to_radians()),
        Degradation::Moire => moire(sample),
        Degradation::LowContrast => low_contrast(sample, 0.55),
        Degradation::Combined => {
            jpeg_roundtrip(sample, 40)?;
            sample.pixels = box_blur(&sample.pixels, width, height, 1);
            low_contrast(sample, 0.65);
        }
    }
    Ok(())
}

fn jpeg_roundtrip(sample: &mut RenderedSample, quality: u8) -> Result<()> {
    let image = RgbImage::from_raw(sample.width, sample.height, sample.pixels.clone())
        .context("invalid RGB buffer for JPEG encode")?;
    let mut encoded = Cursor::new(Vec::new());
    JpegEncoder::new_with_quality(&mut encoded, quality)
        .write_image(
            image.as_raw(),
            sample.width,
            sample.height,
            image::ExtendedColorType::Rgb8,
        )
        .context("JPEG encode failed")?;
    let decoded = image::load_from_memory_with_format(encoded.get_ref(), image::ImageFormat::Jpeg)
        .context("JPEG decode failed")?
        .to_rgb8();
    sample.pixels = decoded.into_raw();
    Ok(())
}

fn box_blur(pixels: &[u8], width: usize, height: usize, passes: usize) -> Vec<u8> {
    let mut current = pixels.to_vec();
    for _ in 0..passes {
        let mut horizontal = vec![0_u8; current.len()];
        for y in 0..height {
            for x in 0..width {
                let mut sum = [0_u32; 3];
                for dx in -1_i32..=1 {
                    let nx = (x as i32 + dx).clamp(0, width as i32 - 1) as usize;
                    let offset = (y * width + nx) * 3;
                    for channel in 0..3 {
                        sum[channel] += u32::from(current[offset + channel]);
                    }
                }
                let offset = (y * width + x) * 3;
                for channel in 0..3 {
                    horizontal[offset + channel] = (sum[channel] / 3) as u8;
                }
            }
        }
        let mut vertical = vec![0_u8; current.len()];
        for y in 0..height {
            for x in 0..width {
                let mut sum = [0_u32; 3];
                for dy in -1_i32..=1 {
                    let ny = (y as i32 + dy).clamp(0, height as i32 - 1) as usize;
                    let offset = (ny * width + x) * 3;
                    for channel in 0..3 {
                        sum[channel] += u32::from(horizontal[offset + channel]);
                    }
                }
                let offset = (y * width + x) * 3;
                for channel in 0..3 {
                    vertical[offset + channel] = (sum[channel] / 3) as u8;
                }
            }
        }
        current = vertical;
    }
    current
}

fn rotate(sample: &mut RenderedSample, radians: f32) {
    let width = sample.width as usize;
    let height = sample.height as usize;
    let cos = radians.cos();
    let sin = radians.sin();
    let cx = width as f32 / 2.0;
    let cy = height as f32 / 2.0;
    let mut rotated = vec![0_u8; sample.pixels.len()];
    for y in 0..height {
        for x in 0..width {
            let dx = x as f32 - cx;
            let dy = y as f32 - cy;
            let sx = cos * dx + sin * dy + cx;
            let sy = -sin * dx + cos * dy + cy;
            let offset = (y * width + x) * 3;
            if sx < 0.0 || sy < 0.0 || sx >= width as f32 - 1.0 || sy >= height as f32 - 1.0 {
                rotated[offset..offset + 3].copy_from_slice(&sample.background);
                continue;
            }
            let x0 = sx.floor() as usize;
            let y0 = sy.floor() as usize;
            let fx = sx - x0 as f32;
            let fy = sy - y0 as f32;
            for channel in 0..3 {
                let a = sample.pixels[(y0 * width + x0) * 3 + channel] as f32;
                let b = sample.pixels[(y0 * width + x0 + 1) * 3 + channel] as f32;
                let c = sample.pixels[((y0 + 1) * width + x0) * 3 + channel] as f32;
                let d = sample.pixels[((y0 + 1) * width + x0 + 1) * 3 + channel] as f32;
                let top = a + fx * (b - a);
                let bottom = c + fx * (d - c);
                rotated[offset + channel] = (top + fy * (bottom - top)).round() as u8;
            }
        }
    }
    sample.pixels = rotated;

    let rect = sample.token_rect;
    let corners = [
        (rect.x, rect.y),
        (rect.x + rect.width, rect.y),
        (rect.x, rect.y + rect.height),
        (rect.x + rect.width, rect.y + rect.height),
    ];
    let mut min_x = f32::INFINITY;
    let mut min_y = f32::INFINITY;
    let mut max_x = f32::NEG_INFINITY;
    let mut max_y = f32::NEG_INFINITY;
    for (px, py) in corners {
        let dx = px - cx;
        let dy = py - cy;
        let rx = cos * dx - sin * dy + cx;
        let ry = sin * dx + cos * dy + cy;
        min_x = min_x.min(rx);
        min_y = min_y.min(ry);
        max_x = max_x.max(rx);
        max_y = max_y.max(ry);
    }
    sample.token_rect = PixelRect {
        x: min_x,
        y: min_y,
        width: max_x - min_x,
        height: max_y - min_y,
    };
}

fn moire(sample: &mut RenderedSample) {
    let width = sample.width as usize;
    let height = sample.height as usize;
    for y in 0..height {
        let band = (y as f32 * 0.85).sin() * 14.0;
        for x in 0..width {
            let interference = (x as f32 * 0.35).sin() * 8.0 + band;
            let offset = (y * width + x) * 3;
            for channel in 0..3 {
                let value = sample.pixels[offset + channel] as f32 + interference;
                sample.pixels[offset + channel] = value.clamp(0.0, 255.0) as u8;
            }
        }
    }
}

fn low_contrast(sample: &mut RenderedSample, factor: f32) {
    for i in 0..sample.pixels.len() {
        let bg = sample.background[i % 3] as f32;
        let value = bg + factor * (sample.pixels[i] as f32 - bg);
        sample.pixels[i] = value.round() as u8;
    }
}

/// Preprocessing variant applied before OCR.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Preprocess {
    /// Unmodified pixels.
    Baseline,
    /// 2x bilinear upscale.
    Upscale,
    /// Contrast normalization and binarization.
    Contrast,
    /// Per-line crop, upscale, and re-recognition.
    LineCrop,
    /// Overlapping vertical tiles.
    Tile,
    /// Background padding around the image.
    Pad,
    /// 2x bilinear upscale plus 32-pixel background padding.
    UpscalePad,
}

impl Preprocess {
    /// Stable short label for evidence tables.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Baseline => "baseline",
            Self::Upscale => "upscale2x",
            Self::Contrast => "contrast-bin",
            Self::LineCrop => "line-crop",
            Self::Tile => "tile",
            Self::Pad => "pad32",
            Self::UpscalePad => "upscale2x-pad32",
        }
    }

    /// All supported variants.
    #[must_use]
    pub const fn all() -> &'static [Self] {
        &[
            Self::Baseline,
            Self::Upscale,
            Self::Contrast,
            Self::LineCrop,
            Self::Tile,
            Self::Pad,
            Self::UpscalePad,
        ]
    }
}

/// Transformed image and the mapping from output coordinates back to source.
pub struct PreparedImage {
    /// Transformed width.
    pub width: u32,
    /// Transformed height.
    pub height: u32,
    /// Transformed RGB8 pixels.
    pub pixels: Vec<u8>,
    /// Coordinate scale factor to convert output boxes to source pixels.
    pub scale: f32,
    /// X offset in output pixels to convert output boxes to source pixels.
    pub offset_x: f32,
    /// Y offset in output pixels to convert output boxes to source pixels.
    pub offset_y: f32,
}

/// Applies a preprocessing variant to an RGB8 buffer.
#[must_use]
pub fn prepare(sample: &RenderedSample, variant: Preprocess) -> PreparedImage {
    let mut prepared = PreparedImage {
        width: sample.width,
        height: sample.height,
        pixels: sample.pixels.clone(),
        scale: 1.0,
        offset_x: 0.0,
        offset_y: 0.0,
    };
    match variant {
        Preprocess::Baseline => {}
        Preprocess::Upscale => {
            prepared = resize(&prepared, 2.0);
        }
        Preprocess::Contrast => {
            let mut min = 255_u8;
            let mut max = 0_u8;
            for &value in &sample.pixels {
                min = min.min(value);
                max = max.max(value);
            }
            let range = (i32::from(max) - i32::from(min)).max(1);
            for value in &mut prepared.pixels {
                let scaled = (i32::from(*value) - i32::from(min)) * 255 / range;
                *value = if scaled > 160 { 255 } else { 0 } as u8;
            }
        }
        Preprocess::LineCrop | Preprocess::Tile => {}
        Preprocess::Pad => {
            prepared = pad_image(&prepared, 32, sample.background);
        }
        Preprocess::UpscalePad => {
            prepared = resize(&prepared, 2.0);
            prepared = pad_image(&prepared, 64, sample.background);
        }
    }
    prepared
}

fn pad_image(input: &PreparedImage, padding: usize, background: [u8; 3]) -> PreparedImage {
    let width = input.width as usize;
    let height = input.height as usize;
    let new_w = width + padding * 2;
    let new_h = height + padding * 2;
    let mut padded = vec![0_u8; new_w * new_h * 3];
    for y in 0..new_h {
        for x in 0..new_w {
            let offset = (y * new_w + x) * 3;
            padded[offset..offset + 3].copy_from_slice(&background);
        }
    }
    for y in 0..height {
        for x in 0..width {
            let src = (y * width + x) * 3;
            let dst = ((y + padding) * new_w + x + padding) * 3;
            padded[dst..dst + 3].copy_from_slice(&input.pixels[src..src + 3]);
        }
    }
    PreparedImage {
        width: new_w as u32,
        height: new_h as u32,
        pixels: padded,
        scale: input.scale,
        offset_x: input.offset_x + padding as f32,
        offset_y: input.offset_y + padding as f32,
    }
}

/// Bilinear resize by `factor` around a background color.
#[must_use]
pub fn resize(input: &PreparedImage, factor: f32) -> PreparedImage {
    let width = (input.width as f32 * factor).round() as usize;
    let height = (input.height as f32 * factor).round() as usize;
    let src_w = input.width as usize;
    let src_h = input.height as usize;
    let mut pixels = vec![0_u8; width * height * 3];
    for y in 0..height {
        let sy = ((y as f32 + 0.5) / factor - 0.5).clamp(0.0, (src_h - 1) as f32);
        let y0 = sy.floor() as usize;
        let y1 = (y0 + 1).min(src_h - 1);
        let fy = sy - y0 as f32;
        for x in 0..width {
            let sx = ((x as f32 + 0.5) / factor - 0.5).clamp(0.0, (src_w - 1) as f32);
            let x0 = sx.floor() as usize;
            let x1 = (x0 + 1).min(src_w - 1);
            let fx = sx - x0 as f32;
            let offset = (y * width + x) * 3;
            for channel in 0..3 {
                let a = input.pixels[(y0 * src_w + x0) * 3 + channel] as f32;
                let b = input.pixels[(y0 * src_w + x1) * 3 + channel] as f32;
                let c = input.pixels[(y1 * src_w + x0) * 3 + channel] as f32;
                let d = input.pixels[(y1 * src_w + x1) * 3 + channel] as f32;
                let top = a + fx * (b - a);
                let bottom = c + fx * (d - c);
                let value = top + fy * (bottom - top);
                pixels[offset + channel] = value.round() as u8;
            }
        }
    }
    PreparedImage {
        width: width as u32,
        height: height as u32,
        pixels,
        scale: factor,
        offset_x: 0.0,
        offset_y: 0.0,
    }
}

/// Extracts a padded crop from `image` in source pixel coordinates.
#[must_use]
pub fn crop(
    image: &PreparedImage,
    rect: PixelRect,
    padding: f32,
    background: [u8; 3],
) -> PreparedImage {
    let src_w = image.width as usize;
    let src_h = image.height as usize;
    let x0 = (rect.x - padding).max(0.0).floor() as usize;
    let y0 = (rect.y - padding).max(0.0).floor() as usize;
    let x1 = ((rect.x + rect.width + padding).ceil() as usize).min(src_w);
    let y1 = ((rect.y + rect.height + padding).ceil() as usize).min(src_h);
    let width = x1.saturating_sub(x0).max(1);
    let height = y1.saturating_sub(y0).max(1);
    let mut pixels = vec![0_u8; width * height * 3];
    for y in 0..height {
        for x in 0..width {
            let dst = (y * width + x) * 3;
            let sx = x0 + x;
            let sy = y0 + y;
            if sx < src_w && sy < src_h {
                let src = (sy * src_w + sx) * 3;
                pixels[dst..dst + 3].copy_from_slice(&image.pixels[src..src + 3]);
            } else {
                pixels[dst..dst + 3].copy_from_slice(&background);
            }
        }
    }
    PreparedImage {
        width: width as u32,
        height: height as u32,
        pixels,
        scale: 1.0,
        offset_x: x0 as f32,
        offset_y: y0 as f32,
    }
}
