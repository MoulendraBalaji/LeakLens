//! Pure-Rust semantic HTML/SVG renderer for every `LeakLens` route.
//!
//! Zero JavaScript is emitted by the application renderer. All motion runs
//! through compositor-only CSS transitions and keyframes driven by `data-*`
//! state attributes computed in Rust.

use crate::WEBVIEW_CSP;
use crate::motion::{EyeState, LensRingState, Route};
use crate::theme::{Pillar, Theme};
use crate::voice;
use std::fmt::Write;

/// Read-only view model passed into [`render_page`]. Never holds raw secrets.
#[derive(Debug, Clone)]
pub struct ViewModel {
    /// Active theme polarity.
    pub theme: Theme,
    /// Active route.
    pub route: Route,
    /// Current Squint eye state.
    pub eye_state: EyeState,
    /// Exposure score (0–100).
    pub score: u8,
    /// Number of masked findings currently held in memory.
    pub finding_count: usize,
    /// Short lowercase hex build/bundle hash for receipts and PROVE.
    pub build_hash: String,
    /// Total dependency count from SBOM (for PROVE screen).
    pub sbom_count: usize,
    /// Whether the iris wipe overlay is active (used for filmstrip captures).
    pub iris_active: bool,
    /// Relative path to `squint.css`.
    pub css_href: String,
}

impl Default for ViewModel {
    fn default() -> Self {
        Self {
            theme: Theme::Daylight,
            route: Route::Measure,
            eye_state: EyeState::Idle,
            score: 0,
            finding_count: 0,
            build_hash: "dev-local".to_string(),
            sbom_count: 0,
            iris_active: false,
            css_href: "../../assets/styles/squint.css".to_string(),
        }
    }
}

/// Renders a complete strict-CSP HTML document for `vm.route`.
pub fn render_page(vm: &ViewModel) -> String {
    let pillar = vm.route.pillar();
    let mut ring = LensRingState::default();
    let _ = ring.select(pillar);
    let body = match vm.route {
        Route::Boot => render_boot(vm),
        Route::FirstRun => render_first_run(vm),
        Route::Measure => render_measure(vm, ring),
        Route::LiveLens => render_live_lens(vm),
        Route::Triage => render_triage(vm),
        Route::Seal => render_seal(vm, ring),
        Route::Receipt => render_receipt(vm),
        Route::Prove => render_prove(vm, ring),
        Route::Vault => render_vault(vm),
        Route::Settings => render_settings(vm),
        Route::Gallery => render_gallery(vm),
    };
    let iris_class = if vm.iris_active {
        "iris-wipe is-active"
    } else {
        "iris-wipe"
    };
    format!(
        "<!doctype html>\n<html lang=\"en\">\n<head>\n\
<meta charset=\"utf-8\">\n\
<meta name=\"viewport\" content=\"width=device-width,initial-scale=1,viewport-fit=cover\">\n\
<meta http-equiv=\"Content-Security-Policy\" content=\"{WEBVIEW_CSP}\">\n\
<title>LeakLens — {title}</title>\n\
<link rel=\"stylesheet\" href=\"{css}\">\n\
</head>\n\
<body data-theme=\"{theme}\" data-pillar=\"{pillar}\" data-route=\"{route}\">\n\
<a class=\"skip-link\" href=\"#main-content\">Skip to content</a>\n\
<div class=\"{iris_class}\" aria-hidden=\"true\"></div>\n\
<main id=\"main-content\" class=\"app-shell\">{body}</main>\n\
</body>\n</html>\n",
        title = pillar.label(),
        css = escape_html(&vm.css_href),
        theme = vm.theme.as_attr(),
        pillar = pillar.as_attr(),
        route = vm.route.id(),
    )
}

fn escape_html(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            other => out.push(other),
        }
    }
    out
}

fn render_words(headline: &str) -> String {
    let mut out = String::new();
    for (idx, word) in headline.split_whitespace().enumerate() {
        let step = (idx % 8) + 1;
        let _ = write!(
            out,
            "<span class=\"scene-word stagger-{step}\">{}</span> ",
            escape_html(word)
        );
    }
    out
}

