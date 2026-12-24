//! Minimal C-ABI boundary for native Android and iOS shells.
//!
//! All detection, redaction, scoring, and SQUINT HTML/SVG rendering remain in
//! safe Rust crates (`#![forbid(unsafe_code)]`). Only the `extern "C"` pointer
//! conversions in this crate use `unsafe`, each documented with its safety
//! invariant and recorded in `docs/UNSAFE.md` and `ADR-0014`.

use leaklens_app::motion::{EyeState, Route};
use leaklens_app::prove::DeviceCheckReport;
use leaklens_app::render::{ViewModel, render_page};
use leaklens_app::theme::Theme;
use leaklens_core::finding::Severity;
use leaklens_core::redaction::{RedactOptions, redact_text};
use leaklens_core::scan::scan;
use leaklens_core::secret::SecretInput;
use leaklens_ocr::seal::{
    build_receipt, evaluate_redaction_proof_with_second_opinion, reencode_metadata_free_png,
    residual_contrast_check, seal_rgb_with_bars,
};
use leaklens_ocr::{OcrEngine, PaddleRtenOcr, PixelRect};
use std::ffi::{CStr, CString, c_char};
use std::fmt::Write;
use std::ptr;
use std::sync::OnceLock;
use std::time::Instant;

/// Converts a UTF-8 string into an owned heap C string, stripping interior NULs.
fn to_c_string(text: &str) -> *mut c_char {
    let clean = text.replace('\0', "");
    CString::new(clean).map_or(ptr::null_mut(), CString::into_raw)
}

/// Safely reads an optional UTF-8 C string pointer.
#[allow(unsafe_code)]
fn from_c_str(ptr: *const c_char) -> Option<String> {
    if ptr.is_null() {
        return None;
    }
    // SAFETY: Caller guarantees `ptr` is non-null and points to a valid
    // NUL-terminated C string that outlives this call.
    let cstr = unsafe { CStr::from_ptr(ptr) };
    cstr.to_str().ok().map(str::to_owned)
}

fn parse_route(id: Option<&str>) -> Route {
    match id.unwrap_or("measure") {
        "boot" => Route::Boot,
        "first-run" => Route::FirstRun,
        "live-lens" => Route::LiveLens,
        "triage" => Route::Triage,
        "seal" => Route::Seal,
        "receipt" => Route::Receipt,
        "prove" => Route::Prove,
        "vault" => Route::Vault,
        "settings" => Route::Settings,
        "gallery" => Route::Gallery,
        _ => Route::Measure,
    }
}

fn parse_theme(id: Option<&str>) -> Theme {
    match id.unwrap_or("daylight") {
        "night" => Theme::Night,
        _ => Theme::Daylight,
    }
}

const fn eye_for_route(route: Route, score: u8) -> EyeState {
    match route {
        Route::FirstRun | Route::Vault => EyeState::Curious,
        Route::LiveLens | Route::Triage => EyeState::Squint,
        Route::Seal => EyeState::SealSlam,
        Route::Receipt | Route::Prove => EyeState::Proud,
        Route::Measure if score >= 50 => EyeState::Alarmed,
        Route::Measure if score >= 20 => EyeState::Squint,
        _ => EyeState::Idle,
    }
}

fn json_escape(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            other => out.push(other),
        }
    }
    out
}

/// Safe Rust implementation behind `leaklens_version`.
pub fn version_json() -> String {
    format!(
        "{{\"version\":\"{}\",\"gate_g1\":\"DEFERRED - unmeasured on device\",\"ocr_backend\":\"paddle-rten\",\"proof_label\":\"best-effort\",\"rules\":42,\"network_crates\":0}}",
        env!("CARGO_PKG_VERSION")
    )
}

/// Safe parameter bundle for [`render_route_html`].
#[derive(Debug, Clone, Copy, Default)]
pub struct RenderRequest<'a> {
    /// Route ID (defaults to `"measure"`).
    pub route_id: Option<&'a str>,
    /// Theme ID (defaults to `"daylight"`).
    pub theme_id: Option<&'a str>,
    /// Exposure score (`0..=100`).
    pub score: u8,
    /// Number of masked findings.
    pub finding_count: usize,
    /// Short lowercase hex build hash.
    pub build_hash: Option<&'a str>,
    /// SBOM dependency count.
    pub sbom_count: usize,
    /// Whether the iris wipe animation overlay is active.
    pub iris_active: bool,
    /// Relative path to `squint.css`.
    pub css_href: Option<&'a str>,
}

