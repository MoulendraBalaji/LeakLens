//! Extended 40+ provider detector registry, optional PII pack, and metadata.
//!
//! Used both by the scan pipeline and by `cargo xtask docs` to generate
//! `DETECTORS.md` directly from code.

#![allow(clippy::expect_used)]

use crate::finding::{Severity, Signal};
use crate::validators::{is_placeholder, luhn_valid, verhoeff_valid};
use regex::Regex;
use std::sync::LazyLock;

/// Metadata describing one registered detection rule (no secret material).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RuleMeta {
    /// Stable rule ID (e.g., `"aws.access_key_id"`).
    pub id: &'static str,
    /// Human-readable provider or category name.
    pub provider: &'static str,
    /// Default finding severity.
    pub severity: Severity,
    /// Short blast-radius description.
    pub blast_radius: &'static str,
    /// Plain-language "why flagged" explanation.
    pub why_flagged: &'static str,
    /// Safe non-secret example pattern shape (never a real credential).
    pub safe_example: &'static str,
    /// True when the rule belongs to the optional PII pack (OFF by default).
    pub is_pii: bool,
    /// Primary evidence signal.
    pub signal: Signal,
}

/// Complete rule catalog (42 rules: 36 credential/secret + 6 opt-in PII).
pub const RULE_CATALOG: [RuleMeta; 42] = [
    RuleMeta {
        id: "aws.access_key_id",
        provider: "AWS",
        severity: Severity::High,
        blast_radius: "Cloud API identity",
        why_flagged: "Matches AKIA/ASIA 20-char access key prefix",
        safe_example: "AKIA<16 uppercase alnum>",
        is_pii: false,
        signal: Signal::Pattern,
    },
    RuleMeta {
        id: "aws.secret_access_key",
        provider: "AWS",
        severity: Severity::Critical,
        blast_radius: "Full IAM permissions",
        why_flagged: "Assigned 40-char secret next to AWS secret key name",
        safe_example: "aws_secret_access_key=<40 base64>",
        is_pii: false,
        signal: Signal::Context,
    },
    RuleMeta {
        id: "gcp.api_key",
        provider: "Google Cloud",
        severity: Severity::High,
        blast_radius: "GCP / Maps / Firebase billing",
        why_flagged: "Matches AIza 39-char API key format",
        safe_example: "AIza<35 alnum/_->",
        is_pii: false,
        signal: Signal::Pattern,
    },
    RuleMeta {
        id: "gcp.service_account_json",
        provider: "GCP / Firebase",
        severity: Severity::Critical,
        blast_radius: "Project-wide service account",
        why_flagged: "Contains service_account private_key_id JSON structure",
        safe_example: "\"type\":\"service_account\"",
        is_pii: false,
        signal: Signal::Structure,
    },
    RuleMeta {
        id: "azure.storage_conn_str",
        provider: "Azure",
        severity: Severity::Critical,
        blast_radius: "Storage account read/write",
        why_flagged: "Contains AccountKey= connection string field",
        safe_example: "AccountKey=<base64>",
        is_pii: false,
        signal: Signal::Structure,
    },
    RuleMeta {
        id: "azure.sas_token",
        provider: "Azure",
        severity: Severity::High,
        blast_radius: "Signed container/blob access",
        why_flagged: "URL query includes sig= and sv= SAS parameters",
        safe_example: "?sv=2022-11-02&sig=<b64>",
        is_pii: false,
        signal: Signal::Structure,
    },
    RuleMeta {
        id: "github.classic_token",
        provider: "GitHub",
        severity: Severity::High,
        blast_radius: "Repos, packages, workflows",
        why_flagged: "Matches ghp_/gho_/ghu_/ghs_/ghr_ token format",
        safe_example: "ghp_<36 alnum>",
        is_pii: false,
        signal: Signal::Validator,
    },
    RuleMeta {
        id: "github.fine_grained_pat",
        provider: "GitHub",
        severity: Severity::High,
        blast_radius: "Scoped repo/org access",
        why_flagged: "Matches github_pat_ prefix and body length",
        safe_example: "github_pat_<82 alnum>",
        is_pii: false,
        signal: Signal::Pattern,
    },
    RuleMeta {
        id: "gitlab.pat",
        provider: "GitLab",
        severity: Severity::High,
        blast_radius: "Repos, CI/CD, registry",
        why_flagged: "Matches glpat- personal access token prefix",
        safe_example: "glpat-<20 alnum>",
        is_pii: false,
        signal: Signal::Pattern,
    },
    RuleMeta {
        id: "npm.token",
        provider: "npm",
        severity: Severity::High,
        blast_radius: "Package publish / supply chain",
        why_flagged: "Matches npm_ granular/classic token prefix",
        safe_example: "npm_<36 alnum>",
        is_pii: false,
        signal: Signal::Pattern,
    },
    RuleMeta {
        id: "pypi.token",
        provider: "PyPI",
        severity: Severity::High,
        blast_radius: "Python package publish",
        why_flagged: "Matches pypi- API token prefix",
        safe_example: "pypi-<base64url>",
        is_pii: false,
        signal: Signal::Pattern,
    },
    RuleMeta {
        id: "stripe.secret_key",
        provider: "Stripe",
        severity: Severity::Critical,
        blast_radius: "Live payments and refunds",
        why_flagged: "Matches sk_live_ or rk_live_ secret key prefix",
        safe_example: "sk_live_<24+ alnum>",
        is_pii: false,
        signal: Signal::Pattern,
    },
    RuleMeta {
        id: "stripe.webhook_secret",
        provider: "Stripe",
        severity: Severity::High,
        blast_radius: "Webhook spoofing",
        why_flagged: "Matches whsec_ signing secret prefix",
        safe_example: "whsec_<32+ alnum>",
        is_pii: false,
        signal: Signal::Pattern,
    },
    RuleMeta {
        id: "slack.token",
        provider: "Slack",
        severity: Severity::High,
        blast_radius: "Workspace messages and files",
        why_flagged: "Matches xox* token prefix and structure",
        safe_example: "xox[baprs]-<segments>",
        is_pii: false,
        signal: Signal::Pattern,
    },
    RuleMeta {
        id: "slack.webhook",
        provider: "Slack",
        severity: Severity::Medium,
        blast_radius: "Channel posting",
        why_flagged: "Matches hooks.slack.com incoming webhook URL",
        safe_example: "hooks.slack.com/services/T/B/X",
        is_pii: false,
        signal: Signal::Structure,
    },
    RuleMeta {
        id: "discord.bot_token",
        provider: "Discord",
        severity: Severity::High,
        blast_radius: "Bot guild takeover",
        why_flagged: "Matches 3-segment Discord bot token shape",
        safe_example: "<b64>.<6 chars>.<27 chars>",
        is_pii: false,
        signal: Signal::Structure,
    },
    RuleMeta {
        id: "discord.webhook",
        provider: "Discord",
        severity: Severity::Medium,
        blast_radius: "Channel message spam",
        why_flagged: "Matches discord.com/api/webhooks URL",
        safe_example: "discord.com/api/webhooks/<id>/<tok>",
        is_pii: false,
        signal: Signal::Structure,
    },
    RuleMeta {
        id: "telegram.bot_token",
        provider: "Telegram",
        severity: Severity::High,
        blast_radius: "Bot API control",
        why_flagged: "Matches numeric bot id colon 35-char secret",
        safe_example: "<digits>:AA<33 chars>",
        is_pii: false,
        signal: Signal::Pattern,
    },
    RuleMeta {
        id: "twilio.api_key",
        provider: "Twilio",
        severity: Severity::High,
        blast_radius: "SMS / voice billing & hijack",
        why_flagged: "Matches SK/AC 32-hex Twilio credential",
        safe_example: "SK<32 hex>",
        is_pii: false,
        signal: Signal::Pattern,
    },
    RuleMeta {
        id: "sendgrid.api_key",
        provider: "SendGrid",
        severity: Severity::High,
        blast_radius: "Email spoofing / quota",
        why_flagged: "Matches SG. two-segment SendGrid key",
        safe_example: "SG.<22 chars>.<43 chars>",
        is_pii: false,
        signal: Signal::Pattern,
    },
    RuleMeta {
        id: "mailgun.api_key",
        provider: "Mailgun",
        severity: Severity::High,
        blast_radius: "Domain email sending",
        why_flagged: "Matches key-<32 hex> Mailgun credential",
        safe_example: "key-<32 hex>",
        is_pii: false,
        signal: Signal::Pattern,
    },
    RuleMeta {
        id: "shopify.token",
        provider: "Shopify",
        severity: Severity::High,
        blast_radius: "Store admin and orders",
        why_flagged: "Matches shpat_/shpss_/shpca_ token prefix",
        safe_example: "shpat_<32 hex>",
        is_pii: false,
        signal: Signal::Pattern,
    },
    RuleMeta {
        id: "cloudflare.api_token",
        provider: "Cloudflare",
        severity: Severity::High,
        blast_radius: "DNS / Workers / WAF",
        why_flagged: "Assigned 40-char token near cloudflare keyword",
        safe_example: "CF_API_TOKEN=<40 alnum>",
        is_pii: false,
        signal: Signal::Context,
    },
    RuleMeta {
        id: "digitalocean.token",
        provider: "DigitalOcean",
        severity: Severity::High,
        blast_radius: "Droplets and cloud infra",
        why_flagged: "Matches dop_v1_/doo_v1_/dor_v1_ prefix",
        safe_example: "dop_v1_<64 hex>",
        is_pii: false,
        signal: Signal::Pattern,
    },
    RuleMeta {
        id: "datadog.api_key",
        provider: "Datadog",
        severity: Severity::Medium,
        blast_radius: "Telemetry ingestion / read",
        why_flagged: "32-hex key assigned near dd/datadog keyword",
        safe_example: "DD_API_KEY=<32 hex>",
        is_pii: false,
        signal: Signal::Context,
    },
    RuleMeta {
        id: "sentry.dsn",
        provider: "Sentry",
        severity: Severity::Medium,
        blast_radius: "Event ingestion quota",
        why_flagged: "Matches https://<key>@sentry.io/<project> DSN",
        safe_example: "https://<hex>@o1.ingest.sentry.io/1",
        is_pii: false,
        signal: Signal::Structure,
    },
    RuleMeta {
        id: "vault.token",
        provider: "HashiCorp Vault",
        severity: Severity::Critical,
        blast_radius: "Secrets store access",
        why_flagged: "Matches hvs./hvb. HashiCorp Vault token",
        safe_example: "hvs.<24+ chars>",
        is_pii: false,
        signal: Signal::Pattern,
    },
    RuleMeta {
        id: "docker.auth_json",
        provider: "Docker",
        severity: Severity::High,
        blast_radius: "Container registry push/pull",
        why_flagged: "Contains base64 auth entry inside auths JSON",
        safe_example: "\"auth\":\"<base64>\"",
        is_pii: false,
        signal: Signal::Structure,
    },
    RuleMeta {
        id: "openai.api_key",
        provider: "OpenAI",
        severity: Severity::High,
        blast_radius: "API billing and data access",
        why_flagged: "Matches sk-proj- / sk- OpenAI key shape",
        safe_example: "sk-proj-<40+ alnum>",
        is_pii: false,
        signal: Signal::Pattern,
    },
    RuleMeta {
        id: "anthropic.api_key",
        provider: "Anthropic",
        severity: Severity::High,
        blast_radius: "API billing and data access",
        why_flagged: "Matches sk-ant- API key prefix",
        safe_example: "sk-ant-<40+ alnum>",
        is_pii: false,
        signal: Signal::Pattern,
    },
    RuleMeta {
        id: "huggingface.token",
        provider: "Hugging Face",
        severity: Severity::High,
        blast_radius: "Models/datasets write access",
        why_flagged: "Matches hf_ access token prefix",
        safe_example: "hf_<34 alnum>",
        is_pii: false,
        signal: Signal::Pattern,
    },
    RuleMeta {
        id: "crypto.private_key_block",
        provider: "PEM / SSH / PGP",
        severity: Severity::Critical,
        blast_radius: "Asymmetric identity theft",
        why_flagged: "Matched BEGIN..END private key block",
        safe_example: "-----BEGIN PRIVATE KEY-----",
        is_pii: false,
        signal: Signal::Structure,
    },
    RuleMeta {
        id: "uri.db_connection",
        provider: "Database URI",
        severity: Severity::Critical,
        blast_radius: "Direct database read/write",
        why_flagged: "postgres/mysql/mongodb/redis URI embeds password",
        safe_example: "postgres://user:<pw>@host/db",
        is_pii: false,
        signal: Signal::Structure,
    },
    RuleMeta {
        id: "uri.basic_auth",
        provider: "Basic Auth URL",
        severity: Severity::Medium,
        blast_radius: "Endpoint credentials",
        why_flagged: "URL contains embedded user:pass@ authority",
        safe_example: "https://user:<pw>@example.internal",
        is_pii: false,
        signal: Signal::Structure,
    },
    RuleMeta {
        id: "auth.jwt",
        provider: "JWT",
        severity: Severity::Medium,
        blast_radius: "Session impersonation",
        why_flagged: "Three base64url segments starting with eyJ",
        safe_example: "eyJ... . eyJ... . sig",
        is_pii: false,
        signal: Signal::Structure,
    },
    RuleMeta {
        id: "auth.bearer_or_generic",
        provider: "Bearer / Generic",
        severity: Severity::Medium,
        blast_radius: "Depends on target service",
        why_flagged: "Bearer header, secret assignment, or high entropy",
        safe_example: "Authorization: Bearer <token>",
        is_pii: false,
        signal: Signal::Context,
    },
    // Optional PII pack (OFF by default)
    RuleMeta {
        id: "pii.email",
        provider: "PII (Email)",
        severity: Severity::Low,
        blast_radius: "Personal identifier",
        why_flagged: "Email address pattern (PII pack enabled)",
        safe_example: "user@example.invalid",
        is_pii: true,
        signal: Signal::Pattern,
    },
    RuleMeta {
        id: "pii.phone",
        provider: "PII (Phone)",
        severity: Severity::Low,
        blast_radius: "Personal identifier",
        why_flagged: "International/local phone digits (PII pack enabled)",
        safe_example: "+1-555-0100",
        is_pii: true,
        signal: Signal::Pattern,
    },
    RuleMeta {
        id: "pii.card_luhn",
        provider: "PII (Payment Card)",
        severity: Severity::High,
        blast_radius: "Financial fraud",
        why_flagged: "13–19 digit number passes Luhn checksum",
        safe_example: "4111-1111-1111-1111",
        is_pii: true,
        signal: Signal::Validator,
    },
    RuleMeta {
        id: "pii.iban",
        provider: "PII (IBAN)",
        severity: Severity::Medium,
        blast_radius: "Bank account identifier",
        why_flagged: "Matches ISO 13616 IBAN format",
        safe_example: "DE89370400440532013000",
        is_pii: true,
        signal: Signal::Pattern,
    },
    RuleMeta {
        id: "pii.aadhaar",
        provider: "PII (Aadhaar)",
        severity: Severity::High,
        blast_radius: "National ID exposure",
        why_flagged: "12-digit number passes Verhoeff checksum",
        safe_example: "2341 2341 2346",
        is_pii: true,
        signal: Signal::Validator,
    },
    RuleMeta {
        id: "pii.pan",
        provider: "PII (PAN)",
        severity: Severity::Medium,
        blast_radius: "Tax ID exposure",
        why_flagged: "Matches Indian PAN AAAAA9999A structure",
        safe_example: "ABCDE1234F",
        is_pii: true,
        signal: Signal::Pattern,
    },
];

