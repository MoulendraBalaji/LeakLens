//! Property tests for length-preserving redaction.

use leaklens_core::finding::{Finding, FindingKind, Signal, Span};
use leaklens_core::redaction::{RedactOptions, redact_text};
use leaklens_core::scan::scan;
use leaklens_core::secret::SecretInput;
use proptest::prelude::*;

fn ascii_char() -> impl Strategy<Value = char> {
    prop_oneof![
        prop::char::range('a', 'z'),
        prop::char::range('0', '9'),
        Just(' '),
        Just('\n'),
        Just('\r'),
        Just(':'),
        Just('='),
        Just('"'),
        Just('\''),
        Just('-'),
        Just('_'),
    ]
}

fn unicode_char() -> impl Strategy<Value = char> {
    prop_oneof![
        prop::char::range('a', 'z'),
        prop::char::range('\u{00E9}', '\u{00F6}'),
        prop::char::range('\u{4E00}', '\u{4E20}'),
        Just('\n'),
    ]
}

fn make_findings(input: &str, pairs: &[(usize, usize)]) -> Vec<Finding> {
    pairs
        .iter()
        .map(|&(left, right)| {
            let start = left.min(right).min(input.len());
            let end = left.max(right).min(input.len()).max(start);
            let raw = input.get(start..end).unwrap_or("");
            Finding::new(
                FindingKind::GenericCredential,
                Span::new(start, end),
                vec![Signal::Context],
                raw,
            )
        })
        .collect()
}

fn covered(spans: &[Span], byte_index: usize) -> bool {
    spans
        .iter()
        .any(|span| span.start <= byte_index && byte_index < span.end)
}

proptest! {
    #[test]
    fn ascii_redaction_preserves_scalar_count_and_byte_length(
        chars in prop::collection::vec(ascii_char(), 0..80),
        pairs in prop::collection::vec((0usize..40, 0usize..40), 0..10),
    ) {
        let text: String = chars.into_iter().collect();
        let input = SecretInput::new(text.clone());
        let findings = make_findings(&text, &pairs);
        let options = RedactOptions::default();
        let out = redact_text(&input, &findings, options);

        prop_assert_eq!(out.text().chars().count(), text.chars().count());
        prop_assert_eq!(out.text().len(), text.len());

        let original: Vec<(usize, char)> = text.char_indices().collect();
        let redacted: Vec<(usize, char)> = out.text().char_indices().collect();
        for ((byte_index, original_char), (_, new_char)) in original.iter().zip(redacted.iter()) {
            if covered(out.spans(), *byte_index) {
                if !matches!(original_char, '\n' | '\r') {
                    prop_assert_eq!(*new_char, options.replacement);
                }
            } else {
                prop_assert_eq!(*new_char, *original_char);
            }
        }
    }

    #[test]
    fn unicode_redaction_preserves_scalars_and_untouched_text(
        chars in prop::collection::vec(unicode_char(), 0..40),
        pairs in prop::collection::vec((0usize..30, 0usize..30), 0..8),
    ) {
        let text: String = chars.into_iter().collect();
        let input = SecretInput::new(text.clone());
        let findings = make_findings(&text, &pairs);
        let options = RedactOptions::default();
        let out = redact_text(&input, &findings, options);

        prop_assert_eq!(out.text().chars().count(), text.chars().count());

        let original: Vec<(usize, char)> = text.char_indices().collect();
        let redacted: Vec<(usize, char)> = out.text().char_indices().collect();
        for ((byte_index, original_char), (_, new_char)) in original.iter().zip(redacted.iter()) {
            if covered(out.spans(), *byte_index) {
                if !matches!(original_char, '\n' | '\r') {
                    prop_assert_eq!(*new_char, options.replacement);
                }
            } else {
                prop_assert_eq!(*new_char, *original_char);
            }
        }
    }

    #[test]
    fn scan_then_redact_drops_the_original_token(
        prefix in prop::collection::vec(ascii_char(), 0..20),
        token in "[A-Za-z0-9]{20,40}",
        suffix in prop::collection::vec(ascii_char(), 0..20),
    ) {
        let prefix: String = prefix.into_iter().collect();
        let suffix: String = suffix.into_iter().collect();
        let text = format!("{prefix}AKIAIOSFODNN7EXAMPLE{token}{suffix}");
        let input = SecretInput::new(text.clone());
        let result = scan(&input);
        let out = redact_text(&input, result.findings(), RedactOptions::default());

        prop_assert!(!out.text().contains("AKIAIOSFODNN7EXAMPLE"));
        prop_assert_eq!(out.text().chars().count(), text.chars().count());
    }
}