/// Safe Rust implementation behind `leaklens_render_route`.
pub fn render_route_html(req: RenderRequest<'_>) -> String {
    let route = parse_route(req.route_id);
    let theme = parse_theme(req.theme_id);
    let eye_state = eye_for_route(route, req.score);
    render_page(&ViewModel {
        theme,
        route,
        eye_state,
        score: req.score.min(100),
        finding_count: req.finding_count,
        build_hash: req.build_hash.unwrap_or("beta-mobile").to_string(),
        sbom_count: req.sbom_count,
        iris_active: req.iris_active,
        css_href: req.css_href.unwrap_or("squint.css").to_string(),
    })
}

const fn severity_label(severity: Severity) -> &'static str {
    match severity {
        Severity::Info => "info",
        Severity::Low => "low",
        Severity::Medium => "medium",
        Severity::High => "high",
        Severity::Critical => "critical",
    }
}

/// Safe Rust implementation behind `leaklens_scan_text`.
/// Returns masked JSON metadata only; raw secret text is never included.
pub fn scan_text_json(raw: &str) -> String {
    let input = SecretInput::new(raw.to_string());
    let result = scan(&input);
    let mut findings_json = String::from("[");
    for (idx, f) in result.findings.iter().enumerate() {
        if idx > 0 {
            findings_json.push(',');
        }
        let _ = write!(
            findings_json,
            "{{\"kind\":\"{}\",\"severity\":\"{}\",\"start\":{},\"end\":{},\"preview\":\"{}\"}}",
            json_escape(f.kind.label()),
            severity_label(f.severity),
            f.span.start,
            f.span.end,
            json_escape(&f.preview.render())
        );
    }
    findings_json.push(']');
    format!(
        "{{\"score\":{},\"band\":\"{}\",\"finding_count\":{},\"input_chars\":{},\"detector_version\":\"{}\",\"findings\":{findings_json}}}",
        result.score.value(),
        result.score.band().label(),
        result.findings.len(),
        result.input_chars,
        result.detector_version
    )
}

/// Safe Rust implementation behind `leaklens_redact_text`.
pub fn redact_text_safe(raw: &str) -> String {
    let input = SecretInput::new(raw.to_string());
    let result = scan(&input);
    let redacted = redact_text(&input, &result.findings, RedactOptions::default());
    redacted.text().to_string()
}

/// Returns a heap-allocated JSON metadata string. Free with [`leaklens_free_string`].
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn leaklens_version() -> *mut c_char {
    to_c_string(&version_json())
}

/// Renders a strict-CSP HTML document for a SQUINT route. Free with [`leaklens_free_string`].
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn leaklens_render_route(
    route_id: *const c_char,
    theme: *const c_char,
    score: u8,
    finding_count: usize,
    build_hash: *const c_char,
    sbom_count: usize,
    iris_active: u8,
    css_href: *const c_char,
) -> *mut c_char {
    let route = from_c_str(route_id);
    let theme_s = from_c_str(theme);
    let hash = from_c_str(build_hash);
    let css = from_c_str(css_href);
    let html = render_route_html(RenderRequest {
        route_id: route.as_deref(),
        theme_id: theme_s.as_deref(),
        score,
        finding_count,
        build_hash: hash.as_deref(),
        sbom_count,
        iris_active: iris_active != 0,
        css_href: css.as_deref(),
    });
    to_c_string(&html)
}

/// Scans UTF-8 text in memory and returns masked JSON summary. Free with [`leaklens_free_string`].
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn leaklens_scan_text(input: *const c_char) -> *mut c_char {
    let Some(raw) = from_c_str(input) else {
        return to_c_string(&scan_text_json(""));
    };
    to_c_string(&scan_text_json(&raw))
}

