use std::fmt;

/// Ordered severity assigned to a finding.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub enum Severity {
    /// Informational signal; never scored.
    Info,
    /// Low-confidence or low-impact signal.
    Low,
    /// Confirmed pattern with moderate impact.
    Medium,
    /// Confirmed credential or key material.
    High,
    /// Private key material or a credential granting broad access.
    Critical,
}

/// Detector family that produced a finding.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum FindingKind {
    /// AWS access key ID (`AKIA`/`ASIA` prefixed).
    AwsAccessKeyId,
    /// GitHub personal access token or fine-grained token.
    GithubToken,
    /// Slack token (`xox…` family).
    SlackToken,
    /// Google API key (`AIza` prefixed).
    GoogleApiKey,
    /// PEM-encoded private key block.
    PrivateKeyBlock,
    /// JSON Web Token shape.
    Jwt,
    /// HTTP `Authorization: Bearer` credential.
    BearerToken,
    /// URL with embedded basic-auth credentials.
    BasicAuthUrl,
    /// Keyword-led assignment such as `password = …`.
    GenericCredential,
    /// High-entropy token without a vendor-specific signature.
    HighEntropyToken,
}

impl FindingKind {
    /// Returns the default severity for this detector family.
    pub const fn default_severity(self) -> Severity {
        match self {
            Self::AwsAccessKeyId
            | Self::GithubToken
            | Self::SlackToken
            | Self::GoogleApiKey
            | Self::BearerToken => Severity::High,
            Self::PrivateKeyBlock => Severity::Critical,
            Self::BasicAuthUrl | Self::GenericCredential | Self::Jwt => Severity::Medium,
            Self::HighEntropyToken => Severity::Low,
        }
    }

    /// Returns a stable label used in reports and evidence.
    pub const fn label(self) -> &'static str {
        match self {
            Self::AwsAccessKeyId => "aws-access-key-id",
            Self::GithubToken => "github-token",
            Self::SlackToken => "slack-token",
            Self::GoogleApiKey => "google-api-key",
            Self::PrivateKeyBlock => "private-key-block",
            Self::Jwt => "jwt",
            Self::BearerToken => "bearer-token",
            Self::BasicAuthUrl => "basic-auth-url",
            Self::GenericCredential => "generic-credential",
            Self::HighEntropyToken => "high-entropy-token",
        }
    }
}

/// Evidence channel that contributed to a finding.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub enum Signal {
    /// A vendor-specific pattern matched.
    Pattern,
    /// Prefix, alphabet, and length checks passed.
    Validator,
    /// A structured form (PEM, JWT, URL, or field assignment) matched.
    Structure,
    /// Nearby keywords supplied context.
    Context,
    /// Character-distribution entropy crossed the threshold.
    Entropy,
}

impl Signal {
    /// Returns a stable label used in reports and evidence.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Pattern => "pattern",
            Self::Validator => "validator",
            Self::Structure => "structure",
            Self::Context => "context",
            Self::Entropy => "entropy",
        }
    }
}

/// Byte offsets describing a region of the input.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct Span {
    /// Inclusive start byte offset.
    pub start: usize,
    /// Exclusive end byte offset.
    pub end: usize,
}

impl Span {
    /// Creates a span. Callers must ensure both offsets are character boundaries.
    pub const fn new(start: usize, end: usize) -> Self {
        Self { start, end }
    }

    /// Returns the byte length of the span.
    pub const fn len(self) -> usize {
        self.end.saturating_sub(self.start)
    }

    /// Returns `true` when the span is empty.
    pub const fn is_empty(self) -> bool {
        self.start >= self.end
    }

    /// Returns `true` when `other` shares at least one byte with this span.
    pub const fn overlaps(self, other: Self) -> bool {
        self.start < other.end && other.start < self.end
    }

    /// Returns `true` when `other` lies fully inside this span.
    pub const fn contains(self, other: Self) -> bool {
        self.start <= other.start && other.end <= self.end
    }
}

/// A non-secret preview of a finding.
///
/// Only counts are stored. No prefix, suffix, or raw character is retained, so
/// this type can be logged or rendered without leaking secret material.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct FindingPreview {
    char_count: usize,
    byte_len: usize,
}

impl FindingPreview {
    /// Builds a preview from raw text, retaining only its size.
    pub fn new(raw: &str) -> Self {
        Self {
            char_count: raw.chars().count(),
            byte_len: raw.len(),
        }
    }

    /// Returns the number of Unicode scalar values in the original text.
    pub const fn char_count(self) -> usize {
        self.char_count
    }

    /// Returns the byte length of the original text.
    pub const fn byte_len(self) -> usize {
        self.byte_len
    }

    /// Renders a fixed-length mask plus the character count.
    pub fn render(self) -> String {
        let width = self.char_count.clamp(4, 12);
        let mut out = String::with_capacity(width + 16);
        for _ in 0..width {
            out.push('\u{2022}');
        }
        out.push_str(" [");
        out.push_str(&self.char_count.to_string());
        out.push_str(" chars]");
        out
    }
}

impl fmt::Display for FindingPreview {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.render())
    }
}

/// An explainable detection result. `Finding` never stores raw secret text.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Finding {
    /// Detector family.
    pub kind: FindingKind,
    /// Assigned severity.
    pub severity: Severity,
    /// Location in the original input.
    pub span: Span,
    /// Signals that supported the detection.
    pub signals: Vec<Signal>,
    /// Size-only preview, safe to display.
    pub preview: FindingPreview,
}

impl Finding {
    /// Creates a finding from a candidate span without retaining raw text.
    pub fn new(kind: FindingKind, span: Span, signals: Vec<Signal>, raw: &str) -> Self {
        Self {
            kind,
            severity: kind.default_severity(),
            span,
            signals,
            preview: FindingPreview::new(raw),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{FindingKind, FindingPreview, Severity, Signal, Span};

    #[test]
    fn preview_never_contains_input() {
        let raw = "AKIAIOSFODNN7EXAMPLE";
        let preview = FindingPreview::new(raw);
        assert_eq!(preview.char_count(), raw.len());
        assert_eq!(preview.byte_len(), raw.len());
        assert!(!preview.render().contains("AKIA"));
    }

    #[test]
    fn spans_detect_overlap_and_containment() {
        let outer = Span::new(2, 10);
        let inner = Span::new(4, 6);
        let disjoint = Span::new(10, 12);
        assert!(outer.overlaps(inner));
        assert!(outer.contains(inner));
        assert!(!outer.overlaps(disjoint));
        assert!(Span::new(5, 5).is_empty());
    }

    #[test]
    fn severities_are_ordered() {
        assert!(Severity::Critical > Severity::High);
        assert!(Severity::High > Severity::Medium);
        assert!(Severity::Medium > Severity::Low);
        assert!(Severity::Low > Severity::Info);
    }

    #[test]
    fn labels_are_stable() {
        assert_eq!(FindingKind::AwsAccessKeyId.label(), "aws-access-key-id");
        assert_eq!(Signal::Entropy.label(), "entropy");
    }
}
