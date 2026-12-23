//! Generators for `FEATURES.md`, `DETECTORS.md`, `CycloneDX` SBOM, and SHA-256 sums.

use anyhow::{Context, Result};
use leaklens_core::rules_extra::RULE_CATALOG;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::fmt::Write;
use std::fs;
use std::path::Path;
use std::process::Command;

#[derive(Deserialize)]
struct FeatureManifest {
    feature: Vec<FeatureEntry>,
}

#[derive(Deserialize)]
struct FeatureEntry {
    id: String,
    name: String,
    verb: String,
    status: String,
    acceptance: String,
    #[serde(default)]
    evidence: Vec<String>,
}

/// Regenerates `FEATURES.md` and `DETECTORS.md` from source-of-truth definitions.
pub fn generate_docs(root: &Path) -> Result<()> {
    let raw =
        fs::read_to_string(root.join("features.toml")).context("cannot read features.toml")?;
    let manifest: FeatureManifest = toml::from_str(&raw).context("cannot parse features.toml")?;
    let mut features_md = String::from(
        "# Features Ledger (Generated from `features.toml`)\n\n\
**Gate G1 Status:** `DEFERRED – unmeasured on device`\n\n\
| ID | Pillar | Feature | Status | Acceptance | Evidence |\n\
|---|---|---|---|---|---|\n",
    );
    for f in &manifest.feature {
        let ev = if f.evidence.is_empty() {
            "—".to_string()
        } else {
            f.evidence.join(", ")
        };
        let _ = writeln!(
            features_md,
            "| `{}` | `{}` | {} | `{}` | {} | {} |",
            f.id, f.verb, f.name, f.status, f.acceptance, ev
        );
    }
    fs::write(root.join("FEATURES.md"), features_md)?;

    let mut detectors_md = format!(
        "# Detectors Catalog (Generated from `leaklens_core::rules_extra::RULE_CATALOG`)\n\n\
Total rules: **{}** (36 credential/provider + 6 opt-in PII pack, OFF by default).\n\n\
| Rule ID | Provider | Severity | Primary Signal | PII Pack | Why Flagged | Safe Example |\n\
|---|---|---|---|---|---|---|\n",
        RULE_CATALOG.len()
    );
    for rule in RULE_CATALOG {
        let _ = writeln!(
            detectors_md,
            "| `{}` | {} | `{:?}` | `{}` | {} | {} | `{}` |",
            rule.id,
            rule.provider,
            rule.severity,
            rule.signal.label(),
            if rule.is_pii { "opt-in" } else { "default" },
            rule.why_flagged,
            rule.safe_example
        );
    }
    fs::write(root.join("DETECTORS.md"), detectors_md)?;
    println!("docs: OK (generated FEATURES.md and DETECTORS.md)");
    Ok(())
}

/// Emits a `CycloneDX` 1.5 JSON SBOM and `SHA256SUMS.txt` under `dist/`.
pub fn generate_sbom(root: &Path) -> Result<()> {
    let dist = root.join("dist");
    fs::create_dir_all(&dist)?;
    let output = Command::new("cargo")
        .args(["metadata", "--format-version=1", "--locked"])
        .current_dir(root)
        .output()
        .context("failed to run cargo metadata")?;
    if !output.status.success() {
        anyhow::bail!("cargo metadata failed");
    }
    let meta_text = String::from_utf8(output.stdout).context("metadata not UTF-8")?;
    // Minimal deterministic JSON extraction without adding serde_json crate.
    let mut components = Vec::new();
    for chunk in meta_text.split("{\"name\":\"").skip(1) {
        let Some(name_end) = chunk.find('"') else {
            continue;
        };
        let name = &chunk[..name_end];
        let version = chunk
            .split("\"version\":\"")
            .nth(1)
            .and_then(|s| s.split('"').next())
            .unwrap_or("0.0.0");
        components.push(format!(
            "{{\"type\":\"library\",\"name\":\"{name}\",\"version\":\"{version}\"}}"
        ));
    }
    components.sort();
    components.dedup();
    let sbom = format!(
        "{{\"bomFormat\":\"CycloneDX\",\"specVersion\":\"1.5\",\"version\":1,\"components\":[{}]}}\n",
        components.join(",")
    );
    let sbom_path = dist.join("leaklens-sbom.cdx.json");
    fs::write(&sbom_path, sbom.as_bytes())?;
    let digest = format!("{:x}", Sha256::digest(sbom.as_bytes()));
    fs::write(
        dist.join("SHA256SUMS.txt"),
        format!("{digest}  leaklens-sbom.cdx.json\n"),
    )?;
    println!(
        "sbom: OK ({} components -> {})",
        components.len(),
        sbom_path.display()
    );
    Ok(())
}