/// Redacts detected secrets in memory and returns redacted UTF-8 text. Free with [`leaklens_free_string`].
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn leaklens_redact_text(input: *const c_char) -> *mut c_char {
    let Some(raw) = from_c_str(input) else {
        return to_c_string("");
    };
    to_c_string(&redact_text_safe(&raw))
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

/// Safe parameter bundle for [`render_panel_html`].
#[derive(Debug, Clone, Copy)]
pub struct PanelRequest<'a> {
    /// Pillar name (`measure`, `seal`, or `prove`).
    pub pillar: &'a str,
    /// Theme (`daylight` or `night`).
    pub theme: &'a str,
    /// Topbar label.
    pub nav_label: &'a str,
    /// Status badge text.
    pub badge: &'a str,
    /// Hero headline text.
    pub headline: &'a str,
    /// Escaped monospace body text.
    pub body_text: &'a str,
    /// Semicolon-separated `Label|href` action pairs (e.g. `"Seal|app://action/seal;Back|app://route/measure"`).
    pub actions_pipe: &'a str,
    /// Relative path to `squint.css`.
    pub css_href: &'a str,
}

/// Renders a dynamic strict-CSP SQUINT screen with real runtime data.
pub fn render_panel_html(req: PanelRequest<'_>) -> String {
    let pillar = match req.pillar {
        "seal" => "seal",
        "prove" => "prove",
        _ => "measure",
    };
    let theme = match req.theme {
        "night" => "night",
        _ => "daylight",
    };
    let mut buttons = String::new();
    for (idx, item) in req.actions_pipe.split(';').enumerate() {
        let item = item.trim();
        if item.is_empty() {
            continue;
        }
        let (label, href) = item
            .split_once('|')
            .unwrap_or((item, "app://route/measure"));
        let safe_href = if href.starts_with("app://") {
            href
        } else {
            "app://route/measure"
        };
        let cls = if idx == 0 { "btn-primary" } else { "btn-pill" };
        let _ = write!(
            buttons,
            "<a class=\"{cls}\" href=\"{}\">{}</a>",
            escape_html(safe_href),
            escape_html(label)
        );
    }
    let panel_cls = if pillar == "seal" {
        "panel panel-hero"
    } else {
        "panel"
    };
    format!(
        "<!doctype html>\n<html lang=\"en\">\n<head>\n\
<meta charset=\"utf-8\">\n\
<meta name=\"viewport\" content=\"width=device-width,initial-scale=1,viewport-fit=cover\">\n\
<meta http-equiv=\"Content-Security-Policy\" content=\"{csp}\">\n\
<title>LeakLens — {title}</title>\n\
<link rel=\"stylesheet\" href=\"{css}\">\n\
</head>\n\
<body data-theme=\"{theme}\" data-pillar=\"{pillar}\" data-route=\"panel\">\n\
<main id=\"main-content\" class=\"app-shell\">\
<section class=\"read-band\">\
<header class=\"topbar\">\
<a class=\"brand-mark\" href=\"app://route/measure\">LeakLens / {nav}</a>\
<span class=\"topbar-actions\">\
<a class=\"icon-pill\" href=\"app://action/toggle-theme\">THEME</a>\
<a class=\"icon-pill\" href=\"app://route/settings\">SET</a>\
<span class=\"status-badge\">{badge}</span>\
</span>\
</header>\
<h1 class=\"headline-hero\">{headline}</h1>\
<div class=\"{panel_cls}\"><div class=\"detail-pre\">{body}</div></div>\
</section>\
<section class=\"control-band\">\
<div class=\"pill-row\">{buttons}</div>\
</section>\
</main>\n</body>\n</html>\n",
        csp = leaklens_app::WEBVIEW_CSP,
        title = escape_html(req.nav_label),
        css = escape_html(req.css_href),
        nav = escape_html(req.nav_label),
        badge = escape_html(req.badge),
        headline = escape_html(req.headline),
        body = escape_html(req.body_text),
    )
}

