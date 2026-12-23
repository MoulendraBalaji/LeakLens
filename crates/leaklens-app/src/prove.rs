//! PROVE diagnostics and offline helper modules.
//!
//! Includes Device Check evaluation, Airplane-Mode Challenge helpers, offline
//! rotation runbooks, and opt-in masked-only scan history (OFF by default).

/// Counts-only local report produced by the ~2-minute in-app Device Check.
#[derive(Debug, Clone, PartialEq)]
pub struct DeviceCheckReport {
    /// Preview frames per second (p50).
    pub preview_fps_p50: f32,
    /// Preview frames per second (p95).
    pub preview_fps_p95: f32,
    /// Share of animation frames exceeding 20 ms (`0.0..=100.0`).
    pub jank_over_20ms_pct: f32,
    /// OCR latency p50 in ms.
    pub ocr_latency_p50_ms: f32,
    /// OCR latency p95 in ms.
    pub ocr_latency_p95_ms: f32,
    /// True if thermal throttling collapsed preview below 20 fps p95.
    pub thermal_collapse: bool,
}

impl DeviceCheckReport {
    /// Evaluates whether a real-device run meets the proposed Gate G1 bar.
    #[must_use]
    pub fn meets_g1_bar(&self) -> bool {
        self.preview_fps_p50 >= 24.0
            && self.preview_fps_p95 >= 20.0
            && self.jank_over_20ms_pct <= 2.0
            && self.ocr_latency_p95_ms <= 700.0
            && !self.thermal_collapse
    }
}

/// Offline rotation runbook entry (never auto-opens URLs).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Runbook {
    /// Matching rule ID.
    pub rule_id: &'static str,
    /// Provider name.
    pub provider: &'static str,
    /// Offline checklist steps.
    pub steps: &'static [&'static str],
}

/// Embedded offline revoke/rotate runbooks.
pub const RUNBOOKS: [Runbook; 5] = [
    Runbook {
        rule_id: "aws.access_key_id",
        provider: "AWS IAM",
        steps: &[
            "Disable the exposed access key in IAM.",
            "Audit CloudTrail for unexpected API calls.",
            "Create a replacement key or switch to short-lived SSO/IAM roles.",
            "Delete the compromised key once traffic stops.",
        ],
    },
    Runbook {
        rule_id: "github.classic_token",
        provider: "GitHub",
        steps: &[
            "Revoke the token under Settings -> Developer settings.",
            "Review token audit log activity.",
            "Issue a fine-grained token with minimal repo scopes.",
        ],
    },
    Runbook {
        rule_id: "stripe.secret_key",
        provider: "Stripe",
        steps: &[
            "Roll the secret key in the Stripe Dashboard with immediate expiry if leaked publicly.",
            "Check recent API logs for unauthorized charges or refunds.",
        ],
    },
    Runbook {
        rule_id: "slack.token",
        provider: "Slack",
        steps: &[
            "Revoke the bot/user token from your Slack App OAuth settings.",
            "Reinstall only with minimum required scopes.",
        ],
    },
    Runbook {
        rule_id: "crypto.private_key_block",
        provider: "SSH / TLS / PGP",
        steps: &[
            "Remove the public key from authorized_keys / trust stores.",
            "Generate a fresh key pair locally.",
            "Rotate certificates signed or authenticated by the exposed key.",
        ],
    },
];

/// Opt-in, masked-only scan history entry (OFF by default; never stores raw text).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MaskedHistoryEntry {
    /// Unix timestamp in seconds.
    pub created_at_s: u64,
    /// Exposure score (`0..=100`).
    pub score: u8,
    /// Matched rule IDs only.
    pub rule_ids: Vec<String>,
}

/// Local masked-only history store with explicit opt-in, auto-expiry, and wipe.
#[derive(Debug, Clone, Default)]
pub struct MaskedHistoryStore {
    /// Explicitly disabled by default.
    pub enabled: bool,
    /// Maximum age in seconds before entries auto-expire.
    pub ttl_seconds: u64,
    entries: Vec<MaskedHistoryEntry>,
}

impl MaskedHistoryStore {
    /// Creates a disabled-by-default history store with a 7-day TTL.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            enabled: false,
            ttl_seconds: 7 * 24 * 60 * 60,
            entries: Vec::new(),
        }
    }

    /// Records an entry only if the user opted in.
    pub fn record(&mut self, entry: MaskedHistoryEntry, now_s: u64) {
        if !self.enabled {
            return;
        }
        self.prune(now_s);
        self.entries.push(entry);
    }

    /// Removes entries older than `ttl_seconds`.
    pub fn prune(&mut self, now_s: u64) {
        let ttl = self.ttl_seconds;
        self.entries
            .retain(|e| now_s.saturating_sub(e.created_at_s) <= ttl);
    }

    /// One-tap wipe clearing all history entries.
    pub fn wipe(&mut self) {
        self.entries.clear();
    }

    /// Current entry count.
    #[must_use]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Returns `true` when empty.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::{DeviceCheckReport, MaskedHistoryEntry, MaskedHistoryStore, RUNBOOKS};

    #[test]
    fn device_check_evaluates_g1_bar_strictly() {
        let good = DeviceCheckReport {
            preview_fps_p50: 30.0,
            preview_fps_p95: 24.0,
            jank_over_20ms_pct: 1.2,
            ocr_latency_p50_ms: 280.0,
            ocr_latency_p95_ms: 520.0,
            thermal_collapse: false,
        };
        assert!(good.meets_g1_bar());
        let bad = DeviceCheckReport {
            ocr_latency_p95_ms: 850.0,
            ..good
        };
        assert!(!bad.meets_g1_bar());
    }

    #[test]
    fn history_is_off_by_default_expires_and_wipes() {
        let mut h = MaskedHistoryStore::new();
        assert!(!h.enabled);
        h.record(
            MaskedHistoryEntry {
                created_at_s: 100,
                score: 42,
                rule_ids: vec!["aws.access_key_id".to_string()],
            },
            100,
        );
        assert!(h.is_empty());

        h.enabled = true;
        h.ttl_seconds = 60;
        h.record(
            MaskedHistoryEntry {
                created_at_s: 100,
                score: 42,
                rule_ids: vec!["aws.access_key_id".to_string()],
            },
            100,
        );
        assert_eq!(h.len(), 1);
        h.prune(200);
        assert!(h.is_empty());

        h.record(
            MaskedHistoryEntry {
                created_at_s: 200,
                score: 10,
                rule_ids: Vec::new(),
            },
            200,
        );
        h.wipe();
        assert!(h.is_empty());
        assert_ne!(RUNBOOKS.as_slice(), []);
    }
}
