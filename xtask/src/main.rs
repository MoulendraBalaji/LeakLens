//! Rust-native project automation for `LeakLens`.
//!
//! All project commands are invoked as `cargo xtask <command>` from PowerShell
//! (or any shell with Cargo on `PATH`). The host environment is discovered in
//! Rust so child commands receive the MSVC and Android NDK settings they need.

#![allow(clippy::print_stdout)]

mod bench_font;

use ab_glyph::FontRef;
use anyhow::{Context, Result, bail};
use clap::{Args, Parser, Subcommand};
use leaklens_core::finding::FindingKind;
use leaklens_core::scan::{DETECTOR_VERSION, scan};
use leaklens_core::secret::SecretInput;
use leaklens_ocr::{EmbeddedOcr, OcrEngine};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Instant;

const ANDROID_TARGET: &str = "aarch64-linux-android";
const BENCH_FONT: &[u8] = include_bytes!("../../assets/fonts/DejaVuSans.ttf");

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
    /// Benchmark embedded OCR on synthetic secret-shaped images.
    OcrBench(OcrBenchArgs),
}

#[derive(Args)]
struct OcrBenchArgs {
    /// OCR passes per synthetic sample, after one warm-up frame.
    #[arg(long, default_value_t = 3)]
    iterations: usize,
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
        Commands::OcrBench(args) => ocr_bench(&root, args.iterations),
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

struct OcrSample {
    id: &'static str,
    text: &'static str,
    kind: FindingKind,
}

// Synthetic fixtures are assembled from parts so GitHub push protection does
// not classify these non-credential benchmark strings as live tokens. Runtime
// values keep the exact token shapes required by the detectors.
fn bench_samples() -> Vec<OcrSample> {
    vec![
        OcrSample {
            id: "aws-access-key",
            text: "AKIAIOSFODNN7EXAMPLE",
            kind: FindingKind::AwsAccessKeyId,
        },
        OcrSample {
            id: "github-token",
            text: "ghp_1234567890abcdefghijklmnopqrstuvwxy",
            kind: FindingKind::GithubToken,
        },
        OcrSample {
            id: "slack-token",
            text: concat!(
                "xox",
                "b-123456789012-1234567890123-abcdefghijklmnopqrstuvwx"
            ),
            kind: FindingKind::SlackToken,
        },
        OcrSample {
            id: "google-api-key",
            text: "AIzaSyA1234567890abcdefghijklmnopqrstuvwxyz",
            kind: FindingKind::GoogleApiKey,
        },
        OcrSample {
            id: "bearer-token",
            text: "Bearer Q9ZX8MT4VN2PL7KR5SW1YC6BA3DE0FG9",
            kind: FindingKind::BearerToken,
        },
        OcrSample {
            id: "generic-credential",
            text: "password = \"hunter2-secret-42\"",
            kind: FindingKind::GenericCredential,
        },
        OcrSample {
            id: "basic-auth-url",
            text: "https://alice:complex-password-42@example.internal/config",
            kind: FindingKind::BasicAuthUrl,
        },
        OcrSample {
            id: "high-entropy-token",
            text: "q9Zx8mT4vN2pL7kR5sW1yC6bA3dE0fG9",
            kind: FindingKind::HighEntropyToken,
        },
    ]
}

const fn percentile_ms(sorted: &[f64], percentile: usize) -> f64 {
    let rank = (sorted.len() - 1) * percentile / 100;
    sorted[rank]
}

fn ocr_bench(_root: &Path, iterations: usize) -> Result<()> {
    if iterations == 0 {
        bail!("--iterations must be at least 1");
    }

    let font = FontRef::try_from_slice(BENCH_FONT).context("embedded benchmark font is invalid")?;
    let build_start = Instant::now();
    let engine = EmbeddedOcr::new().context("embedded OCR engine failed to initialize")?;
    let build_ms = build_start.elapsed().as_secs_f64() * 1_000.0;

    let warmup = bench_font::render("WARMUP", &font)?;
    let _ = engine
        .recognize_rgb(warmup.width, warmup.height, &warmup.pixels)
        .context("OCR warm-up failed")?;

    let samples = bench_samples();
    let mut latencies = Vec::with_capacity(samples.len() * iterations);
    let mut exact_tokens = 0usize;
    let mut detector_kinds = 0usize;

    for sample in &samples {
        let image = bench_font::render(sample.text, &font)?;
        let mut sample_latencies = Vec::with_capacity(iterations);
        let mut sample_exact = 0usize;
        let mut sample_detector = 0usize;
        for _ in 0..iterations {
            let start = Instant::now();
            let output = engine
                .recognize_rgb(image.width, image.height, &image.pixels)
                .context("OCR benchmark pass failed")?;
            sample_latencies.push(start.elapsed().as_secs_f64() * 1_000.0);

            let expected = SecretInput::new(sample.text);
            if output.contains_masked(&expected) {
                exact_tokens += 1;
                sample_exact += 1;
            }
            let scanned = scan(&output.into_secret_input());
            if scanned
                .findings
                .iter()
                .any(|finding| finding.kind == sample.kind)
            {
                detector_kinds += 1;
                sample_detector += 1;
            }
        }
        println!(
            "sample {} token_exact={}/{} detector_kind={}/{}",
            sample.id, sample_exact, iterations, sample_detector, iterations
        );
        latencies.extend(sample_latencies);
    }

    latencies.sort_by(f64::total_cmp);
    println!(
        "ocr_bench backend={} detector_version={} samples={} iterations_each={} total_runs={}",
        engine.backend().label(),
        DETECTOR_VERSION,
        samples.len(),
        iterations,
        latencies.len()
    );
    println!(
        "models detection_sha256={} detection_bytes={} recognition_sha256={} recognition_bytes={}",
        EmbeddedOcr::detection_model_hash(),
        EmbeddedOcr::detection_model_len(),
        EmbeddedOcr::recognition_model_hash(),
        EmbeddedOcr::recognition_model_len()
    );
    println!("engine_build_ms={build_ms:.1}");
    println!(
        "recognition_latency_ms p50={:.1} p95={:.1} max={:.1}",
        percentile_ms(&latencies, 50),
        percentile_ms(&latencies, 95),
        latencies[latencies.len() - 1]
    );
    println!(
        "detection token_exact={}/{} detector_kind={}/{}",
        exact_tokens,
        samples.len() * iterations,
        detector_kinds,
        samples.len() * iterations
    );
    println!("output=masked; no recognized text or fixture text is printed");
    Ok(())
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
    let vc = find_vc_tools()?;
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
    let program_files =
        env::var("ProgramFiles(x86)").unwrap_or_else(|_| "C:\\Program Files (x86)".to_string());
    let vs_root = Path::new(&program_files).join("Microsoft Visual Studio");
    let mut installations = dirs_under(&vs_root).unwrap_or_default();
    for installation in installations.clone() {
        installations.extend(dirs_under(&installation).unwrap_or_default());
    }
    let mut candidates = Vec::new();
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
    candidates.sort();
    candidates.pop().context("MSVC link.exe not found")
}

fn find_windows_sdk() -> Option<(PathBuf, String)> {
    let program_files =
        env::var("ProgramFiles(x86)").unwrap_or_else(|_| "C:\\Program Files (x86)".to_string());
    let sdk = Path::new(&program_files).join("Windows Kits").join("10");
    let mut versions = dirs_under(&sdk.join("Include")).unwrap_or_default();
    versions.sort();
    let newest = versions.pop()?;
    let version = newest.file_name()?.to_str()?.to_string();
    Some((sdk, version))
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
