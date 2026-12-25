//! Automated policy gates run inside `cargo xtask verify`.
//!
//! Enforces:
//! - `motion.toml` covers every app route and CSS animations stay
//!   compositor-only with token-backed durations/easings and press feedback.
//! - `features.toml` never marks device-dependent features `stable` without
//!   recorded device evidence (Gate G1 is DEFERRED).
//! - Default release graph for `leaklens-ocr` does not pull `ocrs`
//!   (CC BY-SA 4.0 weights stay out of release builds).

use anyhow::{Context, Result, bail};
use leaklens_app::motion::Route;
use serde::Deserialize;
use std::collections::HashSet;
use std::fs;
use std::path::Path;
use std::process::Command;

#[derive(Deserialize)]
struct MotionManifest {
    entry: Vec<MotionEntry>,
}

#[derive(Deserialize)]
struct MotionEntry {
    id: String,
    kind: String,
    duration: String,
    easing: String,
    reduced_motion: String,
}

#[derive(Deserialize)]
struct FeatureManifest {
    feature: Vec<FeatureEntry>,
}

#[derive(Deserialize)]
struct FeatureEntry {
    id: String,
    status: String,
    #[serde(default)]
    evidence: Vec<String>,
}

const FORBIDDEN_ANIM_PROPS: [&str; 6] = ["width", "height", "top", "left", "margin", "padding"];
const PRIMARY_CONTROLS: [&str; 5] = [
    ".btn-pill:active",
    ".btn-square:active",
    ".btn-primary:active",
    ".btn-ring-core:active",
    ".toggle-btn:active",
];
const DEVICE_DEPENDENT_FEATURES: [&str; 5] = ["P0.3", "P0.4", "P0.7", "P0.8", "P1.10"];

/// Runs all policy gates on the workspace.
pub fn run_all(root: &Path) -> Result<()> {
    check_motion_gate(root)?;
    check_features_gate(root)?;
    check_js_runtime_gate(root)?;
    check_actions_gate(root)?;
    check_contrast_gate()?;
    check_no_legacy_ocrs_in_default(root)?;
    Ok(())
}

/// Validates the audited local JS runtime (`assets/js/app.js`) per ADR-0015.
pub fn check_js_runtime_gate(root: &Path) -> Result<()> {
    let path = root.join("assets").join("js").join("app.js");
    let raw =
        fs::read_to_string(&path).with_context(|| format!("cannot read {}", path.display()))?;
    let lines = raw.lines().count();
    if lines > 400 {
        bail!("assets/js/app.js is {lines} lines (ADR-0015 Path B cap is 400 lines)");
    }
    let forbidden = [
        "fetch(",
        "XMLHttpRequest",
        "WebSocket",
        "EventSource",
        "sendBeacon",
        "eval(",
        "new Function",
    ];
    for pat in forbidden {
        if raw.contains(pat) {
            bail!("assets/js/app.js contains forbidden token '{pat}'");
        }
    }
    for (i, line) in raw.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.starts_with('*') || trimmed.starts_with("/*") || trimmed.starts_with("//") {
            continue;
        }
        let without_svg_ns = trimmed.replace("http://www.w3.org/2000/svg", "");
        if without_svg_ns.contains("http://") || without_svg_ns.contains("https://") {
            bail!("assets/js/app.js line {} references a remote URL", i + 1);
        }
    }
    println!("gate js-runtime: OK ({lines}/400 lines, zero network APIs)");
    Ok(())
}

#[derive(Deserialize)]
struct ActionsManifest {
    action: Vec<ActionEntry>,
}

#[derive(Deserialize)]
struct ActionEntry {
    id: String,
    handler: String,
    expected_result: String,
    test: String,
}