fn render_eye(state: EyeState, compact: bool) -> String {
    let size_class = if compact {
        "squint-eye eye-compact"
    } else {
        "squint-eye"
    };
    format!(
        "<div class=\"{size_class}\" data-state=\"{attr}\" role=\"img\" aria-label=\"{desc}\">\
<div class=\"eye-pupil-bar\" aria-hidden=\"true\"></div>\
<div class=\"eye-lid-top\" aria-hidden=\"true\"></div>\
<div class=\"eye-lid-bottom\" aria-hidden=\"true\"></div>\
</div>",
        attr = state.as_attr(),
        desc = escape_html(state.description()),
    )
}

fn render_tick_scale() -> String {
    let mut ticks = String::new();
    for i in 0..=20 {
        let cls = if i % 5 == 0 {
            "tick tick-major"
        } else {
            "tick"
        };
        let _ = write!(ticks, "<span class=\"{cls}\" aria-hidden=\"true\"></span>");
    }
    format!("<div class=\"tick-scale\" aria-hidden=\"true\">{ticks}</div>")
}

fn render_lens_ring(ring: LensRingState) -> String {
    let mut notches = String::new();
    for deg in (0..360).step_by(15) {
        let len = if deg % 90 == 0 { 16 } else { 9 };
        let _ = write!(
            notches,
            "<line x1=\"140\" y1=\"10\" x2=\"140\" y2=\"{}\" stroke=\"currentColor\" stroke-width=\"2\" transform=\"rotate({deg} 140 140)\"/>",
            10 + len
        );
    }
    let primary = ring.selected.primary_action();
    let core_href = match ring.selected {
        Pillar::Measure => "app://action/look",
        Pillar::Seal => "app://action/seal-it",
        Pillar::Prove => "app://action/device-check",
    };
    format!(
        "<nav class=\"lens-ring-wrap\" data-detent=\"{detent}\" role=\"radiogroup\" aria-label=\"Pillar selector\" aria-valuetext=\"{vt}\">\
<svg class=\"lens-ring-dial\" viewBox=\"0 0 280 280\" aria-hidden=\"true\">\
<circle cx=\"140\" cy=\"140\" r=\"132\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\"/>\
<circle cx=\"140\" cy=\"140\" r=\"102\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\"/>\
{notches}</svg>\
<a class=\"ring-label ring-label-measure\" href=\"app://route/measure\" role=\"radio\" aria-checked=\"{m_chk}\">MEASURE</a>\
<a class=\"ring-label ring-label-seal\" href=\"app://route/seal\" role=\"radio\" aria-checked=\"{s_chk}\">SEAL</a>\
<a class=\"ring-label ring-label-prove\" href=\"app://route/prove\" role=\"radio\" aria-checked=\"{p_chk}\">PROVE</a>\
<a class=\"btn-ring-core breathe-once\" href=\"{core_href}\" aria-label=\"{primary}\">{primary}</a>\
</nav>",
        detent = ring.selected.as_attr(),
        vt = ring.aria_valuetext(),
        m_chk = ring.selected == Pillar::Measure,
        s_chk = ring.selected == Pillar::Seal,
        p_chk = ring.selected == Pillar::Prove,
    )
}

fn render_topbar(label: &str, badge: &str) -> String {
    format!(
        "<header class=\"topbar\">\
<a class=\"brand-mark\" href=\"app://route/measure\">LeakLens / {label}</a>\
<span class=\"topbar-actions\">\
<a class=\"icon-pill\" href=\"app://action/toggle-theme\" aria-label=\"Toggle theme\">THEME</a>\
<a class=\"icon-pill\" href=\"app://route/settings\" aria-label=\"Open settings\">SET</a>\
<span class=\"status-badge\">{badge}</span>\
</span>\
</header>",
        label = escape_html(label),
        badge = escape_html(badge),
    )
}

fn render_boot(vm: &ViewModel) -> String {
    format!(
        "<section class=\"boot-screen\" aria-label=\"LeakLens startup\">\
{eye}\
<h1 class=\"headline-hero\">LeakLens</h1>\
<p class=\"mono\">Measure what you expose.</p>\
<a class=\"btn-pill\" href=\"app://route/measure\">Skip</a>\
</section>",
        eye = render_eye(vm.eye_state, false),
    )
}

