//! Offline user-defined custom rules with bounded in-app testing.

use crate::finding::{Severity, Span};
use regex::Regex;

/// Maximum input bytes evaluated by a custom rule test.
pub const MAX_CUSTOM_TEST_BYTES: usize = 64 * 1024;

/// Compiled user-supplied local regex rule (zero I/O, linear-time `regex`).
#[derive(Debug, Clone)]
pub struct CustomRule {
    /// Stable user label.
    pub id: String,
    /// Configured severity.
    pub severity: Severity,
    regex: Regex,
}

impl CustomRule {
    /// Compiles a custom rule pattern.
    pub fn compile(
        id: impl Into<String>,
        pattern: &str,
        severity: Severity,
    ) -> Result<Self, &'static str> {
        if pattern.trim().is_empty() || pattern.len() > 512 {
            return Err("pattern length must be between 1 and 512 characters");
        }
        let regex = Regex::new(pattern).map_err(|_| "invalid regular expression")?;
        Ok(Self {
            id: id.into(),
            severity,
            regex,
        })
    }

    /// Returns matching byte spans without retaining matched text.
    pub fn test_spans(&self, input: &str) -> Vec<Span> {
        let end = if input.len() > MAX_CUSTOM_TEST_BYTES {
            let mut e = MAX_CUSTOM_TEST_BYTES;
            while !input.is_char_boundary(e) {
                e = e.saturating_sub(1);
            }
            e
        } else {
            input.len()
        };
        self.regex
            .find_iter(&input[..end])
            .map(|m| Span::new(m.start(), m.end()))
            .collect()
    }
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod tests {
    use super::CustomRule;
    use crate::finding::Severity;

    #[test]
    fn custom_rule_compiles_and_returns_spans_only() {
        let rule = CustomRule::compile("corp.tok", r"CORP_[A-Z0-9]{8}", Severity::High)
            .expect("valid pattern");
        let spans = rule.test_spans("token=CORP_1234ABCD end");
        assert_eq!(spans.len(), 1);
        assert_eq!(spans[0].start, 6);
        assert!(CustomRule::compile("bad", "[unclosed", Severity::Low).is_err());
    }
}
