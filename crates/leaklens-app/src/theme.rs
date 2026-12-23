//! SQUINT color system, themes, pillars, and programmatic WCAG AA checks.

/// Active theme polarity. Both themes are authored directly, never inverted.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Theme {
    /// Pillar color as the full-bleed field.
    #[default]
    Daylight,
    /// Warm-black `#0E0E0D` field with pillar accent on type, Eye, and hero panel.
    Night,
}

impl Theme {
    /// HTML `data-theme` value.
    pub const fn as_attr(self) -> &'static str {
        match self {
            Self::Daylight => "daylight",
            Self::Night => "night",
        }
    }

    /// Human-readable label.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Daylight => "Daylight",
            Self::Night => "Night",
        }
    }
}

/// Top-level product pillar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Pillar {
    /// Exposure measurement (Flare orange).
    #[default]
    Measure,
    /// Irreversible redaction (Klein blue).
    Seal,
    /// Offline verification and receipts (Lab mint).
    Prove,
}

impl Pillar {
    /// All pillars in Lens Ring order.
    pub const ALL: [Self; 3] = [Self::Measure, Self::Seal, Self::Prove];

    /// HTML `data-pillar` value.
    pub const fn as_attr(self) -> &'static str {
        match self {
            Self::Measure => "measure",
            Self::Seal => "seal",
            Self::Prove => "prove",
        }
    }

    /// Engraved uppercase label on the Lens Ring.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Measure => "MEASURE",
            Self::Seal => "SEAL",
            Self::Prove => "PROVE",
        }
    }

    /// Primary center-button action label for this pillar.
    pub const fn primary_action(self) -> &'static str {
        match self {
            Self::Measure => "LOOK",
            Self::Seal => "SEAL IT",
            Self::Prove => "CHECK",
        }
    }
}

/// Flare orange (`MEASURE`).
pub const FLARE: &str = "#FF4B1F";
/// Klein blue (`SEAL` field and hero panels).
pub const KLEIN: &str = "#1F3BFF";
/// Lightened Klein blue for text/glyphs on the `#0E0E0D` Night field (4.92:1 AA).
pub const KLEIN_NIGHT_INK: &str = "#5C73FF";
/// Lab mint (`PROVE`).
pub const MINT: &str = "#BFF3D2";
/// Bone neutral.
pub const BONE: &str = "#F2EEE6";
/// Bone-200 neutral.
pub const BONE_200: &str = "#E4DFD3";
/// Ink neutral.
pub const INK: &str = "#111110";
/// Ink-700 neutral.
pub const INK_700: &str = "#2A2927";
/// Night background neutral.
pub const NIGHT: &str = "#0E0E0D";

/// Resolved foreground/background color pair for a pillar + theme.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PalettePair {
    /// Field background hex color.
    pub background: &'static str,
    /// Primary text/glyph hex color on `background`.
    pub foreground: &'static str,
    /// Accent hex color (for type/Eye on Night).
    pub accent: &'static str,
}

/// Returns the authored palette pair for `theme` and `pillar`.
pub const fn palette_for(theme: Theme, pillar: Pillar) -> PalettePair {
    match (theme, pillar) {
        (Theme::Daylight, Pillar::Measure) => PalettePair {
            background: FLARE,
            foreground: INK,
            accent: FLARE,
        },
        (Theme::Daylight, Pillar::Seal) => PalettePair {
            background: KLEIN,
            foreground: BONE,
            accent: KLEIN,
        },
        (Theme::Daylight, Pillar::Prove) => PalettePair {
            background: MINT,
            foreground: INK,
            accent: MINT,
        },
        (Theme::Night, Pillar::Measure) => PalettePair {
            background: NIGHT,
            foreground: BONE,
            accent: FLARE,
        },
        (Theme::Night, Pillar::Seal) => PalettePair {
            background: NIGHT,
            foreground: BONE,
            accent: KLEIN_NIGHT_INK,
        },
        (Theme::Night, Pillar::Prove) => PalettePair {
            background: NIGHT,
            foreground: BONE,
            accent: MINT,
        },
    }
}

fn hex_channel(hex: &str, offset: usize) -> Option<u8> {
    let clean = hex.strip_prefix('#').unwrap_or(hex);
    let slice = clean.get(offset..offset + 2)?;
    u8::from_str_radix(slice, 16).ok()
}

fn srgb_to_linear(value: u8) -> f64 {
    let c = f64::from(value) / 255.0;
    if c <= 0.03928 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

/// Relative WCAG 2.1 luminance for a `#RRGGBB` hex string.
pub fn relative_luminance(hex: &str) -> Option<f64> {
    let r = srgb_to_linear(hex_channel(hex, 0)?);
    let g = srgb_to_linear(hex_channel(hex, 2)?);
    let b = srgb_to_linear(hex_channel(hex, 4)?);
    Some(0.0722_f64.mul_add(b, 0.2126_f64.mul_add(r, 0.7152 * g)))
}

/// WCAG 2.1 contrast ratio between two `#RRGGBB` hex strings.
pub fn contrast_ratio(a: &str, b: &str) -> Option<f64> {
    let la = relative_luminance(a)?;
    let lb = relative_luminance(b)?;
    let (hi, lo) = if la >= lb { (la, lb) } else { (lb, la) };
    Some((hi + 0.05) / (lo + 0.05))
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod tests {
    use super::{BONE, INK, KLEIN, NIGHT, Pillar, Theme, contrast_ratio, palette_for};

    #[test]
    fn every_pillar_and_theme_meets_wcag_aa() {
        for theme in [Theme::Daylight, Theme::Night] {
            for pillar in Pillar::ALL {
                let pair = palette_for(theme, pillar);
                let fg_ratio =
                    contrast_ratio(pair.background, pair.foreground).expect("valid hex colors");
                assert!(
                    fg_ratio >= 4.5,
                    "{theme:?}/{pillar:?} fg contrast {fg_ratio:.2} < 4.5"
                );
                if theme == Theme::Night {
                    let accent_ratio =
                        contrast_ratio(pair.background, pair.accent).expect("valid hex colors");
                    assert!(
                        accent_ratio >= 4.5,
                        "Night/{pillar:?} accent contrast {accent_ratio:.2} < 4.5"
                    );
                }
            }
        }
    }

    #[test]
    fn hero_blue_panel_and_raw_night_klein_documented() {
        assert!(contrast_ratio(KLEIN, BONE).expect("valid") >= 5.5);
        assert!(contrast_ratio(NIGHT, KLEIN).expect("valid") < 3.0);
        assert!(contrast_ratio(BONE, INK).expect("valid") >= 16.0);
    }
}