fn render_first_run(_vm: &ViewModel) -> String {
    format!(
        "<section class=\"read-band\">\
{top}\
<h1 class=\"headline-hero\">{words}</h1>\
<p class=\"scene-block stagger-2\">{beat2}</p>\
<p class=\"scene-block stagger-3\">{beat3}</p>\
</section>\
<section class=\"control-band\">\
{eye}\
<a class=\"btn-primary\" href=\"app://route/measure\">Hold to squint</a>\
</section>",
        top = render_topbar("INTRO", "BETA"),
        words = render_words(voice::FIRST_RUN_BEAT_1),
        beat2 = escape_html(voice::FIRST_RUN_BEAT_2),
        beat3 = escape_html(voice::FIRST_RUN_BEAT_3),
        eye = render_eye(EyeState::Curious, false),
    )
}

fn render_measure(vm: &ViewModel, ring: LensRingState) -> String {
    let headline = voice::score_headline(vm.score);
    let score_str = format!("{:02}", vm.score);
    format!(
        "<section class=\"read-band\">\
{top}\
<h1 class=\"headline-hero\">{words}</h1>\
<div class=\"scene-block stagger-2\">\
<div class=\"score-numeral\" aria-label=\"Exposure score {score}\">{score_str}</div>\
{scale}\
<p class=\"mono\">{beta}</p>\
</div>\
</section>\
<section class=\"control-band\">\
{eye}\
<div class=\"pill-row scene-block stagger-3\">\
<a class=\"btn-pill\" href=\"app://action/paste\">Paste</a>\
<a class=\"btn-pill\" href=\"app://action/photo\">Photo</a>\
<a class=\"btn-pill\" href=\"app://action/file\">File</a>\
<a class=\"btn-pill\" href=\"app://action/diff\">Diff</a>\
</div>\
{ring}\
</section>",
        top = render_topbar("MEASURE", "G1 DEFERRED"),
        words = render_words(headline),
        score = vm.score,
        scale = render_tick_scale(),
        beta = escape_html(voice::BETA_OCR_NOTICE),
        eye = render_eye(vm.eye_state, false),
        ring = render_lens_ring(ring),
    )
}

fn render_live_lens(vm: &ViewModel) -> String {
    format!(
        "<section class=\"read-band\">\
{top}\
<div class=\"live-score\" aria-label=\"Live score {score}\">{score:02}</div>\
<div class=\"viewfinder\" aria-label=\"Live Lens camera viewfinder\">\
<span class=\"corner-bracket cb-tl\" aria-hidden=\"true\"></span>\
<span class=\"corner-bracket cb-tr\" aria-hidden=\"true\"></span>\
<span class=\"corner-bracket cb-bl\" aria-hidden=\"true\"></span>\
<span class=\"corner-bracket cb-br\" aria-hidden=\"true\"></span>\
<span class=\"finding-sticker\">AWS KEY · CHECK</span>\
</div>\
<p class=\"mono\">{low_conf}</p>\
</section>\
<section class=\"control-band\">\
{eye}\
<div class=\"pill-row\">\
<a class=\"btn-pill\" href=\"app://action/open-camera\">Live Camera</a>\
<a class=\"btn-pill\" href=\"app://action/photo\">Import Photo</a>\
<a class=\"btn-pill\" href=\"app://route/triage\">Triage ({count})</a>\
</div>\
</section>",
        top = render_topbar("LIVE LENS", "BETA"),
        score = vm.score,
        low_conf = escape_html(voice::LOW_OCR_CONFIDENCE),
        eye = render_eye(EyeState::Squint, true),
        count = vm.finding_count,
    )
}

