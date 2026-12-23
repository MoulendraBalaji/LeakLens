//! Motion tokens, `SQUINT` Eye states, `Presence` state machine, and `LensRing`.

use crate::theme::Pillar;

/// Squint mascot states driven purely by CSS `transform` and `opacity`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum EyeState {
    /// Slow random blink every 4–7 seconds.
    #[default]
    Idle,
    /// Pupil follows pointer/touch point, clamped and eased.
    Curious,
    /// Finding detected.
    Squint,
    /// High score: eye widens with 2 px micro-shake.
    Alarmed,
    /// Redaction bar slams across with overshoot, then blinks.
    SealSlam,
    /// After best-effort proof succeeds.
    Proud,
    /// Burn finished or app backgrounded.
    Asleep,
}

impl EyeState {
    /// All states shown in the component gallery.
    pub const ALL: [Self; 7] = [
        Self::Idle,
        Self::Curious,
        Self::Squint,
        Self::Alarmed,
        Self::SealSlam,
        Self::Proud,
        Self::Asleep,
    ];

    /// HTML `data-state` attribute value.
    pub const fn as_attr(self) -> &'static str {
        match self {
            Self::Idle => "idle",
            Self::Curious => "curious",
            Self::Squint => "squint",
            Self::Alarmed => "alarmed",
            Self::SealSlam => "seal-slam",
            Self::Proud => "proud",
            Self::Asleep => "asleep",
        }
    }

    /// Concise screen-reader description.
    pub const fn description(self) -> &'static str {
        match self {
            Self::Idle => "Squint eye idle",
            Self::Curious => "Squint eye watching pointer",
            Self::Squint => "Squint eye narrowing on finding",
            Self::Alarmed => "Squint eye alarmed by high exposure",
            Self::SealSlam => "Squint eye stamping redaction bar",
            Self::Proud => "Squint eye satisfied after check",
            Self::Asleep => "Squint eye asleep",
        }
    }
}

/// Platform haptic event mapped from the motion registry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum HapticEvent {
    /// No haptic feedback.
    #[default]
    None,
    /// Crisp detent tick (ring rotation, toggle snap).
    Tick,
    /// Stamp thud (seal bar slam).
    Thud,
    /// Tiny printer rattle (receipt print).
    Rattle,
    /// Soft double tap (undo).
    SoftDouble,
}

/// App routes; IDs match `motion.toml` 1:1.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Route {
    /// Cold-start blink & wordmark wipe (<= 900 ms, skippable).
    Boot,
    /// Three-beat first-run onboarding.
    FirstRun,
    /// MEASURE Home.
    #[default]
    Measure,
    /// Live Lens camera view with corner brackets and stickers.
    LiveLens,
    /// One-card-at-a-time findings triage deck.
    Triage,
    /// SEAL redaction canvas.
    Seal,
    /// Printable Redaction Receipt.
    Receipt,
    /// PROVE screen with Device Check and deferred G1 notice.
    Prove,
    /// Fingerprint Vault registration and list.
    Vault,
    /// Pull-down service panel settings.
    Settings,
    /// Dev-only component and Squint state gallery.
    Gallery,
}

impl Route {
    /// Every route that must have a matching entry in `motion.toml`.
    pub const ALL: [Self; 11] = [
        Self::Boot,
        Self::FirstRun,
        Self::Measure,
        Self::LiveLens,
        Self::Triage,
        Self::Seal,
        Self::Receipt,
        Self::Prove,
        Self::Vault,
        Self::Settings,
        Self::Gallery,
    ];

    /// Stable route ID matching `motion.toml`.
    pub const fn id(self) -> &'static str {
        match self {
            Self::Boot => "boot",
            Self::FirstRun => "first-run",
            Self::Measure => "measure",
            Self::LiveLens => "live-lens",
            Self::Triage => "triage",
            Self::Seal => "seal",
            Self::Receipt => "receipt",
            Self::Prove => "prove",
            Self::Vault => "vault",
            Self::Settings => "settings",
            Self::Gallery => "gallery",
        }
    }

    /// Owning pillar color field for this route.
    pub const fn pillar(self) -> Pillar {
        match self {
            Self::Seal | Self::Receipt => Pillar::Seal,
            Self::Prove => Pillar::Prove,
            Self::Boot
            | Self::FirstRun
            | Self::Measure
            | Self::LiveLens
            | Self::Triage
            | Self::Vault
            | Self::Settings
            | Self::Gallery => Pillar::Measure,
        }
    }
}

/// Lifecycle phase for interruptible enter/exit animations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PresencePhase {
    /// Enter transition running.
    Entering,
    /// Settled and interactive.
    Active,
    /// Exit transition running; outgoing view stays mounted.
    Exiting,
    /// Safe to unmount.
    Unmounted,
}

/// Interruptible route presence state machine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Presence {
    /// Active or incoming route.
    pub current: Route,
    /// Outgoing route kept mounted while `phase == Exiting`.
    pub outgoing: Option<Route>,
    /// Current animation phase.
    pub phase: PresencePhase,
    /// Duration of the active enter/exit transition in milliseconds.
    pub duration_ms: u16,
    /// Whether reduced motion skips animated holding.
    pub reduced_motion: bool,
}

impl Presence {
    /// Starts on `route` in the `Active` phase.
    pub const fn new(route: Route, reduced_motion: bool) -> Self {
        Self {
            current: route,
            outgoing: None,
            phase: PresencePhase::Active,
            duration_ms: 0,
            reduced_motion,
        }
    }

