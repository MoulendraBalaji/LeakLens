use crate::detectors;
use crate::finding::Finding;
use crate::score::{ExposureScore, ScoreBreakdown};
use crate::secret::SecretInput;

/// Stable identifier for the detector ruleset, recorded in receipts.
pub const DETECTOR_VERSION: &str = "core-0.1.0-stage2";

/// Output of a full scan. Contains no raw secret text.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ScanResult {
    /// Non-overlapping findings ordered by input position.
    pub findings: Vec<Finding>,
    /// Transparent exposure score.
    pub score: ExposureScore,
    /// Per-severity breakdown of the score.
    pub breakdown: ScoreBreakdown,
    /// Unicode scalar count of the scanned input.
    pub input_chars: usize,
    /// Ruleset identifier used for this scan.
    pub detector_version: &'static str,
}

impl ScanResult {
    /// Returns `true` when at least one finding was produced.
    pub fn has_findings(&self) -> bool {
        !self.findings.is_empty()
    }

    /// Returns the findings as a slice.
    pub fn findings(&self) -> &[Finding] {
        &self.findings
    }
}

/// Runs all detectors and resolves overlapping proposals deterministically.
///
/// Priority is severity first, then signal count, then earlier start, then
/// longer span. A proposal that overlaps an already selected finding is
/// discarded. No raw text is retained in the result.
pub fn scan(input: &SecretInput) -> ScanResult {
    let raw = input.as_str();
    let mut proposals = detectors::detect_all(raw);

    proposals.sort_by(|left, right| {
        right
            .kind
            .default_severity()
            .cmp(&left.kind.default_severity())
            .then_with(|| right.signals.len().cmp(&left.signals.len()))
            .then_with(|| left.span.start.cmp(&right.span.start))
            .then_with(|| right.span.len().cmp(&left.span.len()))
    });

    let mut findings: Vec<Finding> = Vec::new();
    for proposal in proposals {
        if proposal.span.is_empty()
            || findings
                .iter()
                .any(|finding| finding.span.overlaps(proposal.span))
        {
            continue;
        }
        let Some(raw_slice) = raw.get(proposal.span.start..proposal.span.end) else {
            continue;
        };
        findings.push(Finding::new(
            proposal.kind,
            proposal.span,
            proposal.signals,
            raw_slice,
        ));
    }
    findings.sort_by_key(|finding| finding.span.start);

    ScanResult {
        score: ExposureScore::from_findings(&findings),
        breakdown: ScoreBreakdown::new(&findings),
        findings,
        input_chars: input.len(),
        detector_version: DETECTOR_VERSION,
    }
}

#[cfg(test)]
mod tests {
    use super::{DETECTOR_VERSION, scan};
    use crate::finding::FindingKind;
    use crate::secret::SecretInput;

    #[test]
    fn scan_is_deterministic_and_masked() {
        let input = SecretInput::new("user=AKIAIOSFODNN7EXAMPLE pw=hunter2secret");
        let first = scan(&input);
        let second = scan(&input);
        assert_eq!(first, second);
        assert_eq!(first.detector_version, DETECTOR_VERSION);
        assert!(!format!("{first:?}").contains("AKIA"));
        assert!(!format!("{first:?}").contains("hunter2secret"));
    }

    #[test]
    fn overlapping_proposals_resolve_to_the_stronger_finding() {
        let input = SecretInput::new("token=ghp_123456789012345678901234567890123456");
        let result = scan(&input);
        assert!(
            result
                .findings
                .iter()
                .any(|finding| finding.kind == FindingKind::GithubToken)
        );
        for pair in result.findings.windows(2) {
            assert!(!pair[0].span.overlaps(pair[1].span));
        }
    }
}