fn render_triage(_vm: &ViewModel) -> String {
    format!(
        "<section class=\"read-band\">\
{top}\
<h1 class=\"headline-hero\">{words}</h1>\
<div class=\"triage-pips\" aria-label=\"Finding progress\">\
<span class=\"pip pip-done\"></span><span class=\"pip\"></span><span class=\"pip\"></span>\
</div>\
<article class=\"triage-card\" aria-label=\"Finding card\">\
<span class=\"mono\">aws.access_key_id · HIGH</span>\
<p>Matched provider prefix and 16-char body. Verify characters before sealing.</p>\
<span class=\"seal-bar-stamp\" style=\"width: 72%\" aria-label=\"Redacted preview\"></span>\
</article>\
</section>\
<section class=\"control-band\">\
<div class=\"pill-row\">\
<a class=\"btn-square\" href=\"app://action/triage-seal\">Seal</a>\
<a class=\"btn-pill\" href=\"app://action/triage-allow\">It's fine</a>\
<a class=\"btn-pill\" href=\"app://action/triage-why\">Why flagged</a>\
<a class=\"btn-pill\" href=\"app://action/triage-skip\">Skip</a>\
</div>\
<a class=\"btn-pill\" href=\"app://action/triage-undo\">Undo (5s)</a>\
</section>",
        top = render_topbar("TRIAGE", "BETA"),
        words = render_words("One by one."),
    )
}

fn render_seal(_vm: &ViewModel, ring: LensRingState) -> String {
    format!(
        "<section class=\"read-band\">\
{top}\
<h1 class=\"headline-hero\">{words}</h1>\
<div class=\"panel panel-hero scene-block stagger-2\">\
<p class=\"mono\">SEAL CANVAS · OPAQUE BARS</p>\
<div style=\"margin-top:12px\"><span class=\"seal-bar-stamp\" style=\"width: 85%\" aria-hidden=\"true\"></span></div>\
<p class=\"mono\" style=\"margin-top:12px\">Metadata stripped on export. Manual bars always available.</p>\
</div>\
</section>\
<section class=\"control-band\">\
{eye}\
<div class=\"pill-row\">\
<a class=\"btn-pill\" href=\"app://action/paste\">Scan text</a>\
<a class=\"btn-pill\" href=\"app://action/redact-copy\">Copy sealed</a>\
<a class=\"btn-pill\" href=\"app://route/receipt\">Receipt</a>\
</div>\
{ring}\
</section>",
        top = render_topbar("SEAL", "BEST-EFFORT"),
        words = render_words(voice::AFTER_SEAL),
        eye = render_eye(EyeState::SealSlam, true),
        ring = render_lens_ring(ring),
    )
}

fn hash_barcode_svg(hash: &str) -> String {
    // Deterministic 40-bar thermal receipt barcode mixed from the hash string.
    let mut state: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in hash.bytes() {
        state ^= u64::from(byte);
        state = state.wrapping_mul(0x0000_0100_0000_01b3);
    }
    let mut bars = String::new();
    let mut x = 0_usize;
    for i in 0..38_usize {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        let width = match state % 4 {
            0 => 4,
            1 => 3,
            _ => 2,
        };
        if i % 2 == 0 || state & 1 == 0 {
            let _ = write!(
                bars,
                "<rect x=\"{x}\" y=\"0\" width=\"{width}\" height=\"44\" fill=\"#111110\"/>"
            );
        }
        x += width + 2;
    }
    format!(
        "<svg viewBox=\"0 0 {x} 44\" width=\"100%\" height=\"44\" preserveAspectRatio=\"none\" role=\"img\" aria-label=\"Receipt hash barcode\">{bars}</svg>"
    )
}

