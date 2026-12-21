//! Synthetic corpus tests for detection, masking, and redaction.

use leaklens_core::finding::FindingKind;
use leaklens_core::redaction::redact;
use leaklens_core::scan::scan;
use leaklens_core::secret::SecretInput;

/// Synthetic fixtures only. These are shaped like credentials but are not real.
fn cases() -> Vec<(&'static str, String, FindingKind)> {
    vec![
        (
            "aws",
            "AKIAIOSFODNN7EXAMPLE".to_owned(),
            FindingKind::AwsAccessKeyId,
        ),
        (
            "github",
            format!("ghp_{}", "a".repeat(36)),
            FindingKind::GithubToken,
        ),
        (
            "slack",
            format!("xoxb-{}-{}", "1".repeat(12), "a".repeat(30)),
            FindingKind::SlackToken,
        ),
        (
            "google",
            format!("AIza{}", "B".repeat(35)),
            FindingKind::GoogleApiKey,
        ),
        (
            "jwt",
            format!(
                "eyJ{}.{}.{}",
                "A".repeat(20),
                "B".repeat(20),
                "C".repeat(30)
            ),
            FindingKind::Jwt,
        ),
        (
            "bearer",
            "Authorization: Bearer abcDEF1234567890ghij".to_owned(),
            FindingKind::BearerToken,
        ),
        (
            "basic-auth-url",
            "https://alice:hunter2@example.internal/path".to_owned(),
            FindingKind::BasicAuthUrl,
        ),
        (
            "generic-credential",
            "password = \"correct-horse-battery\"".to_owned(),
            FindingKind::GenericCredential,
        ),
        (
            "private-key",
            "-----BEGIN PRIVATE KEY-----\nQUJD\n-----END PRIVATE KEY-----".to_owned(),
            FindingKind::PrivateKeyBlock,
        ),
        (
            "high-entropy",
            "aB3dE7gJ9kLmN4pQ6rS8tU0vW2x".to_owned(),
            FindingKind::HighEntropyToken,
        ),
    ]
}

#[test]
fn corpus_cases_are_detected_explained_and_masked() {
    for (name, raw, kind) in cases() {
        let text = format!("before {raw} after");
        let input = SecretInput::new(text.clone());
        let result = scan(&input);

        assert!(
            result.findings().iter().any(|finding| finding.kind == kind),
            "{name}: expected {kind:?} finding"
        );

        let rendered = format!("{result:?}");
        assert!(
            !rendered.contains(&raw),
            "{name}: debug output leaked input"
        );

        for finding in result.findings() {
            assert!(
                !finding.preview.render().contains(&raw),
                "{name}: preview leaked input"
            );
            assert!(
                !finding.signals.is_empty(),
                "{name}: finding has no signals"
            );
        }

        let redacted = redact(&input, result.findings());
        assert!(
            !redacted.text().contains(&raw),
            "{name}: redacted output retained input"
        );
        assert_eq!(
            redacted.text().chars().count(),
            text.chars().count(),
            "{name}: scalar count changed"
        );
    }
}

#[test]
fn unicode_prefix_keeps_spans_on_character_boundaries() {
    let raw = "AKIAIOSFODNN7EXAMPLE";
    let text = format!("学生：{raw}！");
    let input = SecretInput::new(text.clone());
    let result = scan(&input);
    let finding = result
        .findings()
        .iter()
        .find(|entry| entry.kind == FindingKind::AwsAccessKeyId);

    assert!(finding.is_some(), "expected AWS finding after Unicode text");
    if let Some(finding) = finding {
        assert_eq!(text.get(finding.span.start..finding.span.end), Some(raw));
        let redacted = redact(&input, result.findings());
        assert_eq!(redacted.text().chars().count(), text.chars().count());
        assert!(!redacted.text().contains(raw));
    }
}

#[test]
fn empty_input_has_no_findings() {
    let input = SecretInput::new("");
    let result = scan(&input);
    assert!(!result.has_findings());
    assert_eq!(result.score.value(), 0);
}
