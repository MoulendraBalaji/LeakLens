//! Pure-Rust Rotary Dial state machine and geometry (Stage 13).
//!
//! Replaces the bottom Lens Ring and Home pill row with a floating 64 px hub
//! that expands into a 300 px 10-hole rotary disc with a fixed finger-stop at
//! lower right (`315°`), `30°` haptic pitch ticks, `80%` commit threshold,
//! CCW rubber-banding, multi-touch ignore, pointer-cancel, and tap shortcuts.

/// Diameter of the expanded rotary disc in logical pixels.
pub const DIAL_DIAMETER_PX: f32 = 300.0;
/// Radius from disc center to the center of each finger hole.
pub const HOLE_RING_RADIUS_PX: f32 = 104.0;
/// Radius of each finger hole hit zone (generous `>= 24px` radius = `48dp` target).
pub const HOLE_HIT_RADIUS_PX: f32 = 26.0;
/// Fixed finger-stop angle measured clockwise from 12 o'clock (lower-right).
pub const STOP_ANGLE_DEG: f32 = 315.0;
/// Pitch spacing between adjacent holes / haptic ticks.
pub const PITCH_DEG: f32 = 30.0;
/// Minimum fraction of `needed_angle_deg` required to commit on release.
pub const COMMIT_THRESHOLD: f32 = 0.80;
/// Maximum CCW rubber-band travel in degrees (always negative/zero).
pub const CCW_RUBBER_MAX_DEG: f32 = -12.0;

/// Actions mapped to the 10 rotary dial holes (`1..=9, 0`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DialAction {
    /// 1 — Focus editor / run scan.
    Look,
    /// 2 — Explicit clipboard paste into editor.
    Paste,
    /// 3 — Open Camera2 / AVFoundation Live Lens.
    Camera,
    /// 4 — Open system photo gallery picker.
    Gallery,
    /// 5 — Open document file picker.
    File,
    /// 6 — Scan unified git diff.
    Diff,
    /// 7 — Navigate to SEAL pillar.
    Seal,
    /// 8 — Navigate to Fingerprint Vault.
    Vault,
    /// 9 — Navigate to PROVE pillar.
    Prove,
    /// 0 — Open Settings sheet.
    Settings,
}

impl DialAction {
    /// All 10 dial holes in clockwise arc order (`1..=9, 0`).
    pub const ALL: [Self; 10] = [
        Self::Look,
        Self::Paste,
        Self::Camera,
        Self::Gallery,
        Self::File,
        Self::Diff,
        Self::Seal,
        Self::Vault,
        Self::Prove,
        Self::Settings,
    ];

    /// Stable action identifier (matches `actions.toml`).
    pub const fn id(self) -> &'static str {
        match self {
            Self::Look => "look",
            Self::Paste => "paste",
            Self::Camera => "camera",
            Self::Gallery => "gallery",
            Self::File => "file",
            Self::Diff => "diff",
            Self::Seal => "seal",
            Self::Vault => "vault",
            Self::Prove => "prove",
            Self::Settings => "settings",
        }
    }

    /// Digit engraved on the finger hole.
    pub const fn digit(self) -> char {
        match self {
            Self::Look => '1',
            Self::Paste => '2',
            Self::Camera => '3',
            Self::Gallery => '4',
            Self::File => '5',
            Self::Diff => '6',
            Self::Seal => '7',
            Self::Vault => '8',
            Self::Prove => '9',
            Self::Settings => '0',
        }
    }

    /// Concise engraved uppercase label.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Look => "LOOK",
            Self::Paste => "PASTE",
            Self::Camera => "CAMERA",
            Self::Gallery => "GALLERY",
            Self::File => "FILE",
            Self::Diff => "DIFF",
            Self::Seal => "SEAL",
            Self::Vault => "VAULT",
            Self::Prove => "PROVE",
            Self::Settings => "SETTINGS",
        }
    }

    /// Accessible TalkBack/VoiceOver description.
    pub const fn a11y_label(self) -> &'static str {
        match self {
            Self::Look => "Look: scan text in editor",
            Self::Paste => "Paste: read clipboard into editor",
            Self::Camera => "Camera: scan with live camera",
            Self::Gallery => "Gallery: import photo from gallery",
            Self::File => "File: scan a local text file",
            Self::Diff => "Diff: scan a git diff",
            Self::Seal => "Seal: redact secrets and export",
            Self::Vault => "Vault: register secret fingerprints",
            Self::Prove => "Prove: offline check and Device Check",
            Self::Settings => "Settings: theme, motion, and privacy",
        }
    }

    /// Index `0..=9` along the dial arc.
    pub const fn index(self) -> usize {
        match self {
            Self::Look => 0,
            Self::Paste => 1,
            Self::Camera => 2,
            Self::Gallery => 3,
            Self::File => 4,
            Self::Diff => 5,
            Self::Seal => 6,
            Self::Vault => 7,
            Self::Prove => 8,
            Self::Settings => 9,
        }
    }

    /// Rest angle in degrees clockwise from 12 o'clock (spaced `30°` from `15°..=285°`).
    #[allow(clippy::cast_precision_loss)]
    pub const fn hole_angle_deg(self) -> f32 {
        15.0 + (self.index() as f32) * PITCH_DEG
    }

    /// Clockwise travel needed to bring this hole to the fixed finger-stop (`315°`).
    pub const fn needed_angle_deg(self) -> f32 {
        STOP_ANGLE_DEG - self.hole_angle_deg()
    }
}

