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
}
