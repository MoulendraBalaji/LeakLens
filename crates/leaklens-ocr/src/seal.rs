//! Irreversible pixel redaction, secondary pixel-level residual check,
//! best-effort Redaction Proof, and zero-content Redaction Receipts.

use crate::PixelRect;
use sha2::{Digest, Sha256};

/// Solid opaque redaction color (SQUINT Ink `#111110`). Never blur or pixelate.
pub const SEAL_BAR_RGB: [u8; 3] = [0x11, 0x11, 0x10];

/// Result of the secondary pixel-level residual check inside original boxes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResidualCheck {
    /// Boxes that still show high-contrast residual pixels after sealing.
    pub flagged_box_indices: Vec<usize>,
}

impl ResidualCheck {
    /// Returns `true` when zero original boxes retain suspicious high-contrast variation.
    #[must_use]
    pub fn is_clean(&self) -> bool {
        self.flagged_box_indices.is_empty()
    }
}

/// Best-effort Redaction Proof outcome combining OCR re-scan + pixel check
/// plus an optional platform-native second-opinion OCR pass (off by default).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RedactionProof {
    /// True only when primary OCR, optional second-opinion OCR, and pixel residual check pass.
    pub passed: bool,
    /// Surviving detector findings from primary `paddle-rten` OCR re-scan.
    pub surviving_ocr_findings: usize,
    /// Surviving detector findings from optional platform-native second-opinion OCR.
    pub second_opinion_findings: Option<usize>,
    /// Provider label of the optional second-opinion OCR backend (if enabled).
    pub second_opinion_provider: Option<String>,
    /// Boxes flagged by the secondary pixel-level residual check.
    pub residual_pixel_boxes: usize,
    /// Mandatory honesty label (`"best-effort"`).
    pub label: &'static str,
    /// Mandatory limitation disclosure.
    pub disclosure: &'static str,
}

/// Shareable receipt containing hashes and counts only (never content).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RedactionReceipt {
    /// Lowercase hex SHA-256 of input RGB buffer (before metadata-free re-encode).
    pub input_sha256: String,
    /// Lowercase hex SHA-256 of sealed output RGB buffer.
    pub output_sha256: String,
    /// Number of opaque redaction bars burned into pixels.
    pub bar_count: usize,
    /// Total findings sealed (counts only).
    pub findings_sealed: usize,
    /// Application build hash.
    pub build_hash: String,
    /// ISO-8601 UTC timestamp string supplied by caller.
    pub timestamp_utc: String,
    /// Proof result (`"pass"` or `"fail"`).
    pub proof_status: &'static str,
    /// Always `"best-effort"`.
    pub proof_label: &'static str,
}

/// Burns solid opaque ink bars into a copy of `rgb`, discarding metadata by
/// operating purely on raw decoded RGB8 pixels.
#[must_use]
pub fn seal_rgb_with_bars(
    width: u32,
    height: u32,
    rgb: &[u8],
    bars: &[PixelRect],
    padding_px: f32,
) -> Vec<u8> {
    let mut out = rgb.to_vec();
    let expected = (width as usize)
        .saturating_mul(height as usize)
        .saturating_mul(3);
    if width == 0 || height == 0 || out.len() != expected {
        return out;
    }
    let pad = padding_px.max(0.0);
    for bar in bars {
        let expanded = bar.expanded(pad);
        let x0 = clamp_coord(expanded.x, width);
        let y0 = clamp_coord(expanded.y, height);
        let x1 = clamp_coord(expanded.x + expanded.width, width);
        let y1 = clamp_coord(expanded.y + expanded.height, height);
        for y in y0..y1 {
            for x in x0..x1 {
                let idx = (y * width as usize + x) * 3;
                if let Some(pixel) = out.get_mut(idx..idx + 3) {
                    pixel.copy_from_slice(&SEAL_BAR_RGB);
                }
            }
        }
    }
    out
}

