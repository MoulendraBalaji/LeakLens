// The regex literals below are fixed constants checked by the corpus tests.
// Construction cannot fail at runtime unless the source literal is corrupted,
// so `expect` documents a build invariant rather than a recoverable error.
#![allow(clippy::expect_used)]

use crate::entropy::{HIGH_ENTROPY_THRESHOLD, shannon_entropy};
use crate::finding::{FindingKind, Signal, Span};
use regex::Regex;
use std::sync::LazyLock;

/// A detector proposal before severity and overlap resolution.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Candidate {
    /// Region proposed for redaction.
    pub span: Span,
    /// Supporting signals.
    pub signals: Vec<Signal>,
}

impl Candidate {
    fn new(span: Span, signals: &[Signal]) -> Self {
        Self {
            span,
            signals: signals.to_vec(),
        }
    }
}

/// A detector proposal attributed to a detector family.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Detection {
    /// Detector family.
    pub kind: FindingKind,
    /// Region proposed for redaction.
    pub span: Span,
    /// Supporting signals.
    pub signals: Vec<Signal>,
}

/// Pluggable detector contract used by the scan pipeline.
pub trait Detector: Send + Sync {
    /// Returns the detector family for its proposals.
    fn kind(&self) -> FindingKind;

    /// Proposes candidate regions in `input`.
    fn detect(&self, input: &str) -> Vec<Candidate>;
}

static AWS: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\b(?:AKIA|ASIA)[0-9A-Z]{16}\b").expect("valid AWS regex"));
static GITHUB: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\bgh[pousr]_[A-Za-z0-9]{36,}\b").expect("valid GitHub regex"));
static SLACK: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\bxox[baprs]-[A-Za-z0-9-]{10,}\b").expect("valid Slack regex"));
static GOOGLE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\bAIza[0-9A-Za-z_-]{35}\b").expect("valid Google regex"));
static PEM_BEGIN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"-----BEGIN ((?:RSA |EC |DSA |OPENSSH |ENCRYPTED )?)PRIVATE KEY-----")
        .expect("valid PEM begin regex")
});
static JWT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\beyJ[A-Za-z0-9_-]{5,}\.[A-Za-z0-9_-]{5,}\.[A-Za-z0-9_-]{5,}\b")
        .expect("valid JWT regex")
});
static BEARER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)\bbearer[ \t]+([A-Za-z0-9._~+/=-]{16,})").expect("valid bearer regex")
});
static BASIC_AUTH_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\b[a-z][a-z0-9+.-]*://[^\s/:@]+:[^\s/@]+@").expect("valid URL regex")
});
static GENERIC_CREDENTIAL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?i)\b(?:password|passwd|pwd|secret|api[_-]?key|access[_-]?token|token)\b[ \t]*[:=][ \t]*["']?([^\s"']{6,})"#,
    )
    .expect("valid credential regex")
});
static ENTITY_RUN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"[A-Za-z0-9+/=_-]{24,}").expect("valid entity regex"));

struct PatternDetector {
    kind: FindingKind,
    regex: &'static LazyLock<Regex>,
    signals: &'static [Signal],
}

impl Detector for PatternDetector {
    fn kind(&self) -> FindingKind {
        self.kind
    }

    fn detect(&self, input: &str) -> Vec<Candidate> {
        self.regex
            .find_iter(input)
            .map(|found| Candidate::new(Span::new(found.start(), found.end()), self.signals))
            .collect()
    }
}

struct CaptureDetector {
    kind: FindingKind,
    regex: &'static LazyLock<Regex>,
    signals: &'static [Signal],
}

impl Detector for CaptureDetector {
    fn kind(&self) -> FindingKind {
        self.kind
    }

    fn detect(&self, input: &str) -> Vec<Candidate> {
        self.regex
            .captures_iter(input)
            .filter_map(|captures| captures.get(1))
            .map(|value| Candidate::new(Span::new(value.start(), value.end()), self.signals))
            .collect()
    }
}

struct PrivateKeyDetector;

impl Detector for PrivateKeyDetector {
    fn kind(&self) -> FindingKind {
        FindingKind::PrivateKeyBlock
    }

    fn detect(&self, input: &str) -> Vec<Candidate> {
        let mut candidates = Vec::new();
        for begin in PEM_BEGIN.find_iter(input) {
            let label = begin
                .as_str()
                .strip_prefix("-----BEGIN ")
                .and_then(|rest| rest.strip_suffix("PRIVATE KEY-----"));
            let Some(label) = label else {
                continue;
            };
            let tail = &input[begin.end()..];
            let end_marker = format!("-----END {label}PRIVATE KEY-----");
            let Some(relative_end) = tail.find(&end_marker) else {
                continue;
            };
            let end = begin.end() + relative_end + end_marker.len();
            candidates.push(Candidate::new(
                Span::new(begin.start(), end),
                &[Signal::Structure],
            ));
        }
        candidates
    }
}

