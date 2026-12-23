use crate::finding::{Finding, Severity};

/// Point weight assigned to a single finding of each severity.
pub const fn weight_for(severity: Severity) -> u32 {
    match severity {
        Severity::Info => 0,
        Severity::Low => 5,
        Severity::Medium => 15,
        Severity::High => 35,
        Severity::Critical => 60,
    }
}

const fn severity_index(severity: Severity) -> usize {
    match severity {
        Severity::Info => 0,
        Severity::Low => 1,
        Severity::Medium => 2,
        Severity::High => 3,
        Severity::Critical => 4,
    }
}

/// Qualitative band derived from the capped score.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum ScoreBand {
    /// No scored findings.
    Clear,
    /// One to nineteen points.
    Low,
    /// Twenty to forty-nine points.
    Elevated,
    /// Fifty to seventy-nine points.
    High,
    /// Eighty to one hundred points.
    Critical,
}

impl ScoreBand {
    const fn from_points(points: u32) -> Self {
        match points {
            0 => Self::Clear,
            1..=19 => Self::Low,
            20..=49 => Self::Elevated,
            50..=79 => Self::High,
            80..=u32::MAX => Self::Critical,
        }
    }

    /// Returns a stable label used in reports and evidence.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Clear => "clear",
            Self::Low => "low",
            Self::Elevated => "elevated",
            Self::High => "high",
            Self::Critical => "critical",
        }
    }
}

/// Per-severity counts and points behind an [`ExposureScore`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ScoreBreakdown {
    counts: [usize; 5],
    points: [u32; 5],
}

impl ScoreBreakdown {
    /// Builds a breakdown from findings.
    pub fn new(findings: &[Finding]) -> Self {
        let mut counts = [0_usize; 5];
        let mut points = [0_u32; 5];
        for finding in findings {
            let index = severity_index(finding.severity);
            counts[index] += 1;
            points[index] = points[index].saturating_add(weight_for(finding.severity));
        }
        Self { counts, points }
    }

    /// Returns the number of findings at `severity`.
    pub const fn count_for(&self, severity: Severity) -> usize {
        self.counts[severity_index(severity)]
    }

    /// Returns the points contributed by `severity`.
    pub const fn points_for(&self, severity: Severity) -> u32 {
        self.points[severity_index(severity)]
    }
}

/// A transparent exposure score in the range `0..=100`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ExposureScore {
    points: u32,
    value: u8,
    band: ScoreBand,
}

impl ExposureScore {
    /// Computes the score from findings using the published weights.
    pub fn from_findings(findings: &[Finding]) -> Self {
        let points = findings
            .iter()
            .fold(0_u32, |sum, finding| {
                sum.saturating_add(weight_for(finding.severity))
            })
            .min(100);
        let value = u8::try_from(points).unwrap_or(100);
        Self {
            points,
            value,
            band: ScoreBand::from_points(points),
        }
    }

    /// Returns the uncapped point total before the `100` cap.
    pub const fn points(&self) -> u32 {
        self.points
    }

    /// Returns the capped score used by the UI.
    pub const fn value(&self) -> u8 {
        self.value
    }

    /// Returns the qualitative band.
    pub const fn band(&self) -> ScoreBand {
        self.band
    }
}

#[cfg(test)]
mod tests {
    use super::{ExposureScore, ScoreBand, weight_for};
    use crate::finding::{Finding, FindingKind, Severity, Signal, Span};

    fn finding(severity: Severity) -> Finding {
        Finding {
            kind: FindingKind::GenericCredential,
            severity,
            span: Span::new(0, 8),
            signals: vec![Signal::Context],
            preview: crate::finding::FindingPreview::new("12345678"),
        }
    }

    #[test]
    fn weights_are_published() {
        assert_eq!(weight_for(Severity::Info), 0);
        assert_eq!(weight_for(Severity::Low), 5);
        assert_eq!(weight_for(Severity::Medium), 15);
        assert_eq!(weight_for(Severity::High), 35);
        assert_eq!(weight_for(Severity::Critical), 60);
    }

    #[test]
    fn empty_input_is_clear() {
        let score = ExposureScore::from_findings(&[]);
        assert_eq!(score.value(), 0);
        assert_eq!(score.band(), ScoreBand::Clear);
    }

    #[test]
    fn score_sums_and_caps() {
        let findings = vec![
            finding(Severity::High),
            finding(Severity::Medium),
            finding(Severity::Low),
        ];
        let score = ExposureScore::from_findings(&findings);
        assert_eq!(score.points(), 55);
        assert_eq!(score.value(), 55);
        assert_eq!(score.band(), ScoreBand::High);

        let many = vec![finding(Severity::Critical); 5];
        assert_eq!(ExposureScore::from_findings(&many).value(), 100);
    }

    #[test]
    fn breakdown_matches_score() {
        let findings = vec![finding(Severity::High), finding(Severity::High)];
        let breakdown = super::ScoreBreakdown::new(&findings);
        assert_eq!(breakdown.count_for(Severity::High), 2);
        assert_eq!(breakdown.points_for(Severity::High), 70);
        assert_eq!(breakdown.points_for(Severity::Low), 0);
    }

    #[test]
    fn score_is_monotonic_with_added_or_stronger_findings() {
        let base = vec![finding(Severity::Low)];
        let more = vec![finding(Severity::Low), finding(Severity::Low)];
        let stronger = vec![finding(Severity::High)];
        assert!(
            ExposureScore::from_findings(&more).value()
                >= ExposureScore::from_findings(&base).value()
        );
        assert!(
            ExposureScore::from_findings(&stronger).value()
                >= ExposureScore::from_findings(&base).value()
        );
    }
}
