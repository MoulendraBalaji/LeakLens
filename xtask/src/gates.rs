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
    check_no_legacy_ocrs_in_default(root)?;
    Ok(())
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
    Ok(())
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