/// Secondary pixel-level check: detects surviving high-contrast variation
/// inside each original finding box even if OCR cannot read it.
#[must_use]
pub fn residual_contrast_check(
    width: u32,
    height: u32,
    sealed_rgb: &[u8],
    original_boxes: &[PixelRect],
) -> ResidualCheck {
    let mut flagged = Vec::new();
    let expected = (width as usize)
        .saturating_mul(height as usize)
        .saturating_mul(3);
    if width == 0 || height == 0 || sealed_rgb.len() != expected {
        return ResidualCheck {
            flagged_box_indices: (0..original_boxes.len()).collect(),
        };
    }
    for (idx, rect) in original_boxes.iter().enumerate() {
        let x0 = clamp_coord(rect.x, width);
        let y0 = clamp_coord(rect.y, height);
        let x1 = clamp_coord(rect.x + rect.width, width);
        let y1 = clamp_coord(rect.y + rect.height, height);
        let mut min_lum = u8::MAX;
        let mut max_lum = u8::MIN;
        for y in y0..y1 {
            for x in x0..x1 {
                let p = (y * width as usize + x) * 3;
                if let Some(px) = sealed_rgb.get(p..p + 3) {
                    let lum =
                        u8::try_from((u32::from(px[0]) + u32::from(px[1]) + u32::from(px[2])) / 3)
                            .unwrap_or(0);
                    min_lum = min_lum.min(lum);
                    max_lum = max_lum.max(lum);
                }
            }
        }
        // Any contrast spread > 12 inside a sealed box suggests incomplete coverage.
        if max_lum.saturating_sub(min_lum) > 12 {
            flagged.push(idx);
        }
    }
    ResidualCheck {
        flagged_box_indices: flagged,
    }
}

/// Evaluates best-effort Redaction Proof from OCR re-scan count and pixel check.
#[must_use]
pub fn evaluate_redaction_proof(
    surviving_ocr_findings: usize,
    residual: &ResidualCheck,
) -> RedactionProof {
    evaluate_redaction_proof_with_second_opinion(surviving_ocr_findings, None, None, residual)
}

/// Evaluates best-effort Redaction Proof with an optional platform-native
/// second-opinion OCR finding count (e.g. bundled ML Kit or Apple Vision).
#[must_use]
pub fn evaluate_redaction_proof_with_second_opinion(
    surviving_ocr_findings: usize,
    second_opinion_findings: Option<usize>,
    second_opinion_provider: Option<&str>,
    residual: &ResidualCheck,
) -> RedactionProof {
    let second_ok = second_opinion_findings.is_none_or(|count| count == 0);
    let passed = surviving_ocr_findings == 0 && second_ok && residual.is_clean();
    RedactionProof {
        passed,
        surviving_ocr_findings,
        second_opinion_findings,
        second_opinion_provider: second_opinion_provider.map(str::to_string),
        residual_pixel_boxes: residual.flagged_box_indices.len(),
        label: "best-effort",
        disclosure: "Best-effort check: cannot prove absence of text the OCR cannot read.",
    }
}

