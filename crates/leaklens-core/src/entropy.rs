use std::collections::HashMap;

/// Minimum Shannon entropy (bits per scalar) for the entropy detector.
pub const HIGH_ENTROPY_THRESHOLD: f64 = 3.5;

fn as_f64(value: usize) -> f64 {
    f64::from(u32::try_from(value).unwrap_or(u32::MAX))
}

/// Computes Shannon entropy in bits per Unicode scalar value.
pub fn shannon_entropy(text: &str) -> f64 {
    let mut counts: HashMap<char, usize> = HashMap::new();
    for ch in text.chars() {
        *counts.entry(ch).or_insert(0) += 1;
    }
    entropy_from_counts(counts.values().copied(), text.chars().count())
}

/// Computes Shannon entropy in bits per byte.
pub fn shannon_entropy_bytes(bytes: &[u8]) -> f64 {
    let mut counts: HashMap<u8, usize> = HashMap::new();
    for byte in bytes {
        *counts.entry(*byte).or_insert(0) += 1;
    }
    entropy_from_counts(counts.values().copied(), bytes.len())
}

fn entropy_from_counts<I>(counts: I, total: usize) -> f64
where
    I: IntoIterator<Item = usize>,
{
    if total == 0 {
        return 0.0;
    }
    let divisor = as_f64(total);
    counts.into_iter().fold(0.0, |sum, count| {
        let probability = as_f64(count) / divisor;
        probability.mul_add(-probability.log2(), sum)
    })
}

/// Returns `true` when the text crosses the configured entropy threshold.
pub fn is_high_entropy(text: &str) -> bool {
    shannon_entropy(text) >= HIGH_ENTROPY_THRESHOLD
}

#[cfg(test)]
mod tests {
    use super::{HIGH_ENTROPY_THRESHOLD, is_high_entropy, shannon_entropy, shannon_entropy_bytes};

    fn close(actual: f64, expected: f64) -> bool {
        (actual - expected).abs() < 1e-9
    }

    #[test]
    fn constant_input_has_zero_entropy() {
        assert!(close(shannon_entropy("aaaaaaaa"), 0.0));
        assert!(close(shannon_entropy_bytes(&[7; 8]), 0.0));
    }

    #[test]
    fn binary_input_has_one_bit_entropy() {
        assert!(close(shannon_entropy("abababab"), 1.0));
    }

    #[test]
    fn empty_input_is_zero() {
        assert!(close(shannon_entropy(""), 0.0));
        assert!(close(shannon_entropy_bytes(&[]), 0.0));
    }

    #[test]
    fn mixed_input_crosses_threshold() {
        let token = "aB3dE7gJ9kLmN4pQ6rS8tU0vW2xY5z";
        assert!(shannon_entropy(token) >= HIGH_ENTROPY_THRESHOLD);
        assert!(is_high_entropy(token));
        assert!(!is_high_entropy("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"));
    }
}
