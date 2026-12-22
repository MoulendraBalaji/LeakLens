use secrecy::{ExposeSecret, SecretString};
use std::fmt;
use zeroize::Zeroize;

/// Owned raw input text that is masked by construction.
///
/// The value is held in a [`SecretString`], which zeroizes its buffer on drop.
/// Neither [`fmt::Debug`] nor [`fmt::Display`] exposes the contained text.
pub struct SecretInput {
    inner: SecretString,
}

impl SecretInput {
    /// Wraps raw input text.
    pub fn new(value: impl Into<String>) -> Self {
        Self {
            inner: SecretString::from(value.into()),
        }
    }

    /// Returns the number of Unicode scalar values in the input.
    pub fn len(&self) -> usize {
        self.inner.expose_secret().chars().count()
    }

    /// Returns `true` when the input contains no characters.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub(crate) fn as_str(&self) -> &str {
        self.inner.expose_secret()
    }

    /// Returns `true` when `needle` occurs in this input.
    ///
    /// The comparison happens inside this crate so callers such as OCR checks
    /// can test expected tokens without exposing or logging raw text.
    pub fn contains_masked(&self, needle: &Self) -> bool {
        self.as_str().contains(needle.as_str())
    }

    /// Returns `true` when both inputs contain the same text.
    pub fn eq_masked(&self, other: &Self) -> bool {
        self.as_str() == other.as_str()
    }

    /// Levenshtein edit distance over Unicode scalars, without exposing text.
    pub fn edit_distance_masked(&self, other: &Self) -> usize {
        edit_distance_chars(&self.chars(), &other.chars())
    }

    /// Smallest edit distance between `needle` and any substring of `self`
    /// whose scalar length is close to `needle`'s length.
    ///
    /// This lets OCR benchmarks measure character error rate for a token
    /// embedded in surrounding text while keeping both strings masked.
    pub fn best_substring_edit_distance_masked(&self, needle: &Self) -> usize {
        let haystack: Vec<char> = self.chars();
        let target: Vec<char> = needle.chars();
        if target.is_empty() {
            return 0;
        }
        let slack = (target.len() / 4).max(2);
        let min_len = target.len().saturating_sub(slack).max(1);
        let max_len = target.len() + slack;
        let mut best = usize::MAX;
        for start in 0..haystack.len() {
            for len in min_len..=max_len {
                let Some(end) = start.checked_add(len) else {
                    break;
                };
                if end > haystack.len() {
                    break;
                }
                let distance = edit_distance_chars(&haystack[start..end], &target);
                best = best.min(distance);
                if best == 0 {
                    return 0;
                }
            }
        }
        if best == usize::MAX {
            target.len()
        } else {
            best
        }
    }

    /// Returns `true` when any token-shaped run crosses the high-entropy
    /// threshold, without exposing the raw text.
    #[must_use]
    pub fn has_high_entropy_run_masked(&self, min_len: usize) -> bool {
        self.as_str()
            .split(|ch: char| {
                !ch.is_ascii_alphanumeric() && !matches!(ch, '+' | '/' | '=' | '_' | '-')
            })
            .any(|run| run.len() >= min_len && crate::entropy::is_high_entropy(run))
    }

    /// Joins masked inputs with `separator` without exposing their contents.
    #[must_use]
    pub fn join_masked(inputs: &[Self], separator: &str) -> Self {
        Self::new(
            inputs
                .iter()
                .map(Self::as_str)
                .collect::<Vec<_>>()
                .join(separator),
        )
    }

    fn chars(&self) -> Vec<char> {
        self.as_str().chars().collect()
    }
}

fn edit_distance_chars(left: &[char], right: &[char]) -> usize {
    if left.len() < right.len() {
        return edit_distance_chars(right, left);
    }
    let mut previous: Vec<usize> = (0..=right.len()).collect();
    let mut current = vec![0usize; right.len() + 1];
    for (i, &a) in left.iter().enumerate() {
        current[0] = i + 1;
        for (j, &b) in right.iter().enumerate() {
            let substitution = usize::from(a != b);
            current[j + 1] = (previous[j + 1] + 1)
                .min(current[j] + 1)
                .min(previous[j] + substitution);
        }
        std::mem::swap(&mut previous, &mut current);
    }
    previous[right.len()]
}

impl Clone for SecretInput {
    fn clone(&self) -> Self {
        Self::new(self.as_str())
    }
}

impl Drop for SecretInput {
    fn drop(&mut self) {
        // `SecretString` also zeroizes on drop. The explicit call makes the
        // invariant auditable at this type's boundary.
        self.inner.zeroize();
    }
}

impl fmt::Debug for SecretInput {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("SecretInput")
            .field("len", &self.len())
            .field("value", &"[REDACTED]")
            .finish()
    }
}

impl fmt::Display for SecretInput {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("[REDACTED]")
    }
}

impl From<&str> for SecretInput {
    fn from(value: &str) -> Self {
        Self::new(value)
    }
}

impl From<String> for SecretInput {
    fn from(value: String) -> Self {
        Self::new(value)
    }
}

#[cfg(test)]
mod tests {
    use super::SecretInput;

    #[test]
    fn debug_and_display_are_masked() {
        let secret = SecretInput::new("AKIAIOSFODNN7EXAMPLE");
        let debug = format!("{secret:?}");
        let display = format!("{secret}");

        assert!(!debug.contains("AKIA"));
        assert!(!display.contains("AKIA"));
        assert!(debug.contains("[REDACTED]"));
        assert_eq!(display, "[REDACTED]");
    }

    #[test]
    fn len_counts_unicode_scalars() {
        let secret = SecretInput::new("aé中");
        assert_eq!(secret.len(), 3);
        assert!(!secret.is_empty());
        assert!(SecretInput::new("").is_empty());
    }

    #[test]
    fn masked_comparisons_do_not_expose_text() {
        let input = SecretInput::new("prefix AKIAIOSFODNN7EXAMPLE suffix");
        let token = SecretInput::new("AKIAIOSFODNN7EXAMPLE");
        let missing = SecretInput::new("not-present");

        assert!(input.contains_masked(&token));
        assert!(!input.contains_masked(&missing));
        assert!(input.eq_masked(&SecretInput::new("prefix AKIAIOSFODNN7EXAMPLE suffix")));
        assert!(!input.eq_masked(&token));
    }

    #[test]
    fn masked_edit_distance_counts_character_errors() {
        let expected = SecretInput::new("AKIAIOSFODNN7EXAMPLE");
        let ocr = SecretInput::new("AKIAIOSFODNN7EXAMPL3");
        assert_eq!(expected.edit_distance_masked(&ocr), 1);
        assert_eq!(expected.edit_distance_masked(&expected), 0);
    }

    #[test]
    fn masked_substring_edit_distance_ignores_context() {
        let context = SecretInput::new("export TOKEN = AKIAIOSF0DNN7EXAMPLE # note");
        let expected = SecretInput::new("AKIAIOSFODNN7EXAMPLE");
        assert_eq!(context.best_substring_edit_distance_masked(&expected), 1);
    }
}