fn render_receipt(vm: &ViewModel) -> String {
    let zigzag = "<svg class=\"receipt-zig\" viewBox=\"0 0 240 14\" preserveAspectRatio=\"none\" aria-hidden=\"true\"><polygon points=\"0,0 240,0 240,2 228,12 216,2 204,12 192,2 180,12 168,2 156,12 144,2 132,12 120,2 108,12 96,2 84,12 72,2 60,12 48,2 36,12 24,2 12,12 0,2\" fill=\"#F2EEE6\"/><polyline points=\"1,0 1,2 12,12 24,2 36,12 48,2 60,12 72,2 84,12 96,2 108,12 120,2 132,12 144,2 156,12 168,2 180,12 192,2 204,12 216,2 228,12 239,2 239,0\" fill=\"none\" stroke=\"#111110\" stroke-width=\"2\"/></svg>";
    format!(
        "<section class=\"read-band\">\
{top}\
<div class=\"receipt-wrap\">\
<article class=\"receipt\" aria-label=\"Redaction receipt\">\
<p><strong>REDACTION RECEIPT</strong> ({label})</p>\
<p>SCORE: {score:02}</p>\
<p>FINDINGS SEALED: {count}</p>\
<p>BUILD: {build}</p>\
<p>{note}</p>\
<div style=\"margin-top:14px\">{barcode}</div>\
</article>\
{zigzag}\
</div>\
</section>\
<section class=\"control-band\">\
<a class=\"btn-primary\" href=\"app://action/share-receipt\">Share receipt</a>\
</section>",
        top = render_topbar("RECEIPT", "BEST-EFFORT"),
        label = voice::BEST_EFFORT_LABEL,
        score = vm.score,
        count = vm.finding_count,
        build = escape_html(&vm.build_hash),
        note = escape_html(voice::BEST_EFFORT_NOTE),
        barcode = hash_barcode_svg(&vm.build_hash),
    )
}

fn render_prove(vm: &ViewModel, ring: LensRingState) -> String {
    format!(
        "<section class=\"read-band\">\
{top}\
<h1 class=\"headline-hero\">{words}</h1>\
<div class=\"panel scene-block stagger-2\">\
<p class=\"mono\">GATE G1: {g1}</p>\
<p class=\"mono\">BUILD HASH: {build}</p>\
<p class=\"mono\">SBOM CRATES: {sbom}</p>\
<p class=\"mono\">PERMISSIONS: read from OS at runtime</p>\
</div>\
</section>\
<section class=\"control-band\">\
{eye}\
<div class=\"pill-row\">\
<a class=\"btn-pill\" href=\"app://action/device-check\">Device Check</a>\
<a class=\"btn-pill\" href=\"app://action/airplane-test\">Airplane Test</a>\
<a class=\"btn-pill\" href=\"app://action/runbooks\">Runbooks</a>\
</div>\
{ring}\
</section>",
        top = render_topbar("PROVE", "G1 DEFERRED"),
        words = render_words(voice::PROVE_AIRPLANE),
        g1 = escape_html(voice::GATE_G1_STATUS),
        build = escape_html(&vm.build_hash),
        sbom = vm.sbom_count,
        eye = render_eye(EyeState::Proud, true),
        ring = render_lens_ring(ring),
    )
}

fn render_vault(_vm: &ViewModel) -> String {
    format!(
        "<section class=\"read-band\">\
{top}\
<h1 class=\"headline-hero\">{words}</h1>\
<div class=\"panel\">\
<p class=\"mono\">RAW INPUT ZEROIZED · HMAC-SHA-256 FINGERPRINTS ONLY</p>\
<div class=\"entropy-grid\" aria-hidden=\"true\" style=\"margin-top:12px\">\
{cells}\
</div>\
</div>\
</section>\
<section class=\"control-band\">\
{eye}\
<a class=\"btn-primary\" href=\"app://action/vault-register\">Register fingerprint</a>\
</section>",
        top = render_topbar("VAULT", "KEYED HASH"),
        words = render_words("Known secrets."),
        cells = (0..24)
            .map(|i| match i % 3 {
                0 => "<span class=\"entropy-cell entropy-high\"></span>",
                1 => "<span class=\"entropy-cell entropy-mid\"></span>",
                _ => "<span class=\"entropy-cell\"></span>",
            })
            .collect::<String>(),
        eye = render_eye(EyeState::Curious, true),
    )
}

