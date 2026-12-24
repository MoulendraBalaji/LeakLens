//! Rust-native project automation for `LeakLens`.
//!
//! All project commands are invoked as `cargo xtask <command>` from PowerShell
//! (or any shell with Cargo on `PATH`). The host environment is discovered in
//! Rust so child commands receive the MSVC and Android NDK settings they need.

#![allow(clippy::print_stdout)]

mod banners;
mod docs_gen;
mod gates;
mod icons;
mod ocr_bench;
mod visual;

use anyhow::{Context, Result, bail};
use clap::{Parser, Subcommand};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const ANDROID_TARGET: &str = "aarch64-linux-android";

#[derive(Parser)]
#[command(name = "xtask", about = "LeakLens project automation")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Run the standard verification suite (green-commit gate).
    Verify,
    /// Verify every rewrite commit with the standard suite.
    VerifyHistory,
    /// Format check only.
    Fmt,
    /// Clippy across the workspace.
    Clippy,
    /// Tests across the workspace.
    Test,
    /// Dependency policy checks (bans, licenses, sources, advisories).
    Deny,
    /// Audit the lockfile for known advisories.
    Audit,
    /// Check the Android target (aarch64-linux-android).
    AndroidCheck,
    /// iOS checks; skipped unless running on a GitHub Actions macOS runner.
    IosCheck,
    /// Print workspace/repo status summary.
    Status,
    /// Benchmark OCR backends on synthetic secret-shaped images.
    OcrBench(ocr_bench::OcrBenchArgs),
    /// Render Android, iOS, splash, banner, and social-preview PNGs from SVGs.
    Icons,
    /// Render studio-grade banners using headless Chromium + bundled OFL fonts.
    Banners,
    /// Run policy gates (motion.toml, features.toml, default OCR air-gap).
    Gates,
    /// Capture 5-viewport x 2-theme screenshots via headless Chromium.
    Screenshots,
    /// Capture deterministic motion filmstrips and assert pixel delta > 0.
    MotionFilm,
    /// Generate FEATURES.md and DETECTORS.md from source registries.
    Docs,
    /// Generate `CycloneDX` 1.5 JSON SBOM and SHA256SUMS.txt under dist/.
    Sbom,
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let root = workspace_root()?;
    match cli.command {
        Commands::Verify => verify(&root),
        Commands::VerifyHistory => verify_history(&root),
        Commands::Fmt => cmd(&root, "cargo", &["fmt", "--all", "--check"], &[]),
        Commands::Clippy => clippy(&root),
        Commands::Test => cmd(
            &root,
            "cargo",
            &["test", "--workspace", "--all-features"],
            &[],
        ),
        Commands::Deny => cmd(&root, "cargo", &["deny", "check"], &[]),
        Commands::Audit => audit(&root),
        Commands::AndroidCheck => android_check(&root),
        Commands::IosCheck => ios_check(&root),
        Commands::Status => status(&root),
        Commands::OcrBench(args) => ocr_bench::run(&args),
        Commands::Icons => icons::run(&root),
        Commands::Banners => banners::render_banners(&root),
        Commands::Gates => gates::run_all(&root),
        Commands::Screenshots => visual::screenshots(&root),
        Commands::MotionFilm => visual::motion_film(&root),
        Commands::Docs => docs_gen::generate_docs(&root),
        Commands::Sbom => docs_gen::generate_sbom(&root),
    }
}

fn audit(root: &Path) -> Result<()> {
    // `ttf-parser` is an unmaintained (not vulnerable) transitive dependency of
    // the dev-only benchmark font rasterizer. It is not in any app crate.
    cmd(
        root,
        "cargo",
        &[
            "audit",
            "--deny",
            "warnings",
            "--ignore",
            "RUSTSEC-2026-0192",
        ],
        &[],
    )
}

fn verify(root: &Path) -> Result<()> {
    cmd(root, "cargo", &["fmt", "--all", "--check"], &[])?;
    clippy(root)?;
    cmd(
        root,
        "cargo",
        &["test", "--workspace", "--all-features"],
        &[],
    )?;
    cmd(root, "cargo", &["deny", "check"], &[])?;
    audit(root)?;
    gates::run_all(root)?;
    android_check(root)?;
    ios_check(root)?;
    println!("xtask verify: OK");
    Ok(())
}