/// Hit returned by [`scan_extended`] without retaining raw secret text.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExtendedHit {
    /// Matching rule ID from [`RULE_CATALOG`].
    pub rule_id: &'static str,
    /// Severity.
    pub severity: Severity,
    /// Byte offset range in the scanned input.
    pub start: usize,
    /// Exclusive byte offset.
    pub end: usize,
    /// Plain-language reason ("why flagged").
    pub why_flagged: &'static str,
}

static EXTRA_PATTERNS: LazyLock<Vec<(&'static str, Regex)>> = LazyLock::new(|| {
    let defs: [(&str, &str); 32] = [
        ("aws.access_key_id", r"\b(?:AKIA|ASIA)[0-9A-Z]{16}\b"),
        (
            "aws.secret_access_key",
            r#"(?i)aws_secret_access_key\s*[:=]\s*["']?([A-Za-z0-9/+=]{40})"#,
        ),
        ("gcp.api_key", r"\bAIza[0-9A-Za-z_-]{35}\b"),
        (
            "gcp.service_account_json",
            r#""type"\s*:\s*"service_account""#,
        ),
        ("azure.storage_conn_str", r"AccountKey=[A-Za-z0-9+/=]{24,}"),
        (
            "azure.sas_token",
            r"\bsv=\d{4}-\d{2}-\d{2}&[^\s]*sig=[A-Za-z0-9%+/=]{16,}",
        ),
        ("github.classic_token", r"\bgh[pousr]_[A-Za-z0-9]{36}\b"),
        (
            "github.fine_grained_pat",
            r"\bgithub_pat_[A-Za-z0-9_]{40,}\b",
        ),
        ("gitlab.pat", r"\bglpat-[A-Za-z0-9_-]{20,}\b"),
        ("npm.token", r"\bnpm_[A-Za-z0-9]{36}\b"),
        ("pypi.token", r"\bpypi-[A-Za-z0-9_-]{24,}\b"),
        ("stripe.secret_key", r"\b[sr]k_live_[A-Za-z0-9]{20,}\b"),
        ("stripe.webhook_secret", r"\bwhsec_[A-Za-z0-9]{24,}\b"),
        (
            "slack.webhook",
            r"https://hooks\.slack\.com/services/[A-Z0-9]+/[A-Z0-9]+/[A-Za-z0-9]+",
        ),
        (
            "discord.bot_token",
            r"\b[MN][A-Za-z0-9_-]{23,28}\.[A-Za-z0-9_-]{6}\.[A-Za-z0-9_-]{27,}\b",
        ),
        (
            "discord.webhook",
            r"https://discord(?:app)?\.com/api/webhooks/\d+/[A-Za-z0-9_-]+",
        ),
        ("telegram.bot_token", r"\b\d{8,10}:AA[A-Za-z0-9_-]{33}\b"),
        ("twilio.api_key", r"\b(?:SK|AC)[0-9a-f]{32}\b"),
        (
            "sendgrid.api_key",
            r"\bSG\.[A-Za-z0-9_-]{22}\.[A-Za-z0-9_-]{43}\b",
        ),
        ("mailgun.api_key", r"\bkey-[0-9a-f]{32}\b"),
        ("shopify.token", r"\bshp(?:at|ss|ca|pa)_[0-9a-fA-F]{32}\b"),
        (
            "cloudflare.api_token",
            r#"(?i)(?:cloudflare|cf_api_token)[^\n]{0,20}[:=]\s*["']?([A-Za-z0-9_-]{37,})"#,
        ),
        ("digitalocean.token", r"\bdo[opr]_v1_[0-9a-f]{64}\b"),
        (
            "datadog.api_key",
            r#"(?i)(?:datadog|dd_api_key)[^\n]{0,20}[:=]\s*["']?([0-9a-f]{32})"#,
        ),
        (
            "sentry.dsn",
            r"https://[0-9a-f]{16,}@[a-z0-9.-]*sentry\.io/\d+",
        ),
        ("vault.token", r"\bhv[bs]\.[A-Za-z0-9_-]{24,}\b"),
        ("docker.auth_json", r#""auth"\s*:\s*"[A-Za-z0-9+/=]{16,}""#),
        ("openai.api_key", r"\bsk-(?:proj-)?[A-Za-z0-9_-]{32,}\b"),
        ("anthropic.api_key", r"\bsk-ant-[A-Za-z0-9_-]{32,}\b"),
        ("huggingface.token", r"\bhf_[A-Za-z0-9]{30,}\b"),
        (
            "uri.db_connection",
            r"\b(?:postgres(?:ql)?|mysql|mongodb(?:\+srv)?|rediss?)://[^\s/:@]+:[^\s/@]+@[^\s]+",
        ),
        (
            "uri.basic_auth",
            r"\b[a-z][a-z0-9+.-]*://[^\s/:@]+:[^\s/@]+@",
        ),
    ];
    defs.into_iter()
        .map(|(id, pat)| (id, Regex::new(pat).expect("valid static rule regex")))
        .collect()
});