/// Validates `actions.toml` covers every interactive `data-action` in `assets/js/app.js`.
pub fn check_actions_gate(root: &Path) -> Result<()> {
    let path = root.join("actions.toml");
    let raw =
        fs::read_to_string(&path).with_context(|| format!("cannot read {}", path.display()))?;
    let manifest: ActionsManifest =
        toml::from_str(&raw).with_context(|| "invalid actions.toml syntax")?;
    let mut ids: HashSet<&str> = HashSet::new();
    for entry in &manifest.action {
        if entry.handler.trim().is_empty()
            || entry.expected_result.trim().is_empty()
            || entry.test.trim().is_empty()
        {
            bail!(
                "actions.toml entry '{}' must declare non-empty handler, expected_result, and test",
                entry.id
            );
        }
        ids.insert(entry.id.as_str());
    }

    let js = fs::read_to_string(root.join("assets").join("js").join("app.js"))?;
    let marker = "\"data-action\": \"";
    let mut rest = js.as_str();
    while let Some(idx) = rest.find(marker) {
        let after = &rest[idx + marker.len()..];
        let Some(end) = after.find('"') else {
            break;
        };
        let action_id = &after[..end];
        rest = &after[end + 1..];
        // Dynamic prefixes ("toggle-", "theme-") are expanded explicitly below.
        if action_id == "toggle-" || action_id == "theme-" {
            continue;
        }
        if !ids.contains(action_id) {
            bail!("actions.toml missing entry for data-action '{action_id}' in assets/js/app.js");
        }
    }
    for dynamic in [
        "theme-system",
        "theme-daylight",
        "theme-night",
        "toggle-reducedMotion",
        "toggle-actionsAsList",
        "toggle-localSound",
        "toggle-piiPack",
        "toggle-secondOpinionOcr",
    ] {
        if !ids.contains(dynamic) {
            bail!("actions.toml missing dynamic action '{dynamic}'");
        }
    }
    println!(
        "gate actions: OK ({} actions mapped)",
        manifest.action.len()
    );
    Ok(())
}

/// Numerically verifies WCAG AA (>= 4.5:1) contrast for all pillar × theme pairs.
pub fn check_contrast_gate() -> Result<()> {
    let pairs = [
        ("daylight/measure", "#111110", "#FF4B1F"),
        ("daylight/seal", "#F2EEE6", "#1F3BFF"),
        ("daylight/prove", "#111110", "#BFF3D2"),
        ("night/measure", "#FF4B1F", "#0E0E0D"),
        ("night/seal", "#5C73FF", "#0E0E0D"),
        ("night/prove", "#BFF3D2", "#0E0E0D"),
        ("night/body", "#F2EEE6", "#0E0E0D"),
        ("panel/bone", "#111110", "#F2EEE6"),
    ];
    for (name, fg, bg) in pairs {
        let ratio = contrast_ratio(fg, bg)?;
        if ratio < 4.5 {
            bail!("contrast gate failed for {name}: {ratio:.2}:1 (< 4.5:1 AA)");
        }
    }
    println!(
        "gate contrast: OK ({} pillar/theme pairs >= 4.5:1 AA)",
        pairs.len()
    );
    Ok(())
}

fn contrast_ratio(fg: &str, bg: &str) -> Result<f64> {
    let l1 = relative_luminance(fg)?;
    let l2 = relative_luminance(bg)?;
    let (hi, lo) = if l1 >= l2 { (l1, l2) } else { (l2, l1) };
    Ok((hi + 0.05) / (lo + 0.05))
}

fn relative_luminance(hex: &str) -> Result<f64> {
    let h = hex.trim_start_matches('#');
    if h.len() != 6 {
        bail!("invalid hex color '{hex}'");
    }
    let ch = |range| -> Result<f64> {
        let v = f64::from(u8::from_str_radix(&h[range], 16)?);
        let s = v / 255.0;
        Ok(if s <= 0.03928 {
            s / 12.92
        } else {
            ((s + 0.055) / 1.055).powf(2.4)
        })
    };
    Ok(0.0722_f64.mul_add(ch(4..6)?, 0.7152_f64.mul_add(ch(2..4)?, 0.2126 * ch(0..2)?)))
}