/// Complete lifecycle phase of the Rotary Dial.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DialPhase {
    /// Floating 64 px hub docked at edge.
    Collapsed,
    /// Expanding out of the hub.
    Expanding,
    /// Open and ready for tap or rotary drag.
    Open,
    /// Finger down on a specific hole before drag exceeds threshold.
    Armed(DialAction),
    /// Actively rotating clockwise/rubber-banding CCW with pointer tracking.
    Dragging {
        /// Hole armed at drag start.
        action: DialAction,
        /// Clamped current rotation angle in degrees.
        angle_deg: f32,
        /// Smoothed angular velocity (deg/sec).
        velocity_deg_s: f32,
    },
    /// Springing back CCW after release.
    Returning {
        /// Hole that was released.
        action: DialAction,
        /// True when release crossed `>= 80%` commit threshold.
        committed: bool,
    },
    /// Committed action emitted when return settles (`<= 450 ms`).
    Fired(DialAction),
    /// Shrinking back into the 64 px hub.
    Collapsing,
}

/// Deterministic Rotary Dial state machine (multi-touch safe).
#[derive(Debug, Clone)]
pub struct DialStateMachine {
    phase: DialPhase,
    active_pointer: Option<i32>,
    start_angle_deg: f32,
    last_angle_deg: f32,
    current_rotation_deg: f32,
    reduced_motion: bool,
}

impl Default for DialStateMachine {
    fn default() -> Self {
        Self::new(false)
    }
}

impl DialStateMachine {
    /// Creates a new collapsed dial state machine.
    pub const fn new(reduced_motion: bool) -> Self {
        Self {
            phase: DialPhase::Collapsed,
            active_pointer: None,
            start_angle_deg: 0.0,
            last_angle_deg: 0.0,
            current_rotation_deg: 0.0,
            reduced_motion,
        }
    }

    /// Current phase.
    pub const fn phase(&self) -> DialPhase {
        self.phase
    }

    /// Current disc rotation angle in degrees.
    pub const fn rotation_deg(&self) -> f32 {
        self.current_rotation_deg
    }

    /// Toggles reduced-motion mode (tap-only buttons without rotation).
    pub const fn set_reduced_motion(&mut self, reduced: bool) {
        self.reduced_motion = reduced;
    }

    /// Opens the dial from collapsed hub.
    pub const fn open(&mut self) {
        self.active_pointer = None;
        self.current_rotation_deg = 0.0;
        self.phase = if self.reduced_motion {
            DialPhase::Open
        } else {
            DialPhase::Expanding
        };
    }

    /// Completes expansion into `Open`.
    pub const fn on_expand_complete(&mut self) {
        if matches!(self.phase, DialPhase::Expanding) {
            self.phase = DialPhase::Open;
        }
    }

    /// Closes the dial cleanly (scrim tap or Back button).
    pub const fn close(&mut self) {
        self.active_pointer = None;
        self.current_rotation_deg = 0.0;
        self.phase = if self.reduced_motion {
            DialPhase::Collapsed
        } else {
            DialPhase::Collapsing
        };
    }

    /// Completes collapse into `Collapsed`.
    pub const fn on_collapse_complete(&mut self) {
        self.active_pointer = None;
        self.current_rotation_deg = 0.0;
        self.phase = DialPhase::Collapsed;
    }

    /// Direct tap shortcut (accessibility / reduced motion / rapid tap).
    pub const fn tap_hole(&mut self, action: DialAction) -> DialAction {
        self.active_pointer = None;
        self.current_rotation_deg = 0.0;
        self.phase = DialPhase::Fired(action);
        action
    }

    /// Handles pointer down on a hole. Ignores secondary pointers (multi-touch).
    pub const fn pointer_down(&mut self, pointer_id: i32, action: DialAction, angle_deg: f32) {
        if self.active_pointer.is_some() {
            return;
        }
        if !matches!(self.phase, DialPhase::Open | DialPhase::Expanding) {
            return;
        }
        self.active_pointer = Some(pointer_id);
        self.start_angle_deg = normalize_deg(angle_deg);
        self.last_angle_deg = self.start_angle_deg;
        self.current_rotation_deg = 0.0;
        self.phase = DialPhase::Armed(action);
    }