    /// Requests navigation to `next`. Can interrupt an in-flight transition.
    pub const fn navigate(&mut self, next: Route, enter_ms: u16) -> HapticEvent {
        if matches!(self.current, r if r as u8 == next as u8)
            && matches!(self.phase, PresencePhase::Active | PresencePhase::Entering)
        {
            return HapticEvent::None;
        }
        self.outgoing = Some(self.current);
        self.current = next;
        if self.reduced_motion {
            self.phase = PresencePhase::Active;
            self.outgoing = None;
            self.duration_ms = 90;
        } else {
            self.phase = PresencePhase::Exiting;
            // Exits run ~70% of enter duration per motion spec.
            self.duration_ms = enter_ms.saturating_mul(7) / 10;
        }
        match next {
            Route::Seal => HapticEvent::Thud,
            Route::Receipt => HapticEvent::Rattle,
            Route::Triage => HapticEvent::SoftDouble,
            Route::Boot | Route::Gallery => HapticEvent::None,
            _ => HapticEvent::Tick,
        }
    }

    /// Advances after exit completes, entering the new route.
    pub const fn on_exit_complete(&mut self, enter_ms: u16) {
        if matches!(self.phase, PresencePhase::Exiting) {
            self.outgoing = None;
            self.phase = PresencePhase::Entering;
            self.duration_ms = enter_ms;
        }
    }

    /// Marks the active route settled.
    pub const fn on_enter_complete(&mut self) {
        if matches!(self.phase, PresencePhase::Entering) {
            self.phase = PresencePhase::Active;
            self.duration_ms = 0;
        }
    }

    /// Explicitly marks the view unmounted (e.g., burn/close).
    pub const fn unmount(&mut self) {
        self.outgoing = None;
        self.phase = PresencePhase::Unmounted;
        self.duration_ms = 0;
    }
}

/// Three-detent Lens Ring navigation state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct LensRingState {
    /// Currently selected pillar detent.
    pub selected: Pillar,
    /// Rotation angle in degrees for transform-only CSS rendering.
    pub angle_deg: i16,
}

impl LensRingState {
    /// Snaps directly to `pillar`, returning a detent tick if changed.
    pub const fn select(&mut self, pillar: Pillar) -> HapticEvent {
        let changed = self.selected as u8 != pillar as u8;
        self.selected = pillar;
        self.angle_deg = match pillar {
            Pillar::Measure => -35,
            Pillar::Seal => 0,
            Pillar::Prove => 35,
        };
        if changed {
            HapticEvent::Tick
        } else {
            HapticEvent::None
        }
    }

    /// Rotates clockwise to the next detent (arrow-right / swipe).
    pub const fn rotate_next(&mut self) -> HapticEvent {
        let next = match self.selected {
            Pillar::Measure => Pillar::Seal,
            Pillar::Seal | Pillar::Prove => Pillar::Prove,
        };
        self.select(next)
    }

    /// Rotates counter-clockwise to the previous detent (arrow-left / swipe).
    pub const fn rotate_prev(&mut self) -> HapticEvent {
        let prev = match self.selected {
            Pillar::Measure | Pillar::Seal => Pillar::Measure,
            Pillar::Prove => Pillar::Seal,
        };
        self.select(prev)
    }

    /// Accessible `aria-valuetext` description for the radio group.
    pub const fn aria_valuetext(self) -> &'static str {
        match self.selected {
            Pillar::Measure => "Measure pillar selected",
            Pillar::Seal => "Seal pillar selected",
            Pillar::Prove => "Prove pillar selected",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{EyeState, HapticEvent, LensRingState, Presence, PresencePhase, Route};
    use crate::theme::Pillar;

    #[test]
    fn presence_supports_exit_hold_and_mid_flight_interrupt() {
        let mut p = Presence::new(Route::Measure, false);
        assert_eq!(p.phase, PresencePhase::Active);
        assert_eq!(p.navigate(Route::Seal, 420), HapticEvent::Thud);
        assert_eq!(p.phase, PresencePhase::Exiting);
        assert_eq!(p.outgoing, Some(Route::Measure));
        assert_eq!(p.duration_ms, 294);
        // Interrupt mid-flight to Prove.
        assert_eq!(p.navigate(Route::Prove, 420), HapticEvent::Tick);
        assert_eq!(p.current, Route::Prove);
        p.on_exit_complete(420);
        assert_eq!(p.phase, PresencePhase::Entering);
        assert_eq!(p.outgoing, None);
        p.on_enter_complete();
        assert_eq!(p.phase, PresencePhase::Active);
    }

    #[test]
    fn presence_reduced_motion_skips_exit_hold() {
        let mut p = Presence::new(Route::Measure, true);
        let _ = p.navigate(Route::Prove, 420);
        assert_eq!(p.phase, PresencePhase::Active);
        assert_eq!(p.outgoing, None);
        assert_eq!(p.duration_ms, 90);
    }

    #[test]
    fn lens_ring_detents_and_haptics() {
        let mut ring = LensRingState::default();
        assert_eq!(ring.selected, Pillar::Measure);
        assert_eq!(ring.rotate_prev(), HapticEvent::None);
        assert_eq!(ring.rotate_next(), HapticEvent::Tick);
        assert_eq!(ring.selected, Pillar::Seal);
        assert_eq!(ring.angle_deg, 0);
        assert_eq!(ring.rotate_next(), HapticEvent::Tick);
        assert_eq!(ring.selected, Pillar::Prove);
        assert_eq!(ring.angle_deg, 35);
    }

    #[test]
    fn all_eye_states_have_unique_attrs() {
        let attrs: Vec<&str> = EyeState::ALL.iter().map(|s| s.as_attr()).collect();
        let mut dedup = attrs.clone();
        dedup.sort_unstable();
        dedup.dedup();
        assert_eq!(attrs.len(), dedup.len());
    }
}