/// Validates `motion.toml` completeness and `assets/styles/squint.css` rules.
pub fn check_motion_gate(root: &Path) -> Result<()> {
    let motion_path = root.join("motion.toml");
    let raw = fs::read_to_string(&motion_path)
        .with_context(|| format!("cannot read {}", motion_path.display()))?;
    let manifest: MotionManifest =
        toml::from_str(&raw).with_context(|| "invalid motion.toml syntax")?;
    let ids: HashSet<&str> = manifest
        .entry
        .iter()
        .filter(|e| e.kind == "route")
        .map(|e| e.id.as_str())
        .collect();
    for route in Route::ALL {
        if !ids.contains(route.id()) {
            bail!("motion.toml missing route entry for '{}'", route.id());
        }
    }
    for entry in &manifest.entry {
        if !entry.duration.starts_with("--dur-") {
            bail!(
                "motion.toml entry '{}' uses non-token duration '{}'",
                entry.id,
                entry.duration
            );
        }
        if !entry.easing.starts_with("--ease-") && !entry.easing.starts_with("--spring-") {
            bail!(
                "motion.toml entry '{}' uses non-token easing '{}'",
                entry.id,
                entry.easing
            );
        }
        if entry.reduced_motion.trim().is_empty() {
            bail!(
                "motion.toml entry '{}' must declare reduced_motion alternative",
                entry.id
            );
        }
    }

    let css_path = root.join("assets").join("styles").join("squint.css");
    let css = fs::read_to_string(&css_path)
        .with_context(|| format!("cannot read {}", css_path.display()))?;
    check_css_compositor_and_tokens(&css)?;
    for selector in PRIMARY_CONTROLS {
        if !css.contains(selector) {
            bail!("squint.css missing press feedback selector '{selector}'");
        }
    }
    if css.contains("http://") || css.contains("https://") {
        bail!("squint.css must not reference remote URLs");
    }
    println!("gate motion: OK ({} entries)", manifest.entry.len());
    Ok(())
}

fn check_css_compositor_and_tokens(css: &str) -> Result<()> {
    // Strip CSS comments before scanning.
    let mut cleaned = String::with_capacity(css.len());
    let mut rest = css;
    while let Some(start) = rest.find("/*") {
        cleaned.push_str(&rest[..start]);
        if let Some(end) = rest[start + 2..].find("*/") {
            rest = &rest[start + 2 + end + 2..];
        } else {
            rest = "";
        }
    }
    cleaned.push_str(rest);

    // Check every @keyframes block contains no forbidden layout properties.
    let mut scan = cleaned.as_str();
    while let Some(idx) = scan.find("@keyframes") {
        let after = &scan[idx..];
        let Some(open) = after.find('{') else {
            bail!("malformed @keyframes block in squint.css");
        };
        let mut depth = 0_usize;
        let mut close = None;
        for (i, ch) in after[open..].char_indices() {
            match ch {
                '{' => depth += 1,
                '}' => {
                    depth = depth.saturating_sub(1);
                    if depth == 0 {
                        close = Some(open + i);
                        break;
                    }
                }
                _ => {}
            }
        }
        let end = close.context("unclosed @keyframes block in squint.css")?;
        let block = &after[open + 1..end];
        for prop in FORBIDDEN_ANIM_PROPS {
            if has_css_property(block, prop) {
                bail!("@keyframes animates forbidden layout property '{prop}'");
            }
        }
        scan = &after[end + 1..];
    }

    // Check every transition/animation declaration references CSS tokens.
    for (lineno, line) in cleaned.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.starts_with("transition:") {
            let val = trimmed.trim_start_matches("transition:").trim();
            for prop in FORBIDDEN_ANIM_PROPS {
                let prefix = format!("{prop} ");
                if val.starts_with(&prefix) || val.contains(&format!(", {prefix}")) {
                    bail!(
                        "squint.css line {}: transition animates layout property '{prop}'",
                        lineno + 1
                    );
                }
            }
            if val.contains("all ") || val.starts_with("all;") {
                bail!(
                    "squint.css line {}: transition: all is forbidden",
                    lineno + 1
                );
            }
            if !val.contains("var(--dur-")
                || !val.contains("var(--ease-") && !val.contains("var(--spring-")
            {
                bail!(
                    "squint.css line {}: transition must use --dur-* and --ease-*/--spring-* tokens",
                    lineno + 1
                );
            }
        } else if trimmed.starts_with("animation:") {
            let val = trimmed.trim_start_matches("animation:").trim();
            if val != "none;"
                && (!val.contains("var(--dur-")
                    || !val.contains("var(--ease-") && !val.contains("var(--spring-"))
            {
                bail!(
                    "squint.css line {}: animation must use --dur-* and --ease-*/--spring-* tokens",
                    lineno + 1
                );
            }
        } else if trimmed.starts_with("transition-duration:") && !trimmed.contains("var(--dur-") {
            bail!(
                "squint.css line {}: transition-duration must use --dur-* token",
                lineno + 1
            );
        } else if trimmed.starts_with("animation-duration:") && !trimmed.contains("var(--dur-") {
            bail!(
                "squint.css line {}: animation-duration must use --dur-* token",
                lineno + 1
            );
        }
    }

    check_css_tokens(&cleaned)
}