/// Renders a dynamic strict-CSP SQUINT screen. Free with [`leaklens_free_string`].
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn leaklens_render_panel(
    pillar: *const c_char,
    theme: *const c_char,
    nav_label: *const c_char,
    badge: *const c_char,
    headline: *const c_char,
    body_text: *const c_char,
    actions_pipe: *const c_char,
    css_href: *const c_char,
) -> *mut c_char {
    let pillar_s = from_c_str(pillar).unwrap_or_else(|| "measure".to_string());
    let theme_s = from_c_str(theme).unwrap_or_else(|| "daylight".to_string());
    let nav_s = from_c_str(nav_label).unwrap_or_else(|| "DETAIL".to_string());
    let badge_s = from_c_str(badge).unwrap_or_else(|| "OFFLINE".to_string());
    let headline_s = from_c_str(headline).unwrap_or_default();
    let body = from_c_str(body_text).unwrap_or_default();
    let actions = from_c_str(actions_pipe).unwrap_or_default();
    let css = from_c_str(css_href).unwrap_or_else(|| "styles/squint.css".to_string());
    to_c_string(&render_panel_html(PanelRequest {
        pillar: &pillar_s,
        theme: &theme_s,
        nav_label: &nav_s,
        badge: &badge_s,
        headline: &headline_s,
        body_text: &body,
        actions_pipe: &actions,
        css_href: &css,
    }))
}

static OCR_ENGINE: OnceLock<Result<PaddleRtenOcr, String>> = OnceLock::new();

fn ocr_engine() -> Result<&'static PaddleRtenOcr, &'static str> {
    OCR_ENGINE
        .get_or_init(|| PaddleRtenOcr::new().map_err(|err| err.to_string()))
        .as_ref()
        .map_err(String::as_str)
}

fn base64_encode(bytes: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b0 = u32::from(chunk[0]);
        let b1 = if chunk.len() > 1 {
            u32::from(chunk[1])
        } else {
            0
        };
        let b2 = if chunk.len() > 2 {
            u32::from(chunk[2])
        } else {
            0
        };
        let triple = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((triple >> 18) & 0x3f) as usize] as char);
        out.push(TABLE[((triple >> 12) & 0x3f) as usize] as char);
        if chunk.len() > 1 {
            out.push(TABLE[((triple >> 6) & 0x3f) as usize] as char);
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(TABLE[(triple & 0x3f) as usize] as char);
        } else {
            out.push('=');
        }
    }
    out
}

fn parse_rects_csv(csv: &str) -> Vec<PixelRect> {
    let mut rects = Vec::new();
    for entry in csv.split(';') {
        let parts: Vec<&str> = entry
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .collect();
        if parts.len() != 4 {
            continue;
        }
        if let (Ok(x), Ok(y), Ok(w), Ok(h)) = (
            parts[0].parse::<f32>(),
            parts[1].parse::<f32>(),
            parts[2].parse::<f32>(),
            parts[3].parse::<f32>(),
        ) && w > 0.0
            && h > 0.0
        {
            rects.push(PixelRect {
                x,
                y,
                width: w,
                height: h,
            });
        }
    }
    rects
}

#[allow(unsafe_code)]
const fn slice_from_raw<'a>(ptr: *const u8, len: usize) -> Option<&'a [u8]> {
    if ptr.is_null() || len == 0 {
        return None;
    }
    // SAFETY: Caller guarantees `ptr` is valid for reads of `len` bytes for the
    // duration of this call.
    Some(unsafe { std::slice::from_raw_parts(ptr, len) })
}