fn render_settings(_vm: &ViewModel) -> String {
    format!(
        "<section class=\"sheet\" aria-label=\"Service panel settings\">\
{top}\
<h1 class=\"headline-hero\">{words}</h1>\
<div class=\"pill-row\" style=\"margin-top:16px;flex-direction:column\">\
<a class=\"toggle-btn\" href=\"app://action/toggle-theme\" role=\"switch\" aria-checked=\"true\"><span>Theme (Daylight / Night)</span><span class=\"toggle-track\" aria-hidden=\"true\"><span class=\"toggle-thumb\"></span></span></a>\
<a class=\"toggle-btn\" href=\"app://action/toggle-motion\" role=\"switch\" aria-checked=\"true\"><span>Reduced motion</span><span class=\"toggle-track\" aria-hidden=\"true\"><span class=\"toggle-thumb\"></span></span></a>\
<a class=\"toggle-btn\" href=\"app://action/toggle-sound\" role=\"switch\" aria-checked=\"false\"><span>Local sound (off)</span><span class=\"toggle-track\" aria-hidden=\"true\"><span class=\"toggle-thumb\"></span></span></a>\
<a class=\"toggle-btn\" href=\"app://action/toggle-pii\" role=\"switch\" aria-checked=\"false\"><span>PII pack (off)</span><span class=\"toggle-track\" aria-hidden=\"true\"><span class=\"toggle-thumb\"></span></span></a>\
<a class=\"toggle-btn\" href=\"app://action/toggle-history\" role=\"switch\" aria-checked=\"false\"><span>Masked history (off)</span><span class=\"toggle-track\" aria-hidden=\"true\"><span class=\"toggle-thumb\"></span></span></a>\
<a class=\"btn-pill\" href=\"app://route/vault\">Open Vault</a>\
<a class=\"btn-pill\" href=\"app://route/gallery\">Squint Gallery</a>\
</div>\
</section>",
        top = render_topbar("SETTINGS", "OFFLINE"),
        words = render_words("Service panel."),
    )
}

fn render_gallery(vm: &ViewModel) -> String {
    let mut eyes = String::new();
    for state in EyeState::ALL {
        let _ = write!(
            eyes,
            "<div class=\"panel\" style=\"display:flex;align-items:center;gap:12px\">{}<span class=\"mono\">{}</span></div>",
            render_eye(state, true),
            state.as_attr(),
        );
    }
    let mut ring = LensRingState::default();
    let _ = ring.select(Pillar::Measure);
    format!(
        "<section class=\"read-band\">\
{top}\
<h1 class=\"headline-hero\">{words}</h1>\
<div class=\"pill-row\" style=\"flex-direction:column\">{eyes}</div>\
</section>\
<section class=\"control-band\">\
<div class=\"panel\">\
<p class=\"mono\">THEME: {theme} · GATE G1: {g1}</p>\
<div class=\"pill-row\" style=\"margin-top:12px\">\
<button type=\"button\" class=\"btn-pill\">Pill</button>\
<button type=\"button\" class=\"btn-square\">Square</button>\
<button type=\"button\" class=\"btn-primary\">Primary</button>\
</div>\
</div>\
{ring}\
</section>",
        top = render_topbar("GALLERY", "DEV ONLY"),
        words = render_words("Squint gallery."),
        theme = vm.theme.label(),
        g1 = escape_html(voice::GATE_G1_STATUS),
        ring = render_lens_ring(ring),
    )
}

#[cfg(test)]
mod tests {
    use super::{ViewModel, render_page};
    use crate::motion::Route;
    use crate::theme::Theme;

    #[test]
    fn every_route_renders_strict_csp_and_no_remote_urls() {
        for route in Route::ALL {
            for theme in [Theme::Daylight, Theme::Night] {
                let vm = ViewModel {
                    theme,
                    route,
                    score: 42,
                    finding_count: 3,
                    ..ViewModel::default()
                };
                let html = render_page(&vm);
                assert!(html.contains("default-src 'none'"));
                assert!(!html.contains("https://"));
                assert!(!html.contains("http://"));
                assert!(html.contains("Skip to content"));
            }
        }
    }

    #[test]
    fn prove_and_receipt_disclose_deferred_g1_and_best_effort() {
        let prove = render_page(&ViewModel {
            route: Route::Prove,
            ..ViewModel::default()
        });
        assert!(prove.contains("DEFERRED – unmeasured on device"));

        let receipt = render_page(&ViewModel {
            route: Route::Receipt,
            ..ViewModel::default()
        });
        assert!(receipt.contains("best-effort"));
        assert!(receipt.contains("cannot prove absence"));
    }
}
