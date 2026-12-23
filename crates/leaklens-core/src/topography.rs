//! Entropy topography heat-map data generator (pure, mask-safe).

use crate::entropy::shannon_entropy;

/// Bucketed randomness level for a single text/region cell.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EntropyBand {
    /// Predictable / structured text (`< 2.8` bits/char).
    Low,
    /// Moderate variety (`2.8..3.5` bits/char).
    Mid,
    /// High randomness (`>= 3.5` bits/char).
    High,
}

impl EntropyBand {
    /// Stable UI/CSS label.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Low => "low",
            Self::Mid => "mid",
            Self::High => "high",
        }
    }
}

/// Computes a bounded list of entropy cells without storing raw input text.
pub fn compute_topography(input: &str, window_chars: usize, max_cells: usize) -> Vec<EntropyBand> {
    if input.is_empty() || window_chars == 0 || max_cells == 0 {
        return Vec::new();
    }
    let chars: Vec<char> = input.chars().collect();
    let step = window_chars.max(1);
    let mut cells = Vec::new();
    let mut idx = 0_usize;
    while idx < chars.len() && cells.len() < max_cells {
        let end = (idx + window_chars).min(chars.len());
        let chunk: String = chars[idx..end].iter().collect();
        let h = shannon_entropy(&chunk);
        let band = if h >= 3.5 {
            EntropyBand::High
        } else if h >= 2.8 {
            EntropyBand::Mid
        } else {
            EntropyBand::Low
        };
        cells.push(band);
        idx += step;
    }
    cells
}

#[cfg(test)]
mod tests {
    use super::{EntropyBand, compute_topography};

    #[test]
    fn distinguishes_flat_and_high_entropy_windows() {
        let sample = format!("{}{}", "aaaaaaaaaaaaaaaa", "aB3xK9mP2qR7zW1v");
        let cells = compute_topography(&sample, 16, 10);
        assert_eq!(cells.len(), 2);
        assert_eq!(cells[0], EntropyBand::Low);
        assert_eq!(cells[1], EntropyBand::High);
    }
}