/// Runs embedded `paddle-rten` OCR + core secret scan on an in-memory RGB8 buffer.
/// Never persists pixels or exposes raw recognized text.
pub fn scan_rgb_json(width: u32, height: u32, rgb: &[u8]) -> String {
    let expected = (width as usize)
        .saturating_mul(height as usize)
        .saturating_mul(3);
    if width == 0 || height == 0 || rgb.len() != expected {
        return "{\"error\":\"invalid_rgb_buffer\",\"score\":0,\"finding_count\":0,\"line_count\":0,\"ocr_backend\":\"paddle-rten\",\"ocr_latency_ms\":0,\"rects\":[],\"findings\":[]}".to_string();
    }
    let started = Instant::now();
    let engine = match ocr_engine() {
        Ok(e) => e,
        Err(msg) => {
            return format!(
                "{{\"error\":\"{}\",\"score\":0,\"finding_count\":0,\"line_count\":0,\"ocr_backend\":\"paddle-rten\",\"ocr_latency_ms\":0,\"rects\":[],\"findings\":[]}}",
                json_escape(msg)
            );
        }
    };
    let output = match engine.recognize_regions(width, height, rgb) {
        Ok(out) => out,
        Err(err) => {
            return format!(
                "{{\"error\":\"{}\",\"score\":0,\"finding_count\":0,\"line_count\":0,\"ocr_backend\":\"paddle-rten\",\"ocr_latency_ms\":0,\"rects\":[],\"findings\":[]}}",
                json_escape(&err.to_string())
            );
        }
    };
    let latency_ms = started.elapsed().as_millis();
    let scan_res = scan(output.text.as_secret_input());

    let mut rects_json = String::from("[");
    let mut findings_json = String::from("[");
    let mut rect_count = 0_usize;
    for line in &output.lines {
        let line_scan = scan(&line.text);
        if line_scan.has_findings() {
            if rect_count > 0 {
                rects_json.push(',');
            }
            let _ = write!(
                rects_json,
                "{{\"x\":{:.1},\"y\":{:.1},\"width\":{:.1},\"height\":{:.1}}}",
                line.rect.x, line.rect.y, line.rect.width, line.rect.height
            );
            rect_count += 1;
        }
    }
    rects_json.push(']');

    for (idx, f) in scan_res.findings.iter().enumerate() {
        if idx > 0 {
            findings_json.push(',');
        }
        let _ = write!(
            findings_json,
            "{{\"kind\":\"{}\",\"severity\":\"{}\",\"start\":{},\"end\":{},\"preview\":\"{}\"}}",
            json_escape(f.kind.label()),
            severity_label(f.severity),
            f.span.start,
            f.span.end,
            json_escape(&f.preview.render())
        );
    }
    findings_json.push(']');

    format!(
        "{{\"score\":{},\"band\":\"{}\",\"finding_count\":{},\"line_count\":{},\"ocr_backend\":\"paddle-rten\",\"ocr_latency_ms\":{latency_ms},\"rects\":{rects_json},\"findings\":{findings_json}}}",
        scan_res.score.value(),
        scan_res.score.band().label(),
        scan_res.findings.len(),
        output.lines.len(),
    )
}

/// Safe parameter bundle for [`seal_rgb_json`].
#[derive(Debug, Clone, Copy)]
pub struct SealRgbRequest<'a> {
    /// Image width in pixels.
    pub width: u32,
    /// Image height in pixels.
    pub height: u32,
    /// Raw RGB8 source pixels (in memory only).
    pub rgb: &'a [u8],
    /// Semicolon-separated `x,y,w,h` redaction bars (empty auto-detects secret lines).
    pub rects_csv: &'a str,
    /// Optional platform-native second-opinion OCR surviving finding count.
    pub second_opinion_findings: Option<usize>,
    /// Optional second-opinion OCR provider identifier.
    pub second_opinion_provider: Option<&'a str>,
    /// Application build hash for the receipt.
    pub build_hash: &'a str,
    /// UTC timestamp string for the receipt.
    pub timestamp_utc: &'a str,
}

