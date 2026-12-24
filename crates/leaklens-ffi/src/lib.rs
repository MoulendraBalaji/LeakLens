//! Minimal C-ABI boundary for native Android and iOS shells.
//!
//! All detection, redaction, scoring, and SQUINT HTML/SVG rendering remain in
//! safe Rust crates (`#![forbid(unsafe_code)]`). Only the `extern "C"` pointer
//! conversions in this crate use `unsafe`, each documented with its safety
//! invariant and recorded in `docs/UNSAFE.md` and `ADR-0014`.

use leaklens_app::motion::{EyeState, Route};
use leaklens_app::render::{ViewModel, render_page};
use leaklens_app::theme::Theme;
use leaklens_core::finding::Severity;
use leaklens_core::redaction::{RedactOptions, redact_text};
use leaklens_core::scan::scan;
use leaklens_core::secret::SecretInput;
use std::ffi::{CStr, CString, c_char};
use std::fmt::Write;
use std::ptr;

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