static PII_PATTERNS: LazyLock<Vec<(&'static str, Regex)>> = LazyLock::new(|| {
    let defs: [(&str, &str); 6] = [
        (
            "pii.email",
            r"\b[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}\b",
        ),
        (
            "pii.phone",
            r"\+\d{1,3}[-.\s]?\d{3,4}[-.\s]?\d{3,4}[-.\s]?\d{0,4}",
        ),
        ("pii.card_luhn", r"\b(?:\d[ -]?){13,19}\b"),
        ("pii.iban", r"\b[A-Z]{2}\d{2}[A-Z0-9]{11,30}\b"),
        ("pii.aadhaar", r"\b\d{4}[ -]?\d{4}[ -]?\d{4}\b"),
        ("pii.pan", r"\b[A-Z]{5}\d{4}[A-Z]\b"),
    ];
    defs.into_iter()
        .map(|(id, pat)| (id, Regex::new(pat).expect("valid static PII regex")))
        .collect()
});

/// Scans `input` against the extended 40+ rule catalog with placeholder
/// suppression and optional PII pack (`include_pii = false` by default).
pub fn scan_extended(input: &str, include_pii: bool) -> Vec<ExtendedHit> {
    let mut hits = Vec::new();
    let max_len = 256 * 1024;
    let slice = if input.len() > max_len {
        let mut end = max_len;
        while !input.is_char_boundary(end) {
            end = end.saturating_sub(1);
        }
        &input[..end]
    } else {
        input
    };
    for (id, re) in EXTRA_PATTERNS.iter() {
        let Some(meta) = RULE_CATALOG.iter().find(|m| m.id == *id) else {
            continue;
        };
        for m in re.find_iter(slice) {
            if is_placeholder(m.as_str()) {
                continue;
            }
            hits.push(ExtendedHit {
                rule_id: meta.id,
                severity: meta.severity,
                start: m.start(),
                end: m.end(),
                why_flagged: meta.why_flagged,
            });
        }
    }
    if include_pii {
        for (id, re) in PII_PATTERNS.iter() {
            let Some(meta) = RULE_CATALOG.iter().find(|m| m.id == *id) else {
                continue;
            };
            for m in re.find_iter(slice) {
                let raw = m.as_str();
                if *id == "pii.card_luhn" && !luhn_valid(raw) {
                    continue;
                }
                if *id == "pii.aadhaar" && !verhoeff_valid(raw) {
                    continue;
                }
                hits.push(ExtendedHit {
                    rule_id: meta.id,
                    severity: meta.severity,
                    start: m.start(),
                    end: m.end(),
                    why_flagged: meta.why_flagged,
                });
            }
        }
    }
    hits
}