fn verify_history(root: &Path) -> Result<()> {
    let base = if git_output(root, &["rev-parse", "--verify", "main"]).is_ok() {
        git_output(root, &["merge-base", "main", "HEAD"])?
    } else {
        git_output(root, &["rev-list", "--max-parents=0", "HEAD"])?
    };
    let range = format!("{}..HEAD", base.trim());
    let commits = git_output(root, &["rev-list", "--reverse", &range])?;
    for sha in commits.lines().filter(|line| !line.is_empty()) {
        let short: String = sha.chars().take(12).collect();
        let worktree = history_temp_root()?.join(format!("leaklens-verify-{short}"));
        if worktree.exists() {
            fs::remove_dir_all(&worktree)
                .with_context(|| format!("cannot remove stale worktree {}", worktree.display()))?;
        }
        let worktree_text = worktree.display().to_string();
        cmd(
            root,
            "git",
            &["worktree", "add", "--detach", &worktree_text, sha],
            &[],
        )?;
        let verify_result = cmd(&worktree, "cargo", &["xtask", "verify"], &[]);
        let cleanup_result = cmd(
            root,
            "git",
            &["worktree", "remove", "--force", &worktree_text],
            &[],
        );
        verify_result.with_context(|| format!("verify failed at commit {short}"))?;
        cleanup_result?;
    }
    println!("xtask verify-history: OK");
    Ok(())
}

fn history_temp_root() -> Result<PathBuf> {
    let base = if cfg!(windows) {
        let local = env::var("LOCALAPPDATA").context("LOCALAPPDATA not set")?;
        PathBuf::from(local).join("Temp").join("opencode")
    } else {
        env::temp_dir().join("opencode")
    };
    let root = base.join("xtask-history");
    fs::create_dir_all(&root).with_context(|| format!("cannot create {}", root.display()))?;
    Ok(root)
}

fn git_output(root: &Path, args: &[&str]) -> Result<String> {
    let output = Command::new("git")
        .args(args)
        .current_dir(root)
        .output()
        .with_context(|| format!("failed to spawn git {}", args.join(" ")))?;
    if !output.status.success() {
        bail!("git {} failed", args.join(" "));
    }
    String::from_utf8(output.stdout).context("git output is not UTF-8")
}

fn clippy(root: &Path) -> Result<()> {
    cmd(
        root,
        "cargo",
        &[
            "clippy",
            "--workspace",
            "--all-targets",
            "--all-features",
            "--",
            "-D",
            "warnings",
        ],
        &[],
    )
}

fn android_check(root: &Path) -> Result<()> {
    let (linker, ar) = android_linker()?;
    let ndk = find_android_ndk()?;
    let extra = vec![
        ("ANDROID_NDK_HOME".to_string(), ndk.display().to_string()),
        (
            "CC_aarch64_linux_android".to_string(),
            linker.display().to_string(),
        ),
        (
            "AR_aarch64_linux_android".to_string(),
            ar.display().to_string(),
        ),
        (
            "CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER".to_string(),
            linker.display().to_string(),
        ),
    ];
    cmd(
        root,
        "cargo",
        &[
            "check",
            "-p",
            "leaklens-core",
            "-p",
            "leaklens-ocr",
            "-p",
            "leaklens-vault",
            "-p",
            "leaklens-platform",
            "-p",
            "leaklens-app",
            "-p",
            "leaklens-ffi",
            "--target",
            ANDROID_TARGET,
        ],
        &extra,
    )
}

fn android_linker() -> Result<(PathBuf, PathBuf)> {
    let ndk = find_android_ndk()?;
    let host = if cfg!(windows) {
        "windows-x86_64"
    } else if cfg!(target_os = "macos") {
        "darwin-x86_64"
    } else {
        "linux-x86_64"
    };
    let bin = ndk
        .join("toolchains")
        .join("llvm")
        .join("prebuilt")
        .join(host)
        .join("bin");
    let linker_name = if cfg!(windows) {
        "aarch64-linux-android24-clang.cmd"
    } else {
        "aarch64-linux-android24-clang"
    };
    let ar_name = if cfg!(windows) {
        "llvm-ar.exe"
    } else {
        "llvm-ar"
    };
    let linker = bin.join(linker_name);
    let ar = bin.join(ar_name);
    if !linker.exists() || !ar.exists() {
        bail!("Android NDK toolchain incomplete under {}", bin.display());
    }
    Ok((linker, ar))
}