/// Burns opaque ink bars onto RGB8 pixels and emits a metadata-free PNG.
///
/// Runs primary OCR re-scan, optional second-opinion OCR count, and pixel
/// residual check, returning base64 PNG plus `"best-effort"` proof and receipt JSON.
pub fn seal_rgb_json(req: SealRgbRequest<'_>) -> String {
    let expected = (req.width as usize)
        .saturating_mul(req.height as usize)
        .saturating_mul(3);
    if req.width == 0 || req.height == 0 || req.rgb.len() != expected {
        return "{\"error\":\"invalid_rgb_buffer\",\"proof_passed\":false,\"proof_label\":\"best-effort\"}".to_string();
    }
    let mut boxes = parse_rects_csv(req.rects_csv);
    if boxes.is_empty()
        && let Ok(engine) = ocr_engine()
        && let Ok(out) = engine.recognize_regions(req.width, req.height, req.rgb)
    {
        for line in &out.lines {
            if scan(&line.text).has_findings() {
                boxes.push(line.rect);
            }
        }
    }
    let sealed_rgb = seal_rgb_with_bars(req.width, req.height, req.rgb, &boxes, 3.0);
    let residual = residual_contrast_check(req.width, req.height, &sealed_rgb, &boxes);
    let surviving_primary = ocr_engine().map_or(0, |engine| {
        engine
            .recognize_regions(req.width, req.height, &sealed_rgb)
            .map_or(0, |out| scan(out.text.as_secret_input()).findings.len())
    });
    let proof = evaluate_redaction_proof_with_second_opinion(
        surviving_primary,
        req.second_opinion_findings,
        req.second_opinion_provider,
        &residual,
    );
    let receipt = build_receipt(
        req.rgb,
        &sealed_rgb,
        boxes.len(),
        boxes.len(),
        &proof,
        req.build_hash,
        req.timestamp_utc,
    );
    let png_b64 = reencode_metadata_free_png(req.width, req.height, &sealed_rgb)
        .map_or_else(String::new, |png| base64_encode(&png));
    let second_count = proof
        .second_opinion_findings
        .map_or_else(|| "null".to_string(), |c| c.to_string());
    let second_prov = proof
        .second_opinion_provider
        .as_deref()
        .map_or_else(|| "null".to_string(), |p| format!("\"{}\"", json_escape(p)));
    format!(
        "{{\"proof_passed\":{},\"proof_label\":\"{}\",\"disclosure\":\"{}\",\"surviving_ocr_findings\":{},\"second_opinion_findings\":{second_count},\"second_opinion_provider\":{second_prov},\"residual_pixel_boxes\":{},\"bar_count\":{},\"input_sha256\":\"{}\",\"output_sha256\":\"{}\",\"metadata_free_png_b64\":\"{png_b64}\"}}",
        proof.passed,
        proof.label,
        json_escape(proof.disclosure),
        proof.surviving_ocr_findings,
        proof.residual_pixel_boxes,
        receipt.bar_count,
        receipt.input_sha256,
        receipt.output_sha256,
    )
}

/// Safe parameter bundle for [`export_device_check_text`].
#[derive(Debug, Clone, Copy)]
pub struct DeviceCheckMeta<'a> {
    /// Measured preview p50 FPS.
    pub preview_fps_p50: f32,
    /// Measured preview p95 FPS.
    pub preview_fps_p95: f32,
    /// Percent of animation frames over 20 ms.
    pub jank_over_20ms_pct: f32,
    /// Measured OCR p50 latency in ms.
    pub ocr_p50_ms: f32,
    /// Measured OCR p95 latency in ms.
    pub ocr_p95_ms: f32,
    /// Whether thermal collapse occurred.
    pub thermal_collapse: bool,
    /// Non-secret device model label.
    pub device_model: &'a str,
    /// OS version string.
    pub os_version: &'a str,
    /// CPU ABI list.
    pub abi: &'a str,
    /// App build hash/tag.
    pub build_hash: &'a str,
}

/// Formats a shareable counts-only Device Check report (never raw secrets).
pub fn export_device_check_text(meta: DeviceCheckMeta<'_>) -> String {
    let report = DeviceCheckReport {
        preview_fps_p50: meta.preview_fps_p50,
        preview_fps_p95: meta.preview_fps_p95,
        jank_over_20ms_pct: meta.jank_over_20ms_pct,
        ocr_latency_p50_ms: meta.ocr_p50_ms,
        ocr_latency_p95_ms: meta.ocr_p95_ms,
        thermal_collapse: meta.thermal_collapse,
    };
    let bar = if report.meets_g1_bar() {
        "MEETS_PROPOSED_G1_BAR (submit with >=30 real-photo OCR eval to close G1)"
    } else {
        "BELOW_PROPOSED_G1_BAR"
    };
    format!(
        "LeakLens Device Check Report (counts only)\n\
============================================\n\
Build: {}\n\
Device: {}\n\
OS: {}\n\
ABI: {}\n\
OCR Backend: paddle-rten (ppocrv6-tiny, Apache-2.0)\n\
\n\
preview_fps_p50: {:.1}\n\
preview_fps_p95: {:.1}\n\
jank_over_20ms_pct: {:.2}\n\
ocr_latency_p50_ms: {:.1}\n\
ocr_latency_p95_ms: {:.1}\n\
thermal_collapse: {}\n\
\n\
Candidate Bar Result: {bar}\n\
Gate G1 Status: DEFERRED - unmeasured on device until maintainer reviews real-device evidence.\n\
Privacy: This report contains numeric measurements and device metadata only (no images, no text, no secrets).\n",
        meta.build_hash,
        meta.device_model,
        meta.os_version,
        meta.abi,
        meta.preview_fps_p50,
        meta.preview_fps_p95,
        meta.jank_over_20ms_pct,
        meta.ocr_p50_ms,
        meta.ocr_p95_ms,
        meta.thermal_collapse,
    )
}

