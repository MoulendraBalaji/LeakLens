use crate::finding::{Finding, Span};
use crate::secret::SecretInput;

/// Options for text redaction.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RedactOptions {
    /// Character written over each redacted scalar.
    pub replacement: char,
    /// Keep `'\n'` and `'\r'` unchanged inside a redacted region.
    pub preserve_newlines: bool,
}

impl Default for RedactOptions {
    fn default() -> Self {
        Self {
            // ASCII keeps byte length stable as well as scalar count.
            replacement: 'X',
            preserve_newlines: true,
        }
    }
}

/// Text with findings replaced. The output contains no raw secret material.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RedactedText {
    text: String,
    spans: Vec<Span>,
    replaced_chars: usize,
}

impl RedactedText {
    /// Returns the redacted text.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Returns merged, original-offset spans that were redacted.
    pub fn spans(&self) -> &[Span] {
        &self.spans
    }

    /// Returns the number of scalar values that were replaced.
    pub const fn replaced_chars(&self) -> usize {
        self.replaced_chars
    }
}

fn merged_spans(input: &str, findings: &[Finding]) -> Vec<Span> {
    let mut spans: Vec<Span> = findings
        .iter()
        .map(|finding| finding.span)
        .filter(|span| {
            !span.is_empty()
                && span.end <= input.len()
                && input.is_char_boundary(span.start)
                && input.is_char_boundary(span.end)
        })
        .collect();
    spans.sort_by_key(|span| span.start);

    let mut merged: Vec<Span> = Vec::new();
    for span in spans {
        match merged.last_mut() {
            Some(current) if span.start <= current.end => {
                current.end = current.end.max(span.end);
            }
            _ => merged.push(span),
        }
    }
    merged
}

/// Replaces every finding region in `input` with the configured character.
///
/// Scalar count is always preserved. With the default ASCII replacement, byte
/// length is preserved too. Overlapping and adjacent findings are merged, so
/// no region is replaced twice.
pub fn redact_text(
    input: &SecretInput,
    findings: &[Finding],
    options: RedactOptions,
) -> RedactedText {
    let raw = input.as_str();
    let spans = merged_spans(raw, findings);
    let mut text = String::with_capacity(raw.len());
    let mut replaced_chars = 0_usize;
    let mut span_index = 0_usize;

    for (byte_index, ch) in raw.char_indices() {
        while span_index < spans.len() && spans[span_index].end <= byte_index {
            span_index += 1;
        }
        let covered = span_index < spans.len()
            && spans[span_index].start <= byte_index
            && byte_index < spans[span_index].end;
        if covered && !(options.preserve_newlines && matches!(ch, '\n' | '\r')) {
            text.push(options.replacement);
            replaced_chars += 1;
        } else {
            text.push(ch);
        }
    }

    RedactedText {
        text,
        spans,
        replaced_chars,
    }
}

/// Redacts with default options.
pub fn redact(input: &SecretInput, findings: &[Finding]) -> RedactedText {
    redact_text(input, findings, RedactOptions::default())
}

#[cfg(test)]
mod tests {
    use super::{RedactOptions, redact, redact_text};
    use crate::finding::{Finding, FindingKind, Signal, Span};
    use crate::secret::SecretInput;

    #[test]
    fn preserves_scalar_and_byte_length() {
        let raw = "AKIAIOSFODNN7EXAMPLE";
        let input = SecretInput::new(raw);
        let finding = Finding::new(
            FindingKind::AwsAccessKeyId,
            Span::new(0, raw.len()),
            vec![Signal::Pattern],
            raw,
        );
        let out = redact(&input, &[finding]);
        assert_eq!(out.text().chars().count(), raw.chars().count());
        assert_eq!(out.text().len(), raw.len());
        assert!(!out.text().contains("AKIA"));
        assert_eq!(out.replaced_chars(), raw.len());
    }

    #[test]
    fn merges_overlaps_without_double_replacement() {
        let raw = "abcdefghij";
        let input = SecretInput::new(raw);
        let findings = vec![
            Finding::new(
                FindingKind::GenericCredential,
                Span::new(1, 6),
                vec![Signal::Context],
                &raw[1..6],
            ),
            Finding::new(
                FindingKind::HighEntropyToken,
                Span::new(4, 9),
                vec![Signal::Entropy],
                &raw[4..9],
            ),
        ];
        let out = redact(&input, &findings);
        assert_eq!(out.spans().len(), 1);
        assert_eq!(out.text(), "aXXXXXXXXj");
        assert_eq!(out.replaced_chars(), 8);
    }

    #[test]
    fn preserves_line_shape() {
        let raw = "secret\nsecond";
        let input = SecretInput::new(raw);
        let finding = Finding::new(
            FindingKind::GenericCredential,
            Span::new(0, raw.len()),
            vec![Signal::Context],
            raw,
        );
        let out = redact(&input, &[finding]);
        assert_eq!(out.text(), "XXXXXX\nXXXXXX");
        assert_eq!(out.text().lines().count(), raw.lines().count());
    }

    #[test]
    fn unicode_scalar_count_is_preserved() {
        let raw = "学生:AKIAIOSFODNN7EXAMPLE！";
        let start = raw.find("AKIA").unwrap_or(0);
        let input = SecretInput::new(raw);
        let finding = Finding::new(
            FindingKind::AwsAccessKeyId,
            Span::new(start, start + 20),
            vec![Signal::Pattern],
            "AKIAIOSFODNN7EXAMPLE",
        );
        let out = redact(&input, &[finding]);
        assert_eq!(out.text().chars().count(), raw.chars().count());
        assert!(out.text().contains("学生"));
    }

    #[test]
    fn invalid_spans_are_ignored() {
        let input = SecretInput::new("abc");
        let finding = Finding::new(
            FindingKind::HighEntropyToken,
            Span::new(2, 99),
            vec![Signal::Entropy],
            "c",
        );
        let out = redact_text(
            &input,
            &[finding],
            RedactOptions {
                replacement: '#',
                preserve_newlines: false,
            },
        );
        assert_eq!(out.text(), "abc");
        assert_eq!(out.spans().len(), 0);
    }
}
