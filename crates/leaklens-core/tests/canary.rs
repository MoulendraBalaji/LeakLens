//! Canary-secret leak-regression integration test.
//!
//! Ensures a known synthetic canary secret never leaks into debug output,
//! display formatting, finding previews, redacted text, or JSON/MD/SARIF reports.

use leaklens_core::redaction::{RedactOptions, redact_text};
use leaklens_core::reports::{to_masked_json, to_masked_markdown, to_sarif_2_1_0};
use leaklens_core::scan::scan;
use leaklens_core::secret::SecretInput;

#[test]
fn canary_never_appears_in_debug_redaction_or_reports() {
    let canary_value = format!("{}{}", "AKIA", "9CANARY7SECRET654321");
    let raw = format!("export AWS_ACCESS_KEY_ID={canary_value}\n");
    let input = SecretInput::new(raw);

    assert!(!format!("{input:?}").contains(&canary_value));
    assert!(!format!("{input}").contains(&canary_value));

    let result = scan(&input);
    assert!(result.has_findings());
    assert!(!format!("{result:?}").contains(&canary_value));

    for finding in &result.findings {
        assert!(!finding.preview.render().contains(&canary_value));
        assert!(!format!("{finding:?}").contains(&canary_value));
    }

    let redacted = redact_text(&input, &result.findings, RedactOptions::default());
    assert!(!redacted.text().contains(&canary_value));

    let json = to_masked_json(&result.findings, result.score);
    let md = to_masked_markdown(&result.findings, result.score);
    let sarif = to_sarif_2_1_0(&result.findings);
    for exported in [json, md, sarif] {
        assert!(!exported.contains(&canary_value));
    }
}