    /// Handles pointer move; returns number of `30°` pitch crossings (haptic ticks).
    pub fn pointer_move(&mut self, pointer_id: i32, angle_deg: f32, dt_s: f32) -> u32 {
        if self.active_pointer != Some(pointer_id) {
            return 0;
        }
        let action = match self.phase {
            DialPhase::Armed(a) | DialPhase::Dragging { action: a, .. } => a,
            _ => return 0,
        };
        if self.reduced_motion {
            return 0;
        }
        let norm = normalize_deg(angle_deg);
        let step = shortest_delta_deg(self.last_angle_deg, norm);
        self.last_angle_deg = norm;
        let prev_rot = self.current_rotation_deg;
        let next_raw = prev_rot + step;
        let clamped = clamp_rotation_deg(action, next_raw);
        self.current_rotation_deg = clamped;
        let vel = if dt_s > 0.0001 {
            (clamped - prev_rot) / dt_s
        } else {
            0.0
        };
        self.phase = DialPhase::Dragging {
            action,
            angle_deg: clamped,
            velocity_deg_s: vel,
        };
        pitch_crossings(prev_rot, clamped)
    }

    /// Handles pointer release; returns `Some(committed)` if a hole was armed/dragging.
    pub fn pointer_up(&mut self, pointer_id: i32) -> Option<bool> {
        if self.active_pointer != Some(pointer_id) {
            return None;
        }
        self.active_pointer = None;
        let (action, committed) = match self.phase {
            // Plain tap (never dragged past 2°): treat as first-class shortcut.
            DialPhase::Armed(a) => (a, true),
            DialPhase::Dragging {
                action: a,
                angle_deg,
                ..
            } => (a, commits_at(a, angle_deg)),
            _ => return None,
        };
        self.phase = DialPhase::Returning { action, committed };
        Some(committed)
    }

    /// Cancels an active drag cleanly (OS gesture takeover / pointercancel).
    pub const fn pointer_cancel(&mut self) {
        if self.active_pointer.is_some() {
            self.active_pointer = None;
            self.current_rotation_deg = 0.0;
            self.phase = DialPhase::Open;
        }
    }

    /// Completes the CCW return spring; returns `Some(DialAction)` if committed.
    pub const fn on_return_complete(&mut self) -> Option<DialAction> {
        self.current_rotation_deg = 0.0;
        match self.phase {
            DialPhase::Returning {
                action,
                committed: true,
            } => {
                self.phase = DialPhase::Fired(action);
                Some(action)
            }
            DialPhase::Returning {
                committed: false, ..
            } => {
                self.phase = DialPhase::Open;
                None
            }
            _ => None,
        }
    }
}

/// Normalizes any angle into `[0, 360)`.
pub const fn normalize_deg(deg: f32) -> f32 {
    let mut r = deg % 360.0;
    if r < 0.0 {
        r += 360.0;
    }
    r
}

/// Computes clockwise angle in degrees (`0..360`) from 12 o'clock using `atan2`.
pub fn pointer_angle_deg(cx: f32, cy: f32, px: f32, py: f32) -> f32 {
    let dx = px - cx;
    let dy = py - cy;
    // Rotate so 12 o'clock (0, -r) = 0° and clockwise is positive.
    let rad = dx.atan2(-dy);
    normalize_deg(rad.to_degrees())
}

/// Shortest signed delta from `from` to `to` in `[-180, 180]`.
pub const fn shortest_delta_deg(from: f32, to: f32) -> f32 {
    let mut d = (to - from) % 360.0;
    if d > 180.0 {
        d -= 360.0;
    } else if d < -180.0 {
        d += 360.0;
    }
    d
}

/// Clamps CW drag at the finger-stop and gently rubber-bands CCW drag.
pub fn clamp_rotation_deg(action: DialAction, raw_deg: f32) -> f32 {
    let max_cw = action.needed_angle_deg();
    if raw_deg > max_cw {
        max_cw
    } else if raw_deg < 0.0 {
        (raw_deg * 0.25).max(CCW_RUBBER_MAX_DEG)
    } else {
        raw_deg
    }
}

/// Returns `true` when `rotation_deg` reaches `>= 80%` of the hole's travel.
pub fn commits_at(action: DialAction, rotation_deg: f32) -> bool {
    rotation_deg >= action.needed_angle_deg() * COMMIT_THRESHOLD
}

/// Counts `30°` pitch crossings between two positive rotation angles.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
pub fn pitch_crossings(prev_deg: f32, next_deg: f32) -> u32 {
    let prev = (prev_deg.max(0.0) / PITCH_DEG).floor() as i32;
    let next = (next_deg.max(0.0) / PITCH_DEG).floor() as i32;
    prev.abs_diff(next)
}

