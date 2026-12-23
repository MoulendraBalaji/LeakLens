//! Live Lens coordinate transforms, multi-frame fusion, adaptive OCR rate
//! control, Secret Sonar cadence mapping, and recall-first region proposal.

use crate::PixelRect;

/// Clockwise sensor rotation relative to portrait preview coordinates.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rotation {
    /// Upright (0°).
    Deg0,
    /// Rotated 90° clockwise.
    Deg90,
    /// Rotated 180°.
    Deg180,
    /// Rotated 270° clockwise.
    Deg270,
}

/// Pure-Rust transform mapping sensor pixel coordinates into preview coordinates.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FrameTransform {
    /// Source frame width.
    pub src_w: f32,
    /// Source frame height.
    pub src_h: f32,
    /// Destination preview width.
    pub dst_w: f32,
    /// Destination preview height.
    pub dst_h: f32,
    /// Sensor rotation.
    pub rotation: Rotation,
    /// Horizontal mirror (front camera).
    pub mirror_x: bool,
}

impl FrameTransform {
    /// Maps a normalized or pixel point from source frame into preview pixels.
    #[must_use]
    pub fn map_point(&self, x: f32, y: f32) -> (f32, f32) {
        if self.src_w <= 0.0 || self.src_h <= 0.0 || self.dst_w <= 0.0 || self.dst_h <= 0.0 {
            return (0.0, 0.0);
        }
        let mut nx = (x / self.src_w).clamp(0.0, 1.0);
        let mut ny = (y / self.src_h).clamp(0.0, 1.0);
        let (rx, ry) = match self.rotation {
            Rotation::Deg0 => (nx, ny),
            Rotation::Deg90 => (1.0 - ny, nx),
            Rotation::Deg180 => (1.0 - nx, 1.0 - ny),
            Rotation::Deg270 => (ny, 1.0 - nx),
        };
        nx = if self.mirror_x { 1.0 - rx } else { rx };
        ny = ry;
        (nx * self.dst_w, ny * self.dst_h)
    }

    /// Maps an axis-aligned rectangle from source pixels into preview pixels.
    #[must_use]
    pub fn map_rect(&self, rect: PixelRect) -> PixelRect {
        let corners = [
            self.map_point(rect.x, rect.y),
            self.map_point(rect.x + rect.width, rect.y),
            self.map_point(rect.x, rect.y + rect.height),
            self.map_point(rect.x + rect.width, rect.y + rect.height),
        ];
        let min_x = corners.iter().map(|p| p.0).fold(f32::INFINITY, f32::min);
        let min_y = corners.iter().map(|p| p.1).fold(f32::INFINITY, f32::min);
        let max_x = corners
            .iter()
            .map(|p| p.0)
            .fold(f32::NEG_INFINITY, f32::max);
        let max_y = corners
            .iter()
            .map(|p| p.1)
            .fold(f32::NEG_INFINITY, f32::max);
        PixelRect {
            x: min_x,
            y: min_y,
            width: max_x - min_x,
            height: max_y - min_y,
        }
    }
}

/// Tracks candidate regions across frames to suppress single-frame OCR flicker.
#[derive(Debug, Clone)]
pub struct FindingFuser {
    min_frames: u32,
    tracks: Vec<(PixelRect, u32)>,
}

impl FindingFuser {
    /// Creates a fuser requiring `min_frames` overlapping hits before stabilizing.
    #[must_use]
    pub fn new(min_frames: u32) -> Self {
        Self {
            min_frames: min_frames.max(1),
            tracks: Vec::new(),
        }
    }

    /// Updates state with the current frame's detected boxes and returns stabilized boxes.
    pub fn update(&mut self, boxes: &[PixelRect]) -> Vec<PixelRect> {
        let mut next: Vec<(PixelRect, u32)> = Vec::with_capacity(boxes.len());
        let mut stable = Vec::new();
        for &rect in boxes {
            let prev_count = self
                .tracks
                .iter()
                .filter(|(prev, _)| prev.coverage_of(rect) >= 0.5 || rect.coverage_of(*prev) >= 0.5)
                .map(|(_, count)| *count)
                .max()
                .unwrap_or(0);
            let count = prev_count.saturating_add(1);
            next.push((rect, count));
            if count >= self.min_frames {
                stable.push(rect);
            }
        }
        self.tracks = next;
        stable
    }
}

/// Thermal state reported by the platform abstraction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ThermalState {
    /// Normal operating temperature.
    #[default]
    Nominal,
    /// Warm device; throttle slightly.
    Fair,
    /// Hot device; reduce OCR rate and frame size.
    Serious,
    /// Critical temperature; minimize OCR duty cycle.
    Critical,
}

/// Adaptive OCR rate/resolution controller keeping preview decoupled from OCR.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AdaptiveOcrController {
    /// Target OCR frames per second (`0.5..=4.0`).
    pub target_hz: f32,
    /// Frame downscale factor applied before OCR (`0.5..=1.0`).
    pub scale: f32,
}