/// Runs embedded `paddle-rten` OCR + core secret scan on RGB8 bytes. Free with [`leaklens_free_string`].
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn leaklens_scan_rgb(
    width: u32,
    height: u32,
    rgb_ptr: *const u8,
    rgb_len: usize,
) -> *mut c_char {
    let Some(rgb) = slice_from_raw(rgb_ptr, rgb_len) else {
        return to_c_string(
            "{\"error\":\"null_rgb_buffer\",\"score\":0,\"finding_count\":0,\"line_count\":0,\"ocr_backend\":\"paddle-rten\",\"ocr_latency_ms\":0,\"rects\":[],\"findings\":[]}",
        );
    };
    to_c_string(&scan_rgb_json(width, height, rgb))
}

/// Seals RGB8 pixels with opaque bars and returns metadata-free PNG + best-effort receipt JSON.
/// Free with [`leaklens_free_string`].
#[allow(unsafe_code, clippy::too_many_arguments)]
#[unsafe(no_mangle)]
pub extern "C" fn leaklens_seal_rgb(
    width: u32,
    height: u32,
    rgb_ptr: *const u8,
    rgb_len: usize,
    rects_csv: *const c_char,
    second_opinion_findings: i32,
    second_opinion_provider: *const c_char,
    build_hash: *const c_char,
    timestamp_utc: *const c_char,
) -> *mut c_char {
    let Some(rgb) = slice_from_raw(rgb_ptr, rgb_len) else {
        return to_c_string(
            "{\"error\":\"null_rgb_buffer\",\"proof_passed\":false,\"proof_label\":\"best-effort\"}",
        );
    };
    let rects = from_c_str(rects_csv).unwrap_or_default();
    let second_count = usize::try_from(second_opinion_findings).ok();
    let second_provider = from_c_str(second_opinion_provider).filter(|s| !s.is_empty());
    let hash = from_c_str(build_hash).unwrap_or_else(|| "beta-mobile".to_string());
    let ts = from_c_str(timestamp_utc).unwrap_or_else(|| "unknown".to_string());
    to_c_string(&seal_rgb_json(SealRgbRequest {
        width,
        height,
        rgb,
        rects_csv: &rects,
        second_opinion_findings: second_count,
        second_opinion_provider: second_provider.as_deref(),
        build_hash: &hash,
        timestamp_utc: &ts,
    }))
}

/// Formats a shareable counts-only Device Check text report. Free with [`leaklens_free_string`].
#[allow(unsafe_code, clippy::too_many_arguments)]
#[unsafe(no_mangle)]
pub extern "C" fn leaklens_export_device_check_text(
    preview_fps_p50: f32,
    preview_fps_p95: f32,
    jank_over_20ms_pct: f32,
    ocr_p50_ms: f32,
    ocr_p95_ms: f32,
    thermal_collapse: u8,
    device_model: *const c_char,
    os_version: *const c_char,
    abi: *const c_char,
    build_hash: *const c_char,
) -> *mut c_char {
    let model = from_c_str(device_model).unwrap_or_else(|| "unknown".to_string());
    let os = from_c_str(os_version).unwrap_or_else(|| "unknown".to_string());
    let abi_s = from_c_str(abi).unwrap_or_else(|| "unknown".to_string());
    let hash = from_c_str(build_hash).unwrap_or_else(|| "beta-mobile".to_string());
    to_c_string(&export_device_check_text(DeviceCheckMeta {
        preview_fps_p50,
        preview_fps_p95,
        jank_over_20ms_pct,
        ocr_p50_ms,
        ocr_p95_ms,
        thermal_collapse: thermal_collapse != 0,
        device_model: &model,
        os_version: &os,
        abi: &abi_s,
        build_hash: &hash,
    }))
}