struct HighEntropyDetector;

impl Detector for HighEntropyDetector {
    fn kind(&self) -> FindingKind {
        FindingKind::HighEntropyToken
    }

    fn detect(&self, input: &str) -> Vec<Candidate> {
        ENTITY_RUN
            .find_iter(input)
            .filter(|found| shannon_entropy(found.as_str()) >= HIGH_ENTROPY_THRESHOLD)
            .map(|found| Candidate::new(Span::new(found.start(), found.end()), &[Signal::Entropy]))
            .collect()
    }
}

static SIGNALS_AWS: &[Signal] = &[Signal::Pattern, Signal::Validator];
static SIGNALS_VENDOR: &[Signal] = &[Signal::Pattern, Signal::Validator];
static SIGNALS_STRUCTURE: &[Signal] = &[Signal::Pattern, Signal::Structure];
static SIGNALS_CONTEXT: &[Signal] = &[Signal::Pattern, Signal::Context];
static DETECTORS: LazyLock<Vec<Box<dyn Detector>>> = LazyLock::new(|| {
    vec![
        Box::new(PatternDetector {
            kind: FindingKind::AwsAccessKeyId,
            regex: &AWS,
            signals: SIGNALS_AWS,
        }),
        Box::new(PatternDetector {
            kind: FindingKind::GithubToken,
            regex: &GITHUB,
            signals: SIGNALS_VENDOR,
        }),
        Box::new(PatternDetector {
            kind: FindingKind::SlackToken,
            regex: &SLACK,
            signals: SIGNALS_VENDOR,
        }),
        Box::new(PatternDetector {
            kind: FindingKind::GoogleApiKey,
            regex: &GOOGLE,
            signals: SIGNALS_VENDOR,
        }),
        Box::new(PrivateKeyDetector),
        Box::new(PatternDetector {
            kind: FindingKind::Jwt,
            regex: &JWT,
            signals: SIGNALS_STRUCTURE,
        }),
        Box::new(CaptureDetector {
            kind: FindingKind::BearerToken,
            regex: &BEARER,
            signals: SIGNALS_CONTEXT,
        }),
        Box::new(PatternDetector {
            kind: FindingKind::BasicAuthUrl,
            regex: &BASIC_AUTH_URL,
            signals: SIGNALS_STRUCTURE,
        }),
        Box::new(CaptureDetector {
            kind: FindingKind::GenericCredential,
            regex: &GENERIC_CREDENTIAL,
            signals: SIGNALS_CONTEXT,
        }),
        Box::new(HighEntropyDetector),
    ]
});

/// Runs every registered detector over `input`.
pub fn detect_all(input: &str) -> Vec<Detection> {
    DETECTORS
        .iter()
        .flat_map(|detector| {
            let kind = detector.kind();
            detector
                .detect(input)
                .into_iter()
                .map(move |candidate| Detection {
                    kind,
                    span: candidate.span,
                    signals: candidate.signals,
                })
        })
        .collect()
}

/// Returns the number of registered detectors.
pub fn detector_count() -> usize {
    DETECTORS.len()
}

#[cfg(test)]
mod tests {
    use super::{detect_all, detector_count};
    use crate::finding::FindingKind;

    #[test]
    fn all_detectors_are_registered() {
        assert_eq!(detector_count(), 10);
    }

    #[test]
    fn aws_key_is_detected() {
        let found = detect_all("key=AKIAIOSFODNN7EXAMPLE end");
        assert!(
            found
                .iter()
                .any(|entry| entry.kind == FindingKind::AwsAccessKeyId)
        );
    }

    #[test]
    fn pem_block_requires_a_matching_end_marker() {
        let complete = "-----BEGIN PRIVATE KEY-----\nQUJD\n-----END PRIVATE KEY-----";
        let truncated = "-----BEGIN PRIVATE KEY-----\nQUJD";
        assert!(
            detect_all(complete)
                .iter()
                .any(|entry| entry.kind == FindingKind::PrivateKeyBlock)
        );
        assert!(
            !detect_all(truncated)
                .iter()
                .any(|entry| entry.kind == FindingKind::PrivateKeyBlock)
        );
    }
}