fn check_css_tokens(cleaned: &str) -> Result<()> {
    // Enforce raw hex only inside :root, allowed radii, and token-only fonts.
    let mut in_root = false;
    let mut in_font_face = false;
    for (lineno, line) in cleaned.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.starts_with(":root") {
            in_root = true;
        } else if trimmed.starts_with("@font-face") {
            in_font_face = true;
        }
        if !in_root && !in_font_face && contains_raw_hex(trimmed) {
            bail!(
                "squint.css line {}: raw hex color outside :root ('{trimmed}')",
                lineno + 1
            );
        }
        if trimmed.starts_with("border-radius:") {
            let val = trimmed
                .trim_start_matches("border-radius:")
                .trim()
                .trim_end_matches(';');
            let allowed = [
                "0",
                "0px",
                "16px",
                "20px",
                "9999px",
                "50%",
                "28px",
                "var(--radius-square)",
                "var(--radius-btn)",
                "var(--radius-card)",
                "var(--radius-pill)",
                "var(--radius-circle)",
                "var(--radius-sheet)",
            ];
            if !allowed.contains(&val) {
                bail!(
                    "squint.css line {}: forbidden border-radius '{val}'",
                    lineno + 1
                );
            }
        }
        if !in_root && !in_font_face && trimmed.starts_with("font-family:") {
            let val = trimmed.trim_start_matches("font-family:").trim();
            if !val.starts_with("var(--font-") {
                bail!(
                    "squint.css line {}: font-family must use a --font-* token ('{val}')",
                    lineno + 1
                );
            }
        }
        if trimmed.contains('}') {
            in_root = false;
            in_font_face = false;
        }
    }
    Ok(())
}

fn contains_raw_hex(line: &str) -> bool {
    let bytes = line.as_bytes();
    for (i, &b) in bytes.iter().enumerate() {
        if b == b'#' {
            let hex_len = bytes[i + 1..]
                .iter()
                .take_while(|c| c.is_ascii_hexdigit())
                .count();
            if hex_len == 3 || hex_len == 6 || hex_len == 8 {
                return true;
            }
        }
    }
    false
}

fn has_css_property(block: &str, prop: &str) -> bool {
    for part in block.split([';', '{', '}']) {
        if let Some((name, _)) = part.split_once(':')
            && name.trim().eq_ignore_ascii_case(prop)
        {
            return true;
        }
    }
    false
}

/// Ensures device-dependent features cannot be marked `stable` while Gate G1 is deferred.
pub fn check_features_gate(root: &Path) -> Result<()> {
    let path = root.join("features.toml");
    let raw =
        fs::read_to_string(&path).with_context(|| format!("cannot read {}", path.display()))?;
    let manifest: FeatureManifest =
        toml::from_str(&raw).with_context(|| "invalid features.toml syntax")?;
    for entry in &manifest.feature {
        if DEVICE_DEPENDENT_FEATURES.contains(&entry.id.as_str())
            && entry.status.eq_ignore_ascii_case("stable")
        {
            let has_device_evidence = entry
                .evidence
                .iter()
                .any(|e| e.contains("device-measured") || e.contains("g1-device"));
            if !has_device_evidence {
                bail!(
                    "features.toml: feature '{}' cannot be 'stable' while Gate G1 is deferred without device evidence",
                    entry.id
                );
            }
        }
    }
    println!("gate features: OK ({} features)", manifest.feature.len());
    Ok(())
}

/// Verifies default build of `leaklens-ocr` does not depend on `ocrs`.
pub fn check_no_legacy_ocrs_in_default(root: &Path) -> Result<()> {
    let output = Command::new("cargo")
        .args(["tree", "-p", "leaklens-ocr", "-e", "normal"])
        .current_dir(root)
        .output()
        .context("failed to run cargo tree -p leaklens-ocr")?;
    if !output.status.success() {
        bail!("cargo tree -p leaklens-ocr failed");
    }
    let text = String::from_utf8(output.stdout).context("cargo tree output not UTF-8")?;
    if text.lines().any(|line| line.contains(" ocrs v")) {
        bail!("default leaklens-ocr dependency graph must not include legacy `ocrs`");
    }
    println!("gate ocr-default: OK (no legacy `ocrs` / CC BY-SA weights)");
    Ok(())
}
