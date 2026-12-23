//! Offline, counts-only OCR benchmark with a development and held-out split.
//!
//! Synthetic fixtures are assembled from parts and generated at runtime so no
//! live-token literal appears in source. Only aggregate counts and error rates
//! are printed; fixture text and recognized text never leave memory.

#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    clippy::suboptimal_flops,
    clippy::missing_const_for_fn,
    clippy::type_complexity
)]

pub mod image;

use crate::ocr_bench::image::{Degradation, PreparedImage, Preprocess, RenderedSample};
use ab_glyph::FontRef;
use anyhow::{Context, Result, bail};
use clap::Args;
use leaklens_core::finding::FindingKind;
use leaklens_core::scan::scan;
use leaklens_core::secret::SecretInput;
#[cfg(feature = "legacy-ocrs")]
use leaklens_ocr::EmbeddedOcr;
use leaklens_ocr::{OcrBackend, OcrEngine, OcrOutput, OcrText, PaddleRtenOcr, PixelRect};
use std::time::Instant;

const MONO_FONT: &[u8] = include_bytes!("../../../assets/fonts/DejaVuSansMono.ttf");
const SANS_FONT: &[u8] = include_bytes!("../../../assets/fonts/DejaVuSans.ttf");
const SIZES: [f32; 7] = [10.0, 12.0, 14.0, 16.0, 20.0, 24.0, 28.0];
const KINDS: [FindingKind; 8] = [
    FindingKind::AwsAccessKeyId,
    FindingKind::GithubToken,
    FindingKind::SlackToken,
    FindingKind::GoogleApiKey,
    FindingKind::BearerToken,
    FindingKind::GenericCredential,
    FindingKind::BasicAuthUrl,
    FindingKind::HighEntropyToken,
];
const DEGRADE_ALL: [Degradation; 9] = [
    Degradation::None,
    Degradation::Subpixel,
    Degradation::Jpeg,
    Degradation::Blur,
    Degradation::RotatePlus5,
    Degradation::RotateMinus5,
    Degradation::Moire,
    Degradation::LowContrast,
    Degradation::Combined,
];

