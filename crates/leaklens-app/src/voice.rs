//! Dry, quick, no-hype copy catalog for `LeakLens` / SQUINT.
//!
//! Banned words: "Oops", "Awesome", "AI-powered", "magic", "seamless".
//! No exclamation marks and no emoji.

/// Exposure score copy for a given 0–100 score.
pub const fn score_headline(score: u8) -> &'static str {
    match score {
        0 => "Nothing. Suspiciously clean.",
        1..=49 => "A few things. Fixable.",
        _ => "Ok that's a lot of keys.",
    }
}

/// Copy after sealing and completing Redaction Proof.
pub const AFTER_SEAL: &str = "Sealed. I checked twice.";
/// Copy when clipboard is empty.
pub const EMPTY_CLIPBOARD: &str = "Nothing to look at.";
/// Copy when OCR confidence is low.
pub const LOW_OCR_CONFIDENCE: &str = "Squinting. Not sure about these characters.";
/// Copy when camera permission is denied.
pub const PERMISSION_DENIED: &str = "No camera, no eyes. Your call.";
/// Copy on PROVE screen.
pub const PROVE_AIRPLANE: &str = "Flip airplane mode. I'll wait.";
/// Deferred Gate G1 status string (mandatory everywhere).
pub const GATE_G1_STATUS: &str = "DEFERRED – unmeasured on device";
/// Best-effort proof disclosure label.
pub const BEST_EFFORT_LABEL: &str = "best-effort";
/// Best-effort proof limitation copy.
pub const BEST_EFFORT_NOTE: &str =
    "Best-effort check: cannot prove absence of text the OCR cannot read.";
/// First-run interactive beat 1.
pub const FIRST_RUN_BEAT_1: &str = "I look.";
/// First-run interactive beat 2.
pub const FIRST_RUN_BEAT_2: &str = "I never tell.";
/// First-run interactive beat 3.
pub const FIRST_RUN_BEAT_3: &str = "Let's see what you're leaking.";
/// Honest beta disclaimer.
pub const BETA_OCR_NOTICE: &str = "OCR accuracy not yet validated on real-world photos.";

/// All canonical voice lines checked by automated copy-policy tests.
pub const ALL_LINES: &[&str] = &[
    score_headline(0),
    score_headline(20),
    score_headline(80),
    AFTER_SEAL,
    EMPTY_CLIPBOARD,
    LOW_OCR_CONFIDENCE,
    PERMISSION_DENIED,
    PROVE_AIRPLANE,
    GATE_G1_STATUS,
    BEST_EFFORT_LABEL,
    BEST_EFFORT_NOTE,
    FIRST_RUN_BEAT_1,
    FIRST_RUN_BEAT_2,
    FIRST_RUN_BEAT_3,
    BETA_OCR_NOTICE,
];

#[cfg(test)]
mod tests {
    use super::{ALL_LINES, score_headline};

    #[test]
    fn voice_lines_avoid_banned_words_exclamation_and_emoji() {
        let banned = ["oops", "awesome", "ai-powered", "magic", "seamless"];
        for line in ALL_LINES {
            let lower = line.to_ascii_lowercase();
            assert!(!line.contains('!'), "exclamation mark forbidden: {line}");
            for word in banned {
                assert!(!lower.contains(word), "banned word '{word}' in: {line}");
            }
            for ch in line.chars() {
                assert!(
                    (ch as u32) < 0x1F300,
                    "emoji forbidden in voice copy: {line}"
                );
            }
        }
    }

    #[test]
    fn score_voice_buckets_match_spec() {
        assert_eq!(score_headline(0), "Nothing. Suspiciously clean.");
        assert_eq!(score_headline(1), "A few things. Fixable.");
        assert_eq!(score_headline(49), "A few things. Fixable.");
        assert_eq!(score_headline(50), "Ok that's a lot of keys.");
        assert_eq!(score_headline(100), "Ok that's a lot of keys.");
    }
}
