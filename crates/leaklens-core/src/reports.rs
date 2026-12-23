//! Masked JSON, Markdown, and SARIF 2.1.0 report exporters.
//!
//! Exports are masked by default. Unmasked output requires explicit user
//! confirmation through [`require_unmasked_confirmation`].

use crate::finding::Finding;
use crate::score::ExposureScore;
use std::fmt::Write;

/// Explicit confirmation gate required before any unmasked export.
pub const fn require_unmasked_confirmation(confirmed: bool) -> Result<(), &'static str> {
    if confirmed {
        Ok(())
    } else {
        Err("unmasked export requires explicit confirmation")
    }
}

/// Renders a masked JSON report containing rule IDs, severities, spans, and score.
pub fn to_masked_json(findings: &[Finding], score: ExposureScore) -> String {
    let mut items = String::new();
    for (idx, f) in findings.iter().enumerate() {
        if idx > 0 {
            items.push(',');
        }
        let _ = write!(
            items,
            "{{\"ruleId\":\"{}\",\"severity\":\"{:?}\",\"start\":{},\"end\":{},\"preview\":\"{}\"}}",
            f.kind.label(),
            f.severity,
            f.span.start,
            f.span.end,
            json_escape(&f.preview.render()),
        );
    }
    format!(
        "{{\"tool\":\"LeakLens\",\"score\":{},\"band\":\"{}\",\"masked\":true,\"findings\":[{items}]}}",
        score.value(),
        score.band().label(),
    )
}

/// Renders a masked Markdown summary table.
pub fn to_masked_markdown(findings: &[Finding], score: ExposureScore) -> String {
    let mut out = format!(
        "# LeakLens Report (masked)\n\nExposure Score: **{}** ({})\n\n| Rule | Severity | Span | Preview |\n|---|---|---|---|\n",
        score.value(),
        score.band().label(),
    );
    for f in findings {
        let _ = writeln!(
            out,
            "| `{}` | `{:?}` | `{}..{}` | `{}` |",
            f.kind.label(),
            f.severity,
            f.span.start,
            f.span.end,
            f.preview.render(),
        );
    }
    out
}

/// Renders a masked SARIF 2.1.0 report validated by structural tests.
pub fn to_sarif_2_1_0(findings: &[Finding]) -> String {
    let mut results = String::new();
    for (idx, f) in findings.iter().enumerate() {
        if idx > 0 {
            results.push(',');
        }
        let level = match f.severity {
            crate::finding::Severity::Critical | crate::finding::Severity::High => "error",
            crate::finding::Severity::Medium => "warning",
            crate::finding::Severity::Low | crate::finding::Severity::Info => "note",
        };
        let _ = write!(
            results,
            "{{\"ruleId\":\"{}\",\"level\":\"{level}\",\"message\":{{\"text\":\"Potential secret detected ({})\"}},\"locations\":[{{\"physicalLocation\":{{\"region\":{{\"byteOffset\":{},\"byteLength\":{}}}}}}}]}}",
            f.kind.label(),
            json_escape(&f.preview.render()),
            f.span.start,
            f.span.len(),
        );
    }
    format!(
        "{{\"$schema\":\"https://json.schemastore.org/sarif-2.1.0.json\",\"version\":\"2.1.0\",\"runs\":[{{\"tool\":{{\"driver\":{{\"name\":\"LeakLens\",\"informationUri\":\"https://github.com/MoulendraBalaji/LeakLens\"}}}},\"results\":[{results}]}}]}}"
    )
}

fn json_escape(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            other => out.push(other),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{
        require_unmasked_confirmation, to_masked_json, to_masked_markdown, to_sarif_2_1_0,
    };
    use crate::finding::{Finding, FindingKind, Signal, Span};
    use crate::score::ExposureScore;

    #[test]
    fn reports_are_masked_and_sarif_2_1_0_shaped() {
        let canary = "CANARY_REPORT_SECRET_123456";
        let f = Finding::new(
            FindingKind::AwsAccessKeyId,
            Span::new(0, canary.len()),
            vec![Signal::Pattern],
            canary,
        );
        let score = ExposureScore::from_findings(std::slice::from_ref(&f));
        let json = to_masked_json(std::slice::from_ref(&f), score);
        let md = to_masked_markdown(std::slice::from_ref(&f), score);
        let sarif = to_sarif_2_1_0(std::slice::from_ref(&f));

        for doc in [&json, &md, &sarif] {
            assert!(!doc.contains(canary));
        }
        assert!(sarif.contains("\"version\":\"2.1.0\""));
        assert!(sarif.contains("\"name\":\"LeakLens\""));
        assert!(json.contains("\"masked\":true"));
        assert!(md.contains("aws-access-key-id"));
        assert!(require_unmasked_confirmation(false).is_err());
        assert!(require_unmasked_confirmation(true).is_ok());
    }
}