/// Re-encodes raw RGB8 pixels as a fresh, metadata-free PNG (ONLY `IHDR`,
/// `IDAT`, and `IEND` chunks — zero EXIF, XMP, ICC, GPS, or text chunks).
#[must_use]
pub fn reencode_metadata_free_png(width: u32, height: u32, rgb: &[u8]) -> Option<Vec<u8>> {
    let w = usize::try_from(width).ok()?;
    let h = usize::try_from(height).ok()?;
    let expected = w.checked_mul(h)?.checked_mul(3)?;
    if width == 0 || height == 0 || rgb.len() != expected {
        return None;
    }

    // Build raw filtered scanlines (filter byte 0 = None per row).
    let row_bytes = w.checked_mul(3)?;
    let raw_len = h.checked_mul(row_bytes.checked_add(1)?)?;
    let mut scanlines = Vec::with_capacity(raw_len);
    for row in rgb.chunks_exact(row_bytes) {
        scanlines.push(0_u8);
        scanlines.extend_from_slice(row);
    }

    // Wrap scanlines in a valid zlib stream using stored (uncompressed) DEFLATE blocks.
    let mut zlib = Vec::with_capacity(scanlines.len() + (scanlines.len() / 65535 + 1) * 5 + 6);
    zlib.push(0x78); // CMF: deflate, 32K window
    zlib.push(0x01); // FLG: no preset dict, fastest
    let chunks: Vec<&[u8]> = if scanlines.is_empty() {
        vec![&[]]
    } else {
        scanlines.chunks(65535).collect()
    };
    for (idx, chunk) in chunks.iter().enumerate() {
        let is_final = u8::from(idx + 1 == chunks.len());
        let len = u16::try_from(chunk.len()).ok()?;
        let nlen = !len;
        zlib.push(is_final);
        zlib.extend_from_slice(&len.to_le_bytes());
        zlib.extend_from_slice(&nlen.to_le_bytes());
        zlib.extend_from_slice(chunk);
    }
    zlib.extend_from_slice(&adler32(&scanlines).to_be_bytes());

    let mut out = Vec::with_capacity(8 + 25 + zlib.len() + 12 + 12);
    out.extend_from_slice(&[137, 80, 78, 71, 13, 10, 26, 10]); // PNG signature

    let mut ihdr = [0_u8; 13];
    ihdr[0..4].copy_from_slice(&width.to_be_bytes());
    ihdr[4..8].copy_from_slice(&height.to_be_bytes());
    ihdr[8] = 8; // bit depth
    ihdr[9] = 2; // color type: RGB
    write_png_chunk(&mut out, *b"IHDR", &ihdr);
    write_png_chunk(&mut out, *b"IDAT", &zlib);
    write_png_chunk(&mut out, *b"IEND", &[]);
    Some(out)
}

fn write_png_chunk(out: &mut Vec<u8>, kind: [u8; 4], data: &[u8]) {
    let len = u32::try_from(data.len()).unwrap_or(0);
    out.extend_from_slice(&len.to_be_bytes());
    out.extend_from_slice(&kind);
    out.extend_from_slice(data);
    let mut crc_input = Vec::with_capacity(4 + data.len());
    crc_input.extend_from_slice(&kind);
    crc_input.extend_from_slice(data);
    out.extend_from_slice(&crc32_ieee(&crc_input).to_be_bytes());
}

fn adler32(bytes: &[u8]) -> u32 {
    let mut s1 = 1_u32;
    let mut s2 = 0_u32;
    for &b in bytes {
        s1 = (s1 + u32::from(b)) % 65_521;
        s2 = (s2 + s1) % 65_521;
    }
    (s2 << 16) | s1
}

fn crc32_ieee(bytes: &[u8]) -> u32 {
    let mut crc = 0xffff_ffff_u32;
    for &b in bytes {
        crc ^= u32::from(b);
        for _ in 0..8 {
            let mask = 0_u32.wrapping_sub(crc & 1);
            crc = (crc >> 1) ^ (0xedb8_8320 & mask);
        }
    }
    !crc
}

/// Builds a content-free Redaction Receipt with SHA-256 hashes and counts.
#[must_use]
pub fn build_receipt(
    input_rgb: &[u8],
    output_rgb: &[u8],
    bar_count: usize,
    findings_sealed: usize,
    proof: &RedactionProof,
    build_hash: &str,
    timestamp_utc: &str,
) -> RedactionReceipt {
    RedactionReceipt {
        input_sha256: format!("{:x}", Sha256::digest(input_rgb)),
        output_sha256: format!("{:x}", Sha256::digest(output_rgb)),
        bar_count,
        findings_sealed,
        build_hash: build_hash.to_string(),
        timestamp_utc: timestamp_utc.to_string(),
        proof_status: if proof.passed { "pass" } else { "fail" },
        proof_label: proof.label,
    }
}

#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss
)]
fn clamp_coord(value: f32, limit: u32) -> usize {
    if !value.is_finite() || value <= 0.0 {
        return 0;
    }
    (value.round().min(limit as f32)) as usize
}

#[cfg(test)]
mod tests {
    use super::{
        SEAL_BAR_RGB, build_receipt, evaluate_redaction_proof, residual_contrast_check,
        seal_rgb_with_bars,
    };
    use crate::PixelRect;

