//! Triage Deck state machine: one card at a time with swipe/button actions and Undo.

use crate::motion::HapticEvent;

/// Action applied to the active finding card.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TriageAction {
    /// Swipe right / Seal button: include in redaction.
    Seal,
    /// Swipe left / "It's fine" button: allowlist for this session.
    Allowlist,
    /// Swipe up / "Why flagged" button: open evidence sheet.
    Inspect,
    /// Swipe down / Skip button: leave undecided.
    Skip,
}

/// Summary card shown in the Triage Deck (never holds raw secret text).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TriageItem {
    /// Stable rule ID.
    pub rule_id: String,
    /// Severity label.
    pub severity: String,
    /// Plain-language explanation.
    pub why_flagged: String,
}

/// Deterministic state machine for the Triage Deck with single-step Undo.
#[derive(Debug, Clone, Default)]
pub struct TriageDeckState {
    items: Vec<TriageItem>,
    cursor: usize,
    decisions: Vec<(usize, TriageAction)>,
    /// True when the evidence sheet is open.
    pub evidence_open: bool,
}

impl TriageDeckState {
    /// Initializes a deck from masked finding cards.
    #[must_use]
    pub const fn new(items: Vec<TriageItem>) -> Self {
        Self {
            items,
            cursor: 0,
            decisions: Vec::new(),
            evidence_open: false,
        }
    }

    /// Currently active card, if any remain.
    #[must_use]
    pub fn current(&self) -> Option<&TriageItem> {
        self.items.get(self.cursor)
    }

    /// Number of cards processed so far.
    #[must_use]
    pub const fn processed(&self) -> usize {
        self.cursor
    }

    /// Total cards in the deck.
    #[must_use]
    pub fn total(&self) -> usize {
        self.items.len()
    }

    /// Applies a triage decision (swipe or accessible button equivalent).
    pub fn apply(&mut self, action: TriageAction) -> HapticEvent {
        if self.cursor >= self.items.len() {
            return HapticEvent::None;
        }
        if action == TriageAction::Inspect {
            self.evidence_open = !self.evidence_open;
            return HapticEvent::Tick;
        }
        self.evidence_open = false;
        self.decisions.push((self.cursor, action));
        self.cursor += 1;
        match action {
            TriageAction::Seal => HapticEvent::Thud,
            TriageAction::Allowlist | TriageAction::Skip | TriageAction::Inspect => {
                HapticEvent::Tick
            }
        }
    }

    /// Reverts the most recent decision (5-second Undo pill).
    pub fn undo(&mut self) -> HapticEvent {
        let Some((idx, _)) = self.decisions.pop() else {
            return HapticEvent::None;
        };
        self.cursor = idx;
        self.evidence_open = false;
        HapticEvent::SoftDouble
    }

    /// Count of cards marked for sealing.
    #[must_use]
    pub fn sealed_count(&self) -> usize {
        self.decisions
            .iter()
            .filter(|(_, a)| *a == TriageAction::Seal)
            .count()
    }
}

#[cfg(test)]
mod tests {
    use super::{TriageAction, TriageDeckState, TriageItem};
    use crate::motion::HapticEvent;

    #[test]
    fn triage_actions_and_undo_work_deterministically() {
        let mut deck = TriageDeckState::new(vec![
            TriageItem {
                rule_id: "aws.access_key_id".to_string(),
                severity: "HIGH".to_string(),
                why_flagged: "prefix match".to_string(),
            },
            TriageItem {
                rule_id: "auth.jwt".to_string(),
                severity: "MEDIUM".to_string(),
                why_flagged: "3-segment structure".to_string(),
            },
        ]);
        assert_eq!(deck.apply(TriageAction::Inspect), HapticEvent::Tick);
        assert!(deck.evidence_open);
        assert_eq!(deck.apply(TriageAction::Seal), HapticEvent::Thud);
        assert!(!deck.evidence_open);
        assert_eq!(deck.processed(), 1);
        assert_eq!(deck.sealed_count(), 1);
        assert_eq!(deck.undo(), HapticEvent::SoftDouble);
        assert_eq!(deck.processed(), 0);
        assert_eq!(deck.sealed_count(), 0);
    }
}