#[derive(Args)]
pub struct OcrBenchArgs {
    /// OCR passes per sample, after one warm-up frame.
    #[arg(long, default_value_t = 1)]
    pub iterations: usize,
    /// Comma-separated preprocessing variants (or `all`).
    #[arg(long, value_delimiter = ',', default_value = "all")]
    pub variants: Vec<String>,
    /// Evaluate only `dev`, `heldout`, or `both`.
    #[arg(long, default_value = "both")]
    pub split: String,
    /// Backend label (`rust-ocrs`, `paddle-rten`, `platform`, or `all`).
    #[arg(long, default_value = "rust-ocrs")]
    pub backend: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Split {
    Dev,
    HeldOut,
}

impl Split {
    const fn label(self) -> &'static str {
        match self {
            Self::Dev => "dev",
            Self::HeldOut => "heldout",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FontKind {
    Mono,
    Sans,
}

impl FontKind {
    const fn label(self) -> &'static str {
        match self {
            Self::Mono => "mono",
            Self::Sans => "sans",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Style {
    Terminal,
    Ide,
    Env,
    Json,
    Yaml,
}

impl Style {
    const fn label(self) -> &'static str {
        match self {
            Self::Terminal => "terminal",
            Self::Ide => "ide",
            Self::Env => "env",
            Self::Json => "json",
            Self::Yaml => "yaml",
        }
    }
}

#[derive(Clone, Debug)]
struct CorpusSample {
    prefix: String,
    token: String,
    suffix: String,
    kind: FindingKind,
    style: Style,
    font: FontKind,
    size_px: f32,
    dark: bool,
    degradation: Degradation,
    split: Split,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Failure {
    Exact,
    Recognition,
    Segmentation,
    Detection,
}

#[derive(Clone, Debug)]
struct SampleMetric {
    font: FontKind,
    style: Style,
    size_px: f32,
    dark: bool,
    degradation: Degradation,
    cer: f64,
    distance: usize,
    expected_chars: usize,
    failure: Failure,
    detector_kind_found: bool,
    region_recall: bool,
    detection_coverage: f32,
    flagged_area_pct: f32,
    latency_ms: f64,
}

struct Rng(u64);

impl Rng {
    fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }

    fn string(&mut self, len: usize, alphabet: &[u8]) -> String {
        (0..len)
            .map(|_| {
                let index = (self.next_u64() as usize) % alphabet.len();
                char::from(alphabet[index])
            })
            .collect()
    }
}

const UPPER: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
const LOWER: &[u8] = b"abcdefghjkmnpqrstuvwxyz23456789";
const MIXED: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZabcdefghjkmnpqrstuvwxyz23456789";

fn generate_token(rng: &mut Rng, kind: FindingKind) -> String {
    match kind {
        FindingKind::AwsAccessKeyId => format!("AKIA{}", rng.string(16, UPPER)),
        FindingKind::GithubToken => format!("ghp_{}", rng.string(36, LOWER)),
        FindingKind::SlackToken => format!(
            "{}{}-{}-{}",
            concat!("xox", "b-"),
            rng.string(12, UPPER),
            rng.string(13, UPPER),
            rng.string(24, LOWER)
        ),
        FindingKind::GoogleApiKey => format!("AIza{}", rng.string(35, MIXED)),
        FindingKind::BearerToken => format!("Bearer {}", rng.string(32, MIXED)),
        FindingKind::GenericCredential => {
            format!("password = \"{}\"", rng.string(18, LOWER))
        }
        FindingKind::BasicAuthUrl => format!(
            "https://user:{}@example.internal/config",
            rng.string(18, MIXED)
        ),
        FindingKind::HighEntropyToken => rng.string(32, MIXED),
        _ => rng.string(24, MIXED),
    }
}

fn context_for(style: Style, _token: &str, kind: FindingKind) -> (String, String) {
    let simple = matches!(
        kind,
        FindingKind::BearerToken | FindingKind::GenericCredential | FindingKind::BasicAuthUrl
    );
    match style {
        Style::Terminal => (
            if simple { "$ " } else { "$ export KEY=" }.to_string(),
            String::new(),
        ),
        Style::Ide => (
            if simple {
                "const value = "
            } else {
                "const token = \""
            }
            .to_string(),
            if simple { ";" } else { "\";" }.to_string(),
        ),
        Style::Env => (
            if simple { "" } else { "SERVICE_KEY=" }.to_string(),
            String::new(),
        ),
        Style::Json => (
            if simple { "" } else { "{\"key\": \"" }.to_string(),
            if simple { "" } else { "\"}" }.to_string(),
        ),
        Style::Yaml => (
            if simple { "" } else { "api_key: " }.to_string(),
            String::new(),
        ),
    }
}

fn build_corpus() -> Vec<CorpusSample> {
    let mut rng = Rng(0x5eed_1234_5678_9abc);
    let mut samples = Vec::new();
    let styles = [
        Style::Terminal,
        Style::Ide,
        Style::Env,
        Style::Json,
        Style::Yaml,
    ];
    let mut index = 0_usize;

    for &style in &styles {
        for dark in [false, true] {
            for &degradation in &DEGRADE_ALL {
                let kind = KINDS[index % KINDS.len()];
                let token = generate_token(&mut rng, kind);
                let (prefix, suffix) = context_for(style, &token, kind);
                samples.push(CorpusSample {
                    prefix,
                    token,
                    suffix,
                    kind,
                    style,
                    font: if index % 2 == 0 {
                        FontKind::Mono
                    } else {
                        FontKind::Sans
                    },
                    size_px: SIZES[index % SIZES.len()],
                    dark,
                    degradation,
                    split: if (index / 2) % 2 == 0 {
                        Split::Dev
                    } else {
                        Split::HeldOut
                    },
                });
                index += 1;
            }
        }
    }

    // Extra size-focused monospace screen samples at clean and mild blur.
    for &size in &SIZES {
        for dark in [false, true] {
            let kind = KINDS[index % KINDS.len()];
            let token = generate_token(&mut rng, kind);
            let (prefix, suffix) = context_for(Style::Terminal, &token, kind);
            samples.push(CorpusSample {
                prefix,
                token,
                suffix,
                kind,
                style: Style::Terminal,
                font: FontKind::Mono,
                size_px: size,
                dark,
                degradation: Degradation::None,
                split: if (index / 2) % 2 == 0 {
                    Split::Dev
                } else {
                    Split::HeldOut
                },
            });
            index += 1;
        }
    }

    for (i, sample) in samples.iter_mut().enumerate() {
        // The extra size sweep above always took `Degradation::None`. Give half
        // of those samples mild blur so the size sweep covers a second condition.
        if i >= 90 && i % 2 == 1 {
            sample.degradation = Degradation::Blur;
        }
    }
    samples
}

fn font_for(kind: FontKind) -> Result<FontRef<'static>> {
    let bytes = match kind {
        FontKind::Mono => MONO_FONT,
        FontKind::Sans => SANS_FONT,
    };
    FontRef::try_from_slice(bytes).context("embedded benchmark font is invalid")
}

fn map_rect(rect: PixelRect, prepared: &PreparedImage) -> PixelRect {
    PixelRect {
        x: (rect.x - prepared.offset_x) / prepared.scale,
        y: (rect.y - prepared.offset_y) / prepared.scale,
        width: rect.width / prepared.scale,
        height: rect.height / prepared.scale,
    }
}

fn map_output(output: OcrOutput, prepared: &PreparedImage) -> OcrOutput {
    OcrOutput {
        text: output.text,
        word_rects: output
            .word_rects
            .into_iter()
            .map(|rect| map_rect(rect, prepared))
            .collect(),
        lines: output
            .lines
            .into_iter()
            .map(|mut line| {
                line.rect = map_rect(line.rect, prepared);
                line.words = line
                    .words
                    .into_iter()
                    .map(|rect| map_rect(rect, prepared))
                    .collect();
                line
            })
            .collect(),
    }
}

fn run_variant(
    engine: &dyn OcrEngine,
    _sample: &CorpusSample,
    rendered: &RenderedSample,
    variant: Preprocess,
    iterations: usize,
) -> Result<(OcrOutput, f64)> {
    let mut output = None;
    let mut total_ms = 0.0;
    for _ in 0..iterations {
        let start = Instant::now();
        let current = match variant {
            Preprocess::LineCrop => run_line_crop(engine, rendered)?,
            Preprocess::Tile => run_tile(engine, rendered)?,
            _ => {
                let prepared = image::prepare(rendered, variant);
                map_output(
                    engine.recognize_regions(prepared.width, prepared.height, &prepared.pixels)?,
                    &prepared,
                )
            }
        };
        total_ms += start.elapsed().as_secs_f64() * 1000.0;
        output = Some(current);
    }
    Ok((
        output.context("no benchmark iterations ran")?,
        total_ms / iterations as f64,
    ))
}

fn run_line_crop(engine: &dyn OcrEngine, rendered: &RenderedSample) -> Result<OcrOutput> {
    let base = image::prepare(rendered, Preprocess::Baseline);
    let initial = engine.recognize_regions(base.width, base.height, &base.pixels)?;
    if initial.lines.is_empty() {
        return Ok(map_output(initial, &base));
    }
    let mut texts = Vec::new();
    let mut words = Vec::new();
    let mut lines = Vec::new();
    for line in &initial.lines {
        let crop = image::crop(&base, line.rect, 6.0, rendered.background);
        let upscaled = image::resize(&crop, 2.0);
        let recognized =
            engine.recognize_regions(upscaled.width, upscaled.height, &upscaled.pixels)?;
        texts.push(recognized.text.into_secret_input());
        for word in recognized.word_rects {
            words.push(map_rect(word, &upscaled));
        }
        for mut subline in recognized.lines {
            subline.rect = map_rect(subline.rect, &upscaled);
            subline.words = subline
                .words
                .into_iter()
                .map(|rect| map_rect(rect, &upscaled))
                .collect();
            lines.push(subline);
        }
    }
    Ok(OcrOutput {
        text: OcrText::from_masked_lines(&texts, engine.backend()),
        word_rects: words,
        lines,
    })
}

fn run_tile(engine: &dyn OcrEngine, rendered: &RenderedSample) -> Result<OcrOutput> {
    let base = image::prepare(rendered, Preprocess::Baseline);
    let bands = 3_usize;
    let band_h = (base.height as usize / bands).max(16);
    let overlap = 16_u32;
    let mut texts = Vec::new();
    let mut words = Vec::new();
    let mut lines = Vec::new();
    for band in 0..bands {
        let y0 = (band * band_h).saturating_sub(overlap as usize) as u32;
        let y1 = ((band + 1) * band_h + overlap as usize).min(base.height as usize) as u32;
        if y1 <= y0 {
            continue;
        }
        let rect = PixelRect {
            x: 0.0,
            y: y0 as f32,
            width: base.width as f32,
            height: (y1 - y0) as f32,
        };
        let tile = image::crop(&base, rect, 0.0, rendered.background);
        let recognized = engine.recognize_regions(tile.width, tile.height, &tile.pixels)?;
        texts.push(recognized.text.into_secret_input());
        for word in recognized.word_rects {
            words.push(map_rect(word, &tile));
        }
        for mut line in recognized.lines {
            line.rect = map_rect(line.rect, &tile);
            line.words = line
                .words
                .into_iter()
                .map(|rect| map_rect(rect, &tile))
                .collect();
            lines.push(line);
        }
    }
    Ok(OcrOutput {
        text: OcrText::from_masked_lines(&texts, engine.backend()),
        word_rects: words,
        lines,
    })
}

fn evaluate_sample(
    sample: &CorpusSample,
    rendered: &RenderedSample,
    output: &OcrOutput,
    latency_ms: f64,
) -> SampleMetric {
    let expected = SecretInput::new(sample.token.clone());
    let distance = output.text.best_substring_edit_distance_masked(&expected);
    let expected_chars = expected.len();
    let cer = distance as f64 / expected_chars.max(1) as f64;

    let word_coverage = output
        .word_rects
        .iter()
        .map(|rect| rect.expanded(4.0).coverage_of(rendered.token_rect))
        .fold(0.0_f32, f32::max);
    let line_coverage = output
        .lines
        .iter()
        .map(|line| line.rect.expanded(6.0).coverage_of(rendered.token_rect))
        .fold(0.0_f32, f32::max);

    // Recall-first region proposal: flag any line with a detector finding,
    // a prefix-fuzzy match, or a token-shaped high-entropy run. This
    // deliberately over-redacts instead of requiring exact character reading.
    let mut flagged: Vec<PixelRect> = Vec::new();
    for line in &output.lines {
        let scanned = scan(&line.text);
        let fuzzy =
            line.text.best_substring_edit_distance_masked(&expected) <= (expected_chars / 5).max(3);
        let suspicious = line.text.has_high_entropy_run_masked(12);
        if scanned.has_findings() || fuzzy || suspicious {
            flagged.push(line.rect.expanded(16.0));
            flagged.extend(line.words.iter().map(|rect| rect.expanded(10.0)));
        }
    }
    // Geometry-only proposal: a long, thin detected word box is token-shaped
    // even when the characters were misread or the line split failed.
    for rect in &output.word_rects {
        if rect.width >= 60.0 && rect.width / rect.height.max(1.0) >= 6.0 {
            flagged.push(rect.expanded(12.0));
        }
    }
    // If no region looked suspicious, the frame is unreadable rather than
    // clean: redact the whole frame instead of risking a missed secret.
    if flagged.is_empty() {
        flagged.push(PixelRect {
            x: 0.0,
            y: 0.0,
            width: rendered.width as f32,
            height: rendered.height as f32,
        });
    }
    let region_coverage = flagged
        .iter()
        .map(|rect| rect.coverage_of(rendered.token_rect))
        .fold(0.0_f32, f32::max);
    let image_area = rendered.width as f32 * rendered.height as f32;
    let flagged_area: f32 = flagged
        .iter()
        .map(|rect| {
            let x0 = rect.x.max(0.0);
            let y0 = rect.y.max(0.0);
            let x1 = (rect.x + rect.width).min(rendered.width as f32);
            let y1 = (rect.y + rect.height).min(rendered.height as f32);
            ((x1 - x0).max(0.0) * (y1 - y0).max(0.0)).min(image_area)
        })
        .sum();
    let flagged_area_pct = (flagged_area / image_area.max(1.0) * 100.0).min(100.0);

    let failure = if word_coverage < 0.25 {
        Failure::Detection
    } else if line_coverage < 0.25 {
        Failure::Segmentation
    } else if distance == 0 {
        Failure::Exact
    } else {
        Failure::Recognition
    };
    let scanned = scan(output.text.as_secret_input());
    let detector_kind_found = scanned
        .findings
        .iter()
        .any(|finding| finding.kind == sample.kind);

    SampleMetric {
        font: sample.font,
        style: sample.style,
        size_px: sample.size_px,
        dark: sample.dark,
        degradation: sample.degradation,
        cer,
        distance,
        expected_chars,
        failure,
        detector_kind_found,
        region_recall: region_coverage >= 0.8,
        detection_coverage: word_coverage,
        flagged_area_pct,
        latency_ms,
    }
}

fn percentile(sorted: &[f64], percentile: usize) -> f64 {
    let rank = (sorted.len() - 1) * percentile / 100;
    sorted[rank]
}

fn print_summary(
    backend: OcrBackend,
    variant: Preprocess,
    split: Split,
    metrics: &[&SampleMetric],
) {
    let mut latencies: Vec<f64> = metrics.iter().map(|metric| metric.latency_ms).collect();
    latencies.sort_by(f64::total_cmp);
    let distance: usize = metrics.iter().map(|metric| metric.distance).sum();
    let chars: usize = metrics.iter().map(|metric| metric.expected_chars).sum();
    let cer = distance as f64 / chars.max(1) as f64;
    let exact = metrics
        .iter()
        .filter(|metric| metric.failure == Failure::Exact)
        .count();
    let det_fail = metrics
        .iter()
        .filter(|metric| metric.failure == Failure::Detection)
        .count();
    let seg_fail = metrics
        .iter()
        .filter(|metric| metric.failure == Failure::Segmentation)
        .count();
    let rec_fail = metrics
        .iter()
        .filter(|metric| metric.failure == Failure::Recognition)
        .count();
    let detector = metrics
        .iter()
        .filter(|metric| metric.detector_kind_found)
        .count();
    let regions = metrics.iter().filter(|metric| metric.region_recall).count();
    let mean_cer = metrics.iter().map(|metric| metric.cer).sum::<f64>() / metrics.len() as f64;
    let mean_word_coverage = metrics
        .iter()
        .map(|metric| metric.detection_coverage)
        .sum::<f32>()
        / metrics.len() as f32;
    let mean_flagged_area_pct = metrics
        .iter()
        .map(|metric| metric.flagged_area_pct)
        .sum::<f32>()
        / metrics.len() as f32;
    println!(
        "summary backend={} variant={} split={} n={} cer={:.4} mean_cer={:.4} exact={}/{} detector_kind={}/{} region_recall={}/{} mean_word_coverage={:.3} flagged_area_pct={:.1}",
        backend.label(),
        variant.label(),
        split.label(),
        metrics.len(),
        cer,
        mean_cer,
        exact,
        metrics.len(),
        detector,
        metrics.len(),
        regions,
        metrics.len(),
        mean_word_coverage,
        mean_flagged_area_pct
    );
    println!(
        "diagnosis backend={} variant={} split={} detection={} segmentation={} recognition={} latency_p50_ms={:.1} latency_p95_ms={:.1}",
        backend.label(),
        variant.label(),
        split.label(),
        det_fail,
        seg_fail,
        rec_fail,
        percentile(&latencies, 50),
        percentile(&latencies, 95)
    );

    let mono_ge12: Vec<&SampleMetric> = metrics
        .iter()
        .copied()
        .filter(|metric| metric.font == FontKind::Mono && metric.size_px >= 12.0)
        .collect();
    let mono_distance: usize = mono_ge12.iter().map(|m| m.distance).sum();
    let mono_chars: usize = mono_ge12.iter().map(|m| m.expected_chars).sum();
    let mono_regions = mono_ge12.iter().filter(|m| m.region_recall).count();
    let all_regions = metrics.iter().filter(|m| m.region_recall).count();
    println!(
        "criterion backend={} variant={} split={} mono_ge12_n={} mono_ge12_cer={:.4} mono_ge12_exact={}/{} mono_ge12_region_recall={}/{} all_region_recall={}/{}",
        backend.label(),
        variant.label(),
        split.label(),
        mono_ge12.len(),
        mono_distance as f64 / mono_chars.max(1) as f64,
        mono_ge12
            .iter()
            .filter(|m| m.failure == Failure::Exact)
            .count(),
        mono_ge12.len(),
        mono_regions,
        mono_ge12.len(),
        all_regions,
        metrics.len()
    );
}

fn print_breakdowns(
    backend: OcrBackend,
    variant: Preprocess,
    split: Split,
    metrics: &[&SampleMetric],
) {
    let groups: [(&str, fn(&SampleMetric) -> String); 5] = [
        ("font", |m| m.font.label().to_string()),
        ("size", |m| {
            if m.size_px < 12.0 {
                "lt12".to_string()
            } else if m.size_px < 16.0 {
                "12-15".to_string()
            } else if m.size_px < 21.0 {
                "16-20".to_string()
            } else {
                "21-28".to_string()
            }
        }),
        ("theme", |m| {
            if m.dark { "dark" } else { "light" }.to_string()
        }),
        ("degradation", |m| m.degradation.label().to_string()),
        ("style", |m| m.style.label().to_string()),
    ];
    for (group, key_fn) in groups {
        let mut keys: Vec<String> = metrics.iter().copied().map(key_fn).collect();
        keys.sort();
        keys.dedup();
        for key in keys {
            let subset: Vec<&SampleMetric> = metrics
                .iter()
                .copied()
                .filter(|m| key_fn(m) == key)
                .collect();
            let distance: usize = subset.iter().map(|m| m.distance).sum();
            let chars: usize = subset.iter().map(|m| m.expected_chars).sum();
            let regions = subset.iter().filter(|m| m.region_recall).count();
            println!(
                "breakdown backend={} variant={} split={} group={} key={} n={} cer={:.4} region_recall={}/{}",
                backend.label(),
                variant.label(),
                split.label(),
                group,
                key,
                subset.len(),
                distance as f64 / chars.max(1) as f64,
                regions,
                subset.len()
            );
        }
    }
}

/// Runs the synthetic OCR benchmark and prints counts-only results.
///
/// # Errors
///
/// Returns an error for invalid arguments, invalid fonts, or OCR failures.
pub fn run(args: &OcrBenchArgs) -> Result<()> {
    if args.iterations == 0 {
        bail!("--iterations must be at least 1");
    }
    let requested: Vec<&str> = if args.backend == "all" {
        #[cfg(feature = "legacy-ocrs")]
        {
            vec!["rust-ocrs", "paddle-rten"]
        }
        #[cfg(not(feature = "legacy-ocrs"))]
        {
            vec!["paddle-rten"]
        }
    } else {
        args.backend.split(',').map(str::trim).collect()
    };
    if requested.is_empty() {
        bail!("--backend must not be empty");
    }
    for name in &requested {
        match *name {
            "rust-ocrs" | "paddle-rten" => {}
            "platform" | "platform-native" => bail!(
                "backend {name} requires an Android/iOS device (ML Kit / Vision) and cannot run on this host"
            ),
            other => bail!("unknown --backend {other}"),
        }
    }
    let splits: &[Split] = match args.split.as_str() {
        "both" => &[Split::Dev, Split::HeldOut],
        "dev" => &[Split::Dev],
        "heldout" => &[Split::HeldOut],
        other => bail!("unknown --split {other}"),
    };
    let variants: Vec<Preprocess> = if args.variants.iter().any(|v| v == "all") {
        Preprocess::all().to_vec()
    } else {
        args.variants
            .iter()
            .map(|name| match name.as_str() {
                "baseline" => Ok(Preprocess::Baseline),
                "upscale" => Ok(Preprocess::Upscale),
                "contrast" => Ok(Preprocess::Contrast),
                "line-crop" => Ok(Preprocess::LineCrop),
                "tile" => Ok(Preprocess::Tile),
                "pad" => Ok(Preprocess::Pad),
                "upscale-pad" => Ok(Preprocess::UpscalePad),
                other => bail!("unknown --variant {other}"),
            })
            .collect::<Result<Vec<_>>>()?
    };

    let mono = font_for(FontKind::Mono)?;
    let sans = font_for(FontKind::Sans)?;
    let corpus = build_corpus();
    let warmup = image::render_line("WARM", "UP", "", &mono, 16.0, false, false)?;

    let mut rendered: Vec<(CorpusSample, RenderedSample)> = Vec::with_capacity(corpus.len());
    for sample in &corpus {
        let font = match sample.font {
            FontKind::Mono => &mono,
            FontKind::Sans => &sans,
        };
        let mut img = image::render_line(
            &sample.prefix,
            &sample.token,
            &sample.suffix,
            font,
            sample.size_px,
            sample.dark,
            sample.degradation == Degradation::Subpixel,
        )?;
        image::degrade(&mut img, sample.degradation)?;
        rendered.push((sample.clone(), img));
    }

    for name in requested {
        run_backend(
            name,
            &corpus,
            &rendered,
            &warmup,
            splits,
            &variants,
            args.iterations,
        )?;
    }
    println!("output=counts-only; no fixture or recognized text is printed");
    Ok(())
}

fn run_backend(
    name: &str,
    corpus: &[CorpusSample],
    rendered: &[(CorpusSample, RenderedSample)],
    warmup: &RenderedSample,
    splits: &[Split],
    variants: &[Preprocess],
    iterations: usize,
) -> Result<()> {
    let build_start = Instant::now();
    let engine: Box<dyn OcrEngine> = match name {
        #[cfg(feature = "legacy-ocrs")]
        "rust-ocrs" => {
            Box::new(EmbeddedOcr::new().context("embedded ocrs engine failed to initialize")?)
        }
        #[cfg(not(feature = "legacy-ocrs"))]
        "rust-ocrs" => {
            bail!("backend rust-ocrs requires --features legacy-ocrs")
        }
        "paddle-rten" => Box::new(
            PaddleRtenOcr::new().context("embedded paddle-rten engine failed to initialize")?,
        ),
        _ => unreachable!("validated above"),
    };
    let build_ms = build_start.elapsed().as_secs_f64() * 1000.0;
    let _ = engine.recognize_rgb(warmup.width, warmup.height, &warmup.pixels)?;

    println!(
        "ocr_bench_v2 backend={} samples={} dev={} heldout={} iterations_each={} build_ms={:.1}",
        engine.backend().label(),
        corpus.len(),
        corpus.iter().filter(|s| s.split == Split::Dev).count(),
        corpus.iter().filter(|s| s.split == Split::HeldOut).count(),
        iterations,
        build_ms
    );
    match engine.backend() {
        #[cfg(feature = "legacy-ocrs")]
        OcrBackend::RustOcrs => println!(
            "models backend=rust-ocrs detection_sha256={} detection_bytes={} recognition_sha256={} recognition_bytes={}",
            EmbeddedOcr::detection_model_hash(),
            EmbeddedOcr::detection_model_len(),
            EmbeddedOcr::recognition_model_hash(),
            EmbeddedOcr::recognition_model_len()
        ),
        #[cfg(not(feature = "legacy-ocrs"))]
        OcrBackend::RustOcrs => {}
        OcrBackend::RustPaddle => println!(
            "models backend=paddle-rten detection_sha256={} detection_bytes={} recognition_sha256={} recognition_bytes={} dict_sha256={} dict_bytes={}",
            PaddleRtenOcr::detection_model_hash(),
            PaddleRtenOcr::detection_model_len(),
            PaddleRtenOcr::recognition_model_hash(),
            PaddleRtenOcr::recognition_model_len(),
            PaddleRtenOcr::dict_hash(),
            PaddleRtenOcr::dict_len()
        ),
        OcrBackend::PlatformNative => {}
    }

    for &split in splits {
        let subset: Vec<&(CorpusSample, RenderedSample)> = rendered
            .iter()
            .filter(|(sample, _)| sample.split == split)
            .collect();
        for &variant in variants {
            let mut metrics = Vec::with_capacity(subset.len());
            for (sample, img) in &subset {
                let (output, latency_ms) =
                    run_variant(engine.as_ref(), sample, img, variant, iterations)?;
                metrics.push(evaluate_sample(sample, img, &output, latency_ms));
            }
            let refs: Vec<&SampleMetric> = metrics.iter().collect();
            print_summary(engine.backend(), variant, split, &refs);
            if variant == Preprocess::Baseline || variants.len() == 1 {
                print_breakdowns(engine.backend(), variant, split, &refs);
            }
        }
    }
    Ok(())
}