fn find_android_ndk() -> Result<PathBuf> {
    if let Ok(value) = env::var("ANDROID_NDK_HOME") {
        let path = PathBuf::from(value);
        if path.exists() {
            return Ok(path);
        }
    }
    let sdk = env::var("ANDROID_HOME")
        .or_else(|_| env::var("ANDROID_SDK_ROOT"))
        .map(PathBuf::from)
        .ok();
    let local_sdk = env::var("LOCALAPPDATA")
        .ok()
        .map(|value| PathBuf::from(value).join("Android").join("Sdk"));
    let sdk = sdk.or(local_sdk).context("Android SDK path not found")?;
    let base = sdk.join("ndk");
    let mut entries = dirs_under(&base)
        .with_context(|| format!("Android NDK directory not found at {}", base.display()))?;
    entries.sort();
    entries.pop().context("no NDK versions found")
}

fn ios_check(root: &Path) -> Result<()> {
    let on_gha_macos =
        cfg!(target_os = "macos") && env::var("GITHUB_ACTIONS").as_deref() == Ok("true");
    if !on_gha_macos {
        println!("skipping iOS checks (requires GitHub Actions macOS runner)");
        return Ok(());
    }
    let output = Command::new("rustup")
        .args(["target", "list", "--installed"])
        .output()
        .context("failed to run rustup target list")?;
    if !output.status.success() {
        bail!("rustup target list --installed failed");
    }
    let installed = String::from_utf8(output.stdout).context("rustup output is not UTF-8")?;
    if !installed
        .lines()
        .any(|line| line.trim() == "aarch64-apple-ios")
    {
        bail!("aarch64-apple-ios target is not installed on the macOS runner");
    }
    cmd(
        root,
        "cargo",
        &["check", "--workspace", "--target", "aarch64-apple-ios"],
        &[],
    )
}

fn status(root: &Path) -> Result<()> {
    cmd(root, "git", &["status", "--short", "--branch"], &[])?;
    cmd(
        root,
        "cargo",
        &["metadata", "--no-deps", "--format-version=1"],
        &[],
    )
}

fn workspace_root() -> Result<PathBuf> {
    let output = Command::new("git")
        .args(["rev-parse", "--show-toplevel"])
        .output()
        .context("failed to locate git root")?;
    if !output.status.success() {
        bail!("git rev-parse --show-toplevel failed");
    }
    let text = String::from_utf8(output.stdout).context("git root is not UTF-8")?;
    Ok(PathBuf::from(text.trim()))
}

fn cmd(root: &Path, program: &str, args: &[&str], extra: &[(String, String)]) -> Result<()> {
    let mut child = Command::new(program);
    child.args(args).current_dir(root);
    if cfg!(windows) {
        for (key, value) in msvc_env()? {
            child.env(key, value);
        }
    }
    for (key, value) in extra {
        child.env(key, value);
    }
    println!("> {} {}", program, args.join(" "));
    let status = child
        .status()
        .with_context(|| format!("failed to spawn {program}"))?;
    if !status.success() {
        bail!("command failed: {program} {}", args.join(" "));
    }
    Ok(())
}

fn msvc_env() -> Result<Vec<(String, String)>> {
    let Ok(vc) = find_vc_tools() else {
        // Already inside a VS Developer shell or link.exe is already on PATH.
        if Command::new("where")
            .arg("link.exe")
            .output()
            .is_ok_and(|o| o.status.success())
        {
            return Ok(Vec::new());
        }
        bail!(
            "MSVC link.exe not found (checked ProgramFiles, ProgramFiles(x86), VCToolsInstallDir, and PATH)"
        );
    };
    let mut path = vec![vc.join("bin").join("Hostx64").join("x64")];
    let mut include = vec![vc.join("include")];
    let mut lib = vec![vc.join("lib").join("x64")];

    if let Some((sdk, version)) = find_windows_sdk() {
        let sdk_bin = sdk.join("bin").join(&version).join("x64");
        if sdk_bin.exists() {
            path.push(sdk_bin);
        }
        for name in ["um", "shared", "ucrt", "winrt"] {
            let dir = sdk.join("Include").join(&version).join(name);
            if dir.exists() {
                include.push(dir);
            }
        }
        for name in ["um", "ucrt", "winrt"] {
            let dir = sdk.join("Lib").join(&version).join(name).join("x64");
            if dir.exists() {
                lib.push(dir);
            }
        }
    }

    let mut envs = Vec::new();
    prepend_path(&mut envs, &path);
    append_list(&mut envs, "INCLUDE", &include);
    append_list(&mut envs, "LIB", &lib);
    Ok(envs)
}