impl Default for AdaptiveOcrController {
    fn default() -> Self {
        Self {
            target_hz: 2.0,
            scale: 1.0,
        }
    }
}

impl AdaptiveOcrController {
    /// Updates target rate and scale based on last OCR latency and thermal state.
    pub fn observe(&mut self, latency_ms: u32, thermal: ThermalState) {
        if matches!(thermal, ThermalState::Critical) {
            self.target_hz = 0.5;
            self.scale = 0.5;
            return;
        }
        if matches!(thermal, ThermalState::Serious) || latency_ms > 700 {
            self.target_hz = (self.target_hz * 0.65).max(0.5);
            self.scale = (self.scale - 0.15).max(0.5);
        } else if matches!(thermal, ThermalState::Fair) || latency_ms > 450 {
            self.target_hz = (self.target_hz * 0.85).max(1.0);
            self.scale = (self.scale - 0.05).max(0.7);
        } else {
            self.target_hz = (self.target_hz + 0.25).min(4.0);
            self.scale = (self.scale + 0.05).min(1.0);
        }
    }
}

/// Maps local exposure density (`0.0..=1.0`) to Secret Sonar haptic/audio ticks per second.
///
/// Always returns `0.0` when muted or reduced-sensory is enabled.
#[must_use]
pub fn sonar_ticks_per_sec(density: f32, muted: bool, reduced_sensory: bool) -> f32 {
    if muted || reduced_sensory {
        return 0.0;
    }
    let d = density.clamp(0.0, 1.0);
    if d < 0.05 { 0.0 } else { d.mul_add(7.0, 1.0) }
}

/// Recall-first region proposal with an over-redaction bias.
///
/// Expands every detected token-shaped box so Seal covers margins even when
/// individual characters are misread.
#[must_use]
pub fn propose_recall_first_regions(
    word_rects: &[PixelRect],
    flagged_rects: &[PixelRect],
    padding_px: f32,
) -> Vec<PixelRect> {
    let pad = padding_px.max(4.0);
    let mut out: Vec<PixelRect> = flagged_rects.iter().map(|r| r.expanded(pad)).collect();
    for rect in word_rects {
        let aspect = rect.width / rect.height.max(1.0);
        if rect.width >= 60.0 && aspect >= 5.0 {
            out.push(rect.expanded(pad));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{
        AdaptiveOcrController, FindingFuser, FrameTransform, Rotation, ThermalState,
        propose_recall_first_regions, sonar_ticks_per_sec,
    };
    use crate::PixelRect;

    #[test]
    fn frame_transform_handles_rotation_and_mirror() {
        let t = FrameTransform {
            src_w: 100.0,
            src_h: 50.0,
            dst_w: 200.0,
            dst_h: 400.0,
            rotation: Rotation::Deg90,
            mirror_x: true,
        };
        let (x, y) = t.map_point(100.0, 0.0);
        assert!((x - 0.0).abs() < 0.01);
        assert!((y - 400.0).abs() < 0.01);

        let rect = t.map_rect(PixelRect {
            x: 10.0,
            y: 10.0,
            width: 20.0,
            height: 10.0,
        });
        assert!(rect.width > 0.0 && rect.height > 0.0);
    }

    #[test]
    fn multi_frame_fuser_suppresses_single_frame_flicker() {
        let mut fuser = FindingFuser::new(3);
        let box_a = PixelRect {
            x: 10.0,
            y: 10.0,
            width: 100.0,
            height: 20.0,
        };
        assert_eq!(fuser.update(&[box_a]), []);
        assert_eq!(fuser.update(&[box_a]), []);
        assert_eq!(fuser.update(&[box_a]).len(), 1);
        // Flicker drops after miss.
        assert_eq!(fuser.update(&[]), []);
        assert_eq!(fuser.update(&[box_a]), []);
    }

    #[test]
    fn adaptive_controller_backs_off_for_slow_engine_and_thermal() {
        let mut ctrl = AdaptiveOcrController::default();
        ctrl.observe(950, ThermalState::Nominal);
        assert!(ctrl.target_hz < 2.0);
        assert!(ctrl.scale < 1.0);
        ctrl.observe(120, ThermalState::Critical);
        assert!((ctrl.target_hz - 0.5).abs() < 0.01);
        assert!((ctrl.scale - 0.5).abs() < 0.01);
    }

    #[test]
    fn sonar_and_recall_first_respect_settings() {
        assert!((sonar_ticks_per_sec(0.8, true, false) - 0.0).abs() < f32::EPSILON);
        assert!((sonar_ticks_per_sec(0.8, false, true) - 0.0).abs() < f32::EPSILON);
        assert!(sonar_ticks_per_sec(0.5, false, false) > 1.0);

        let token_box = PixelRect {
            x: 20.0,
            y: 20.0,
            width: 160.0,
            height: 20.0,
        };
        let regions = propose_recall_first_regions(&[token_box], &[], 12.0);
        assert_eq!(regions.len(), 1);
        assert!(regions[0].width > token_box.width);
    }
}