/// Frees a UTF-8 C string returned by any `leaklens_*` function. Safe with NULL.
///
/// # Safety
/// `ptr` must be either null or a pointer previously returned by a `leaklens_*`
/// function in this crate, and must not be freed more than once.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn leaklens_free_string(ptr: *mut c_char) {
    if ptr.is_null() {
        return;
    }
    // SAFETY: Caller upholds the safety contract above; `ptr` came from `CString::into_raw`.
    unsafe {
        drop(CString::from_raw(ptr));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_json_discloses_deferred_g1() {
        let v = version_json();
        assert!(v.contains("DEFERRED - unmeasured on device"));
        assert!(v.contains("best-effort"));
    }

    #[test]
    fn render_route_html_has_strict_csp() {
        let html = render_route_html(RenderRequest {
            route_id: Some("seal"),
            theme_id: Some("night"),
            score: 42,
            finding_count: 2,
            build_hash: Some("beta-test"),
            sbom_count: 177,
            iris_active: false,
            css_href: Some("squint.css"),
        });
        assert!(html.contains("default-src 'none'"));
        assert!(html.contains("data-pillar=\"seal\""));
        assert!(html.contains("data-theme=\"night\""));
        assert!(html.contains("squint.css"));
    }

    #[test]
    fn scan_never_leaks_raw_secret_and_redact_masks_it() {
        let fake_aws = ["AKIA", "IOSFODNN7EXAMPLE"].concat();
        let sample = format!("token={fake_aws}");
        let json = scan_text_json(&sample);
        assert!(!json.contains(&fake_aws));
        assert!(json.contains("\"finding_count\":1"));

        let redacted = redact_text_safe(&sample);
        assert!(!redacted.contains(&fake_aws));
        assert!(redacted.contains("XXXX"));
    }

    #[test]
    fn render_panel_html_escapes_and_blocks_non_app_links() {
        let html = render_panel_html(PanelRequest {
            pillar: "prove",
            theme: "daylight",
            nav_label: "AIRPLANE",
            badge: "OFFLINE",
            headline: "Flip airplane mode.",
            body_text: "<b>no xss</b>",
            actions_pipe: "Refresh|app://action/airplane-test;Bad|https://evil.example",
            css_href: "styles/squint.css",
        });
        assert!(html.contains("&lt;b&gt;no xss&lt;/b&gt;"));
        assert!(html.contains("href=\"app://action/airplane-test\""));
        assert!(!html.contains("evil.example"));
    }

    #[test]
    fn device_check_export_is_counts_only_and_keeps_deferred_status() {
        let report = export_device_check_text(DeviceCheckMeta {
            preview_fps_p50: 29.4,
            preview_fps_p95: 22.1,
            jank_over_20ms_pct: 1.4,
            ocr_p50_ms: 210.0,
            ocr_p95_ms: 480.0,
            thermal_collapse: false,
            device_model: "TestPhone",
            os_version: "Android 14",
            abi: "arm64-v8a",
            build_hash: "v0.1.0-beta.6",
        });
        assert!(report.contains("preview_fps_p50: 29.4"));
        assert!(report.contains("MEETS_PROPOSED_G1_BAR"));
        assert!(report.contains("DEFERRED"));
        assert!(report.contains("no images, no text, no secrets"));
    }

    #[test]
    fn scan_rgb_and_seal_rgb_reject_invalid_buffers_safely() {
        let bad_scan = scan_rgb_json(0, 0, &[]);
        assert!(bad_scan.contains("invalid_rgb_buffer"));
        let bad_seal = seal_rgb_json(SealRgbRequest {
            width: 4,
            height: 4,
            rgb: &[0; 3],
            rects_csv: "",
            second_opinion_findings: None,
            second_opinion_provider: None,
            build_hash: "b6",
            timestamp_utc: "2026-12-24T00:00Z",
        });
        assert!(bad_seal.contains("invalid_rgb_buffer"));
        assert!(bad_seal.contains("best-effort"));
    }

    #[test]
    #[allow(unsafe_code)]
    fn c_abi_roundtrip_and_null_free() {
        let ptr = leaklens_version();
        assert!(!ptr.is_null());
        let text = from_c_str(ptr).unwrap_or_default();
        assert!(text.contains("paddle-rten"));
        // SAFETY: `ptr` was returned by `leaklens_version` and freed once; null is allowed.
        unsafe {
            leaklens_free_string(ptr);
            leaklens_free_string(ptr::null_mut());
        }
    }
}