fn find_vc_tools() -> Result<PathBuf> {
    if let Ok(explicit) = env::var("VCToolsInstallDir") {
        let tool = PathBuf::from(explicit);
        if tool
            .join("bin")
            .join("Hostx64")
            .join("x64")
            .join("link.exe")
            .exists()
        {
            return Ok(tool);
        }
    }
    let mut roots = Vec::new();
    for var in ["ProgramFiles", "ProgramFiles(x86)"] {
        if let Ok(val) = env::var(var) {
            let vs = PathBuf::from(val).join("Microsoft Visual Studio");
            if vs.exists() {
                roots.push(vs);
            }
        }
    }
    if roots.is_empty() {
        for fallback in [
            r"C:\Program Files\Microsoft Visual Studio",
            r"C:\Program Files (x86)\Microsoft Visual Studio",
        ] {
            let vs = PathBuf::from(fallback);
            if vs.exists() {
                roots.push(vs);
            }
        }
    }
    let mut candidates = Vec::new();
    for vs_root in roots {
        let mut installations = dirs_under(&vs_root).unwrap_or_default();
        for installation in installations.clone() {
            installations.extend(dirs_under(&installation).unwrap_or_default());
        }
        for installation in installations {
            let tools = installation.join("VC").join("Tools").join("MSVC");
            for tool in dirs_under(&tools).unwrap_or_default() {
                if tool
                    .join("bin")
                    .join("Hostx64")
                    .join("x64")
                    .join("link.exe")
                    .exists()
                {
                    candidates.push(tool);
                }
            }
        }
    }
    candidates.sort();
    candidates.pop().context("MSVC link.exe not found")
}

fn find_windows_sdk() -> Option<(PathBuf, String)> {
    for var in ["ProgramFiles(x86)", "ProgramFiles"] {
        let Ok(base) = env::var(var) else {
            continue;
        };
        let sdk = Path::new(&base).join("Windows Kits").join("10");
        let mut versions = dirs_under(&sdk.join("Include")).unwrap_or_default();
        versions.sort();
        if let Some(newest) = versions.pop()
            && let Some(version) = newest.file_name().and_then(|n| n.to_str())
        {
            return Some((sdk, version.to_string()));
        }
    }
    None
}

fn prepend_path(envs: &mut Vec<(String, String)>, additions: &[PathBuf]) {
    let current = env_value(envs, "Path");
    let mut parts = split_list(&current);
    for addition in additions {
        let value = addition.display().to_string();
        if !parts.contains(&value) {
            parts.insert(0, value);
        }
    }
    envs.push(("Path".to_string(), parts.join(";")));
}

fn append_list(envs: &mut Vec<(String, String)>, key: &str, additions: &[PathBuf]) {
    let current = env_value(envs, key);
    let mut parts = split_list(&current);
    for addition in additions {
        let value = addition.display().to_string();
        if !parts.contains(&value) {
            parts.push(value);
        }
    }
    envs.push((key.to_string(), parts.join(";")));
}

fn env_value(envs: &[(String, String)], key: &str) -> String {
    envs.iter()
        .find(|(name, _)| name.eq_ignore_ascii_case(key))
        .map_or_else(
            || env::var(key).unwrap_or_default(),
            |(_, value)| value.clone(),
        )
}

fn split_list(value: &str) -> Vec<String> {
    value
        .split(';')
        .filter(|part| !part.is_empty())
        .map(str::to_string)
        .collect()
}

fn dirs_under(path: &Path) -> Result<Vec<PathBuf>> {
    let entries =
        fs::read_dir(path).with_context(|| format!("cannot read directory {}", path.display()))?;
    Ok(entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.is_dir())
        .collect())
}