    fn synthetic_secret_frame(w: u32, h: u32) -> Vec<u8> {
        let mut rgb = vec![240_u8; (w * h * 3) as usize];
        // Draw dark synthetic glyph stripes inside (10..50, 10..20).
        for y in 10..20_u32 {
            for x in (10..50_u32).step_by(4) {
                let i = ((y * w + x) * 3) as usize;
                rgb[i..i + 3].copy_from_slice(&[20, 20, 20]);
            }
        }
        rgb
    }

    #[test]
    fn seal_burns_opaque_bars_and_passes_best_effort_proof() {
        let orig = synthetic_secret_frame(64, 32);
        let box_a = PixelRect {
            x: 10.0,
            y: 10.0,
            width: 40.0,
            height: 10.0,
        };
        let sealed = seal_rgb_with_bars(64, 32, &orig, &[box_a], 2.0);
        let residual = residual_contrast_check(64, 32, &sealed, &[box_a]);
        assert!(residual.is_clean());
        let proof = evaluate_redaction_proof(0, &residual);
        assert!(proof.passed);
        assert_eq!(proof.label, "best-effort");
        // Verify bar pixels are exact solid ink.
        let i = ((14 * 64 + 14) * 3) as usize;
        assert_eq!(&sealed[i..i + 3], &SEAL_BAR_RGB);

        let receipt = build_receipt(
            &orig,
            &sealed,
            1,
            1,
            &proof,
            "beta-build",
            "2026-12-23T00:00Z",
        );
        assert_ne!(receipt.input_sha256, receipt.output_sha256);
        assert_eq!(receipt.proof_status, "pass");
        assert_eq!(receipt.proof_label, "best-effort");
    }

    #[test]
    fn redaction_proof_catches_intentionally_broken_redaction() {
        let orig = synthetic_secret_frame(64, 32);
        let box_a = PixelRect {
            x: 10.0,
            y: 10.0,
            width: 40.0,
            height: 10.0,
        };
        // Intentionally cover only the left half!
        let partial = PixelRect {
            x: 10.0,
            y: 10.0,
            width: 20.0,
            height: 10.0,
        };
        let broken = seal_rgb_with_bars(64, 32, &orig, &[partial], 0.0);
        let residual = residual_contrast_check(64, 32, &broken, &[box_a]);
        assert!(!residual.is_clean());
        // Even if OCR returned 0 surviving findings, pixel check MUST fail loudly!
        let proof = evaluate_redaction_proof(0, &residual);
        assert!(!proof.passed);
        assert_eq!(proof.residual_pixel_boxes, 1);
    }

    #[test]
    fn second_opinion_failure_blocks_proof_and_png_has_zero_metadata_chunks() {
        let orig = synthetic_secret_frame(64, 32);
        let box_a = PixelRect {
            x: 0.0,
            y: 0.0,
            width: 64.0,
            height: 32.0,
        };
        let sealed = seal_rgb_with_bars(64, 32, &orig, &[box_a], 0.0);
        let residual = residual_contrast_check(64, 32, &sealed, &[box_a]);
        let proof = super::evaluate_redaction_proof_with_second_opinion(
            0,
            Some(1),
            Some("ios-vision"),
            &residual,
        );
        assert!(!proof.passed);
        assert_eq!(proof.second_opinion_findings, Some(1));
        assert_eq!(proof.label, "best-effort");

        let png = super::reencode_metadata_free_png(64, 32, &sealed).unwrap_or_default();
        assert!(png.len() > 8);
        assert_eq!(&png[0..8], &[137, 80, 78, 71, 13, 10, 26, 10]);
        let mut cursor = 8_usize;
        let mut chunks = Vec::new();
        while cursor + 8 <= png.len() {
            let len = u32::from_be_bytes([
                png[cursor],
                png[cursor + 1],
                png[cursor + 2],
                png[cursor + 3],
            ]) as usize;
            let kind = &png[cursor + 4..cursor + 8];
            chunks.push(String::from_utf8_lossy(kind).into_owned());
            cursor += 12 + len;
        }
        assert_eq!(chunks, vec!["IHDR", "IDAT", "IEND"]);
    }
}