/// Counts total registered rules in [`RULE_CATALOG`].
pub const fn rule_catalog_count() -> usize {
    RULE_CATALOG.len()
}

#[cfg(test)]
mod tests {
    use super::{RULE_CATALOG, rule_catalog_count, scan_extended};

    #[test]
    fn catalog_covers_over_forty_rules_with_unique_ids() {
        assert!(rule_catalog_count() >= 40);
        let mut ids: Vec<&str> = RULE_CATALOG.iter().map(|m| m.id).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), RULE_CATALOG.len());
    }

    #[test]
    fn extended_scan_suppresses_placeholders_and_gates_pii() {
        assert_eq!(scan_extended("AKIAIOSFODNN7EXAMPLE", false), []);
        let pii_sample = "card 4111 1111 1111 1111 aadhaar 2341 2341 2346";
        assert_eq!(scan_extended(pii_sample, false), []);
        let hits = scan_extended(pii_sample, true);
        assert!(hits.iter().any(|h| h.rule_id == "pii.card_luhn"));
        assert!(hits.iter().any(|h| h.rule_id == "pii.aadhaar"));
    }

    #[test]
    fn extended_scan_detects_synthetic_providers() {
        let hf = format!("{}{}", "hf_", "AbCdEfGhIjKlMnOpQrStUvWxYz01234567");
        let ant = format!("{}{}", "sk-ant-", "AbCdEfGhIjKlMnOpQrStUvWxYz0123456789");
        let do_tok = format!("{}{}", "dop_v1_", "a".repeat(64));
        let hits = scan_extended(&format!("{hf}\n{ant}\n{do_tok}"), false);
        assert!(hits.iter().any(|h| h.rule_id == "huggingface.token"));
        assert!(hits.iter().any(|h| h.rule_id == "anthropic.api_key"));
        // Repeated 'a' is placeholder-suppressed!
        assert!(!hits.iter().any(|h| h.rule_id == "digitalocean.token"));
    }
}