/// Hit-tests a pointer offset (`px, py` relative to disc center) against the 10 holes.
pub fn hit_test_hole(px: f32, py: f32) -> Option<DialAction> {
    let dist = px.hypot(py);
    if (dist - HOLE_RING_RADIUS_PX).abs() > HOLE_HIT_RADIUS_PX + 10.0 {
        return None;
    }
    let angle = pointer_angle_deg(0.0, 0.0, px, py);
    for action in DialAction::ALL {
        let diff = shortest_delta_deg(action.hole_angle_deg(), angle).abs();
        if diff <= PITCH_DEG * 0.48 {
            return Some(action);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn angle_math_handles_wraparound_and_hit_testing() {
        assert!((pointer_angle_deg(0.0, 0.0, 0.0, -100.0) - 0.0).abs() < 0.01);
        assert!((pointer_angle_deg(0.0, 0.0, 100.0, 0.0) - 90.0).abs() < 0.01);
        assert!((shortest_delta_deg(350.0, 10.0) - 20.0).abs() < 0.01);
        assert!((shortest_delta_deg(10.0, 350.0) + 20.0).abs() < 0.01);

        // Hole 1 ("Look") is at 15° CW from 12 o'clock.
        let rad = 15.0_f32.to_radians();
        let x = HOLE_RING_RADIUS_PX * rad.sin();
        let y = -HOLE_RING_RADIUS_PX * rad.cos();
        assert_eq!(hit_test_hole(x, y), Some(DialAction::Look));
        assert_eq!(hit_test_hole(0.0, 0.0), None);
    }

    #[test]
    fn clamp_threshold_and_pitch_crossings() {
        let cam = DialAction::Camera; // hole at 75°, stop 315° -> needed 240°
        assert!((cam.needed_angle_deg() - 240.0).abs() < 0.01);
        assert!((clamp_rotation_deg(cam, 999.0) - 240.0).abs() < 0.01);
        assert!(clamp_rotation_deg(cam, -20.0) < 0.0);
        assert!(clamp_rotation_deg(cam, -200.0) >= CCW_RUBBER_MAX_DEG);
        assert!(!commits_at(cam, 190.0));
        assert!(commits_at(cam, 192.0));
        assert_eq!(pitch_crossings(5.0, 95.0), 3);
    }

    #[test]
    fn full_drag_commit_cancel_multitouch_and_tap_flows() {
        let mut dial = DialStateMachine::new(false);
        assert_eq!(dial.phase(), DialPhase::Collapsed);
        dial.open();
        assert_eq!(dial.phase(), DialPhase::Expanding);
        dial.on_expand_complete();
        assert_eq!(dial.phase(), DialPhase::Open);

        // Start drag on Settings (0): hole 285°, stop 315° -> needed 30°
        dial.pointer_down(1, DialAction::Settings, 285.0);
        // Secondary pointer must be ignored!
        dial.pointer_down(2, DialAction::Look, 15.0);
        let ticks = dial.pointer_move(1, 312.0, 0.05);
        assert!(ticks <= 1);
        assert_eq!(dial.pointer_move(2, 100.0, 0.05), 0);
        assert_eq!(dial.pointer_up(1), Some(true));
        assert_eq!(dial.on_return_complete(), Some(DialAction::Settings));

        // Cancel drag below 80% threshold.
        dial.open();
        dial.on_expand_complete();
        dial.pointer_down(3, DialAction::Camera, 75.0);
        let _ = dial.pointer_move(3, 120.0, 0.1); // only 45° of 240°
        assert_eq!(dial.pointer_up(3), Some(false));
        assert_eq!(dial.on_return_complete(), None);
        assert_eq!(dial.phase(), DialPhase::Open);

        // Pointer cancel recovers to Open cleanly.
        dial.pointer_down(4, DialAction::File, 135.0);
        dial.pointer_cancel();
        assert_eq!(dial.phase(), DialPhase::Open);

        // Rapid tap shortcut works directly (accessibility path).
        assert_eq!(dial.tap_hole(DialAction::Gallery), DialAction::Gallery);
        dial.close();
        dial.on_collapse_complete();
        assert_eq!(dial.phase(), DialPhase::Collapsed);
    }

    #[test]
    fn reduced_motion_skips_rotation() {
        let mut dial = DialStateMachine::new(true);
        dial.open();
        assert_eq!(dial.phase(), DialPhase::Open);
        dial.pointer_down(1, DialAction::Look, 15.0);
        assert_eq!(dial.pointer_move(1, 150.0, 0.1), 0);
        assert_eq!(dial.rotation_deg(), 0.0);
        assert_eq!(dial.pointer_up(1), Some(true));
        assert_eq!(dial.on_return_complete(), Some(DialAction::Look));
    }
}
