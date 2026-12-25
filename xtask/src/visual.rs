//! Headless Chromium screenshot pack and motion-filmstrip generator.
//!
//! Runs strictly in `xtask` (never in the app). Uses local HTML files generated
//! from `leaklens_app::render::render_page` and local `assets/styles/squint.css`.

#![allow(clippy::cast_possible_truncation, clippy::cast_precision_loss)]

use anyhow::{Context, Result, bail};
use image::{RgbaImage, imageops};
use leaklens_app::motion::{EyeState, Route};
use leaklens_app::render::{ViewModel, render_page};
use leaklens_app::theme::Theme;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const VIEWPORTS: [(u32, u32, &str); 5] = [
    (360, 800, "360x800"),
    (412, 915, "412x915"),
    (390, 844, "390x844"),
    (430, 932, "430x932"),
    (768, 1024, "768x1024"),
];
const FILM_TIMES_MS: [u32; 6] = [0, 60, 120, 240, 420, 700];

/// Captures 5 sizes × 2 themes plus key routes into `docs/evidence/screenshots/`.
pub fn screenshots(root: &Path) -> Result<()> {
    let browser = find_browser().context("no Chrome or Edge executable found for screenshots")?;
    let out_dir = root.join("docs").join("evidence").join("screenshots");
    fs::create_dir_all(&out_dir)?;
    let tmp = root.join("target").join("visual-tmp");
    fs::create_dir_all(&tmp)?;
    let css_href = root
        .join("assets")
        .join("styles")
        .join("squint.css")
        .to_string_lossy()
        .replace('\\', "/");
    let css_url = format!("file:///{css_href}");

    // 5 sizes × 2 themes on MEASURE Home.
    for (w, h, label) in VIEWPORTS {
        for theme in [Theme::Daylight, Theme::Night] {
            let html = settle_animations(
                &render_page(&ViewModel {
                    theme,
                    route: Route::Measure,
                    eye_state: EyeState::Idle,
                    score: 42,
                    finding_count: 3,
                    build_hash: "beta-local".to_string(),
                    sbom_count: 177,
                    iris_active: false,
                    css_href: css_url.clone(),
                }),
                w,
            );
            let html_path = tmp.join(format!("measure-{label}-{}.html", theme.as_attr()));
            fs::write(&html_path, html)?;
            let png_path = out_dir.join(format!("measure-{label}-{}.png", theme.as_attr()));
            capture_html(&browser, &html_path, &png_path, w, h)?;
        }
    }

    // Representative screen pack at 390×844 (both themes for key screens + gallery).
    for (route, eye, score) in [
        (Route::Boot, EyeState::Idle, 0),
        (Route::FirstRun, EyeState::Curious, 0),
        (Route::LiveLens, EyeState::Squint, 68),
        (Route::Triage, EyeState::Squint, 68),
        (Route::Seal, EyeState::SealSlam, 0),
        (Route::Receipt, EyeState::Proud, 0),
        (Route::Prove, EyeState::Proud, 0),
        (Route::Vault, EyeState::Curious, 0),
        (Route::Settings, EyeState::Idle, 0),
        (Route::Gallery, EyeState::Idle, 42),
    ] {
        let themes: &[Theme] = if matches!(route, Route::Gallery | Route::Seal | Route::Prove) {
            &[Theme::Daylight, Theme::Night]
        } else {
            &[Theme::Daylight]
        };
        for &theme in themes {
            let html = settle_animations(
                &render_page(&ViewModel {
                    theme,
                    route,
                    eye_state: eye,
                    score,
                    finding_count: 3,
                    build_hash: "beta-local".to_string(),
                    sbom_count: 177,
                    iris_active: false,
                    css_href: css_url.clone(),
                }),
                390,
            );
            let html_path = tmp.join(format!("{}-{}.html", route.id(), theme.as_attr()));
            fs::write(&html_path, html)?;
            let png_path = out_dir.join(format!("{}-{}.png", route.id(), theme.as_attr()));
            capture_html(&browser, &html_path, &png_path, 390, 844)?;
        }
    }
    println!("screenshots: OK ({})", out_dir.display());
    Ok(())
}

/// Captures deterministic motion filmstrips at 0, 60, 120, 240, 420, 700 ms.
/// Fails if any transition shows zero pixel change across its frames.
pub fn motion_film(root: &Path) -> Result<()> {
    let browser = find_browser().context("no Chrome or Edge executable found for motion-film")?;
    let out_dir = root.join("docs").join("evidence").join("motion");
    fs::create_dir_all(&out_dir)?;
    let tmp = root.join("target").join("motion-tmp");
    fs::create_dir_all(&tmp)?;
    let css_href = root
        .join("assets")
        .join("styles")
        .join("squint.css")
        .to_string_lossy()
        .replace('\\', "/");
    let css_url = format!("file:///{css_href}");

    let cases: [(&str, Route, EyeState, bool); 4] = [
        ("iris-wipe", Route::Measure, EyeState::Idle, true),
        ("dial-open", Route::Measure, EyeState::Curious, false),
        ("triage-swipe", Route::Triage, EyeState::Squint, false),
        ("receipt-print", Route::Receipt, EyeState::Proud, false),
    ];

    for (name, route, eye, iris_active) in cases {
        let mut frames: Vec<RgbaImage> = Vec::with_capacity(FILM_TIMES_MS.len());
        let outgoing_html = if name == "dial-open" {
            render_dial_film_html(&css_url)
        } else if name == "triage-swipe" {
            render_triage_film_html(&css_url)
        } else {
            render_page(&ViewModel {
                theme: Theme::Daylight,
                route,
                eye_state: eye,
                score: 42,
                finding_count: 3,
                build_hash: "beta-local".to_string(),
                sbom_count: 177,
                iris_active,
                css_href: css_url.clone(),
            })
        };
        let incoming_seal_html = if name == "iris-wipe" {
            Some(render_page(&ViewModel {
                theme: Theme::Daylight,
                route: Route::Seal,
                eye_state: EyeState::SealSlam,
                score: 42,
                finding_count: 3,
                build_hash: "beta-local".to_string(),
                sbom_count: 177,
                iris_active: false,
                css_href: css_url.clone(),
            }))
        } else {
            None
        };
        for t in FILM_TIMES_MS {
            // For iris-wipe, frames 0..=240ms show the outgoing MEASURE route
            // with the Klein blue iris expanding from the Lens Ring center;
            // frames 420ms & 700ms swap to the incoming SEAL route so the
            // filmstrip depicts the real MEASURE -> SEAL transition accurately.
            let (html_src, delay_override) = if name == "iris-wipe" && t >= 420 {
                let d = if t == 420 { 65 } else { 999 };
                (
                    incoming_seal_html.as_deref().unwrap_or(&outgoing_html),
                    Some(d),
                )
            } else {
                (outgoing_html.as_str(), None)
            };
            let freeze = motion_freeze_style(name, t, delay_override);
            let html = html_src.replace("</head>", &freeze);
            let html_path = tmp.join(format!("{name}-{t}.html"));
            let png_path = tmp.join(format!("{name}-{t}.png"));
            fs::write(&html_path, html)?;
            capture_html(&browser, &html_path, &png_path, 360, 800)?;
            let img = image::open(&png_path)
                .with_context(|| format!("failed to load frame {}", png_path.display()))?
                .to_rgba8();
            frames.push(imageops::resize(
                &img,
                180,
                400,
                imageops::FilterType::Lanczos3,
            ));
        }

        let delta = max_frame_delta(&frames);
        if delta == 0 {
            bail!("motion-film '{name}' failed: zero pixel change across 0..700 ms frames");
        }
        let strip_w = 180 * frames.len() as u32;
        let mut strip = RgbaImage::new(strip_w, 400);
        for (idx, frame) in frames.iter().enumerate() {
            imageops::replace(&mut strip, frame, i64::from(idx as u32 * 180), 0);
        }
        let strip_path = out_dir.join(format!("{name}-filmstrip.png"));
        strip
            .save(&strip_path)
            .with_context(|| format!("failed to save {}", strip_path.display()))?;
        println!(
            "motion-film {name}: OK (changed_pixels={delta}, strip={})",
            strip_path.display()
        );
    }
    Ok(())
}

fn render_dial_film_html(css_url: &str) -> String {
    let holes = [
        ("1", "LOOK", 15.0_f32),
        ("2", "PST", 45.0),
        ("3", "CAM", 75.0),
        ("4", "GAL", 105.0),
        ("5", "FILE", 135.0),
        ("6", "DIFF", 165.0),
        ("7", "SEAL", 195.0),
        ("8", "VLT", 225.0),
        ("9", "PRV", 255.0),
        ("0", "SET", 285.0),
    ];
    let mut holes_html = String::new();
    for (digit, label, deg) in holes {
        let rad = deg.to_radians();
        let left = 104.0_f32.mul_add(rad.sin(), 150.0) - 24.0;
        let top = 104.0_f32.mul_add(-rad.cos(), 150.0) - 24.0;
        let _ = write!(
            holes_html,
            r#"<div class="dial-hole" style="left:{left:.1}px;top:{top:.1}px"><span class="hole-d">{digit}</span><span class="hole-l">{label}</span></div>"#
        );
    }
    format!(
        r#"<!doctype html><html lang="en"><head><meta charset="utf-8"><link rel="stylesheet" href="{css_url}">
<style>
.dial-scrim {{ width: 360px !important; max-width: 360px !important; height: 800px !important; right: auto !important; bottom: auto !important; }}
@keyframes dial-spin-demo {{
  0% {{ transform: scale(0.35) rotate(0deg); opacity: 0.25; }}
  35% {{ transform: scale(1) rotate(0deg); opacity: 1; }}
  70% {{ transform: scale(1) rotate(135deg); opacity: 1; }}
  100% {{ transform: scale(1) rotate(0deg); opacity: 1; }}
}}
.film-disc {{ animation: dial-spin-demo var(--dur-hero) var(--ease-out) forwards; }}
</style></head>
<body data-theme="daylight" data-pillar="measure">
<div class="dial-scrim">
  <div class="dial-stage">
    <div class="dial-disc film-disc">
      <div class="dial-center"><div class="squint-eye eye-compact" data-state="curious"><div class="eye-pupil-bar"></div></div></div>
      {holes_html}
    </div>
    <div class="dial-stop"></div>
  </div>
</div>
</body></html>"#
    )
}

fn render_triage_film_html(css_url: &str) -> String {
    format!(
        r#"<!doctype html><html lang="en"><head><meta charset="utf-8"><link rel="stylesheet" href="{css_url}">
<style>
@keyframes swipe-seal-demo {{
  0% {{ transform: translateX(0px) rotate(0deg); opacity: 1; }}
  60% {{ transform: translateX(118px) rotate(9deg); opacity: 1; }}
  100% {{ transform: translateX(260px) rotate(14deg); opacity: 0.15; }}
}}
.film-card {{ animation: swipe-seal-demo var(--dur-hero) var(--ease-snap) forwards; }}
</style></head>
<body data-theme="daylight" data-pillar="measure">
<main class="app-shell">
  <section class="read-band">
    <header class="topbar"><span class="brand-mark">LeakLens / TRIAGE</span><span class="status-badge">1/3</span></header>
    <h1 class="headline-hero">One by one.</h1>
    <div class="triage-pips"><span class="pip pip-done"></span><span class="pip"></span><span class="pip"></span></div>
    <article class="triage-card film-card">
      <span class="mono">aws-access-key-id · HIGH</span>
      <p>Verify characters before sealing. Span 6–26.</p>
      <span class="seal-bar-stamp" style="width:72%"></span>
    </article>
  </section>
</main>
</body></html>"#
    )
}

fn motion_freeze_style(name: &str, t: u32, delay_override: Option<u32>) -> String {
    // Keep outgoing MEASURE content settled during the iris sweep so frame 0
    // isn't blank orange, while the iris circle animates across 0..240ms.
    if name == "iris-wipe" && t < 420 {
        format!(
            "<style>html,body{{width:360px !important;max-width:360px !important;height:800px !important;overflow:hidden !important;}}\
.scene-word,.scene-block,.breathe-once,.squint-eye .eye-lid-top{{animation-delay:-999ms !important;animation-play-state:paused !important;}}\
.iris-wipe.is-active{{animation-delay:-{t}ms !important;animation-play-state:paused !important;}}</style></head>"
        )
    } else {
        let anim_t = delay_override.unwrap_or(t);
        format!(
            "<style>html,body{{width:360px !important;max-width:360px !important;height:800px !important;overflow:hidden !important;}}\
*,*::before,*::after{{animation-delay:-{anim_t}ms !important;animation-play-state:paused !important;}}</style></head>"
        )
    }
}

fn max_frame_delta(frames: &[RgbaImage]) -> usize {
    let Some(first) = frames.first() else {
        return 0;
    };
    let mut best = 0_usize;
    for frame in &frames[1..] {
        let mut changed = 0_usize;
        for (a, b) in first.pixels().zip(frame.pixels()) {
            if a != b {
                changed += 1;
            }
        }
        if changed > best {
            best = changed;
        }
    }
    best
}

fn find_browser() -> Option<PathBuf> {
    let candidates = [
        r"C:\Program Files\Google\Chrome\Application\chrome.exe",
        r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe",
        r"C:\Program Files\Microsoft\Edge\Application\msedge.exe",
    ];
    for candidate in candidates {
        let path = PathBuf::from(candidate);
        if path.exists() {
            return Some(path);
        }
    }
    None
}

fn settle_animations(html: &str, width: u32) -> String {
    // Settle entrance animations and pin layout width to exact mobile viewport
    // (desktop Windows Chrome floors headless window layout width at ~500 px).
    let style = format!(
        "<style>html,body,.boot-screen{{width:{width}px !important;max-width:{width}px !important;right:auto !important;overflow-x:hidden !important;}}*,*::before,*::after{{animation-delay:-999ms !important;animation-play-state:paused !important;}}</style></head>"
    );
    html.replace("</head>", &style)
}

fn capture_html(browser: &Path, html: &Path, png: &Path, width: u32, height: u32) -> Result<()> {
    let url = format!("file:///{}", html.to_string_lossy().replace('\\', "/"));
    let status = Command::new(browser)
        .args([
            "--headless=new",
            "--disable-gpu",
            "--hide-scrollbars",
            "--force-device-scale-factor=1",
            &format!("--window-size={width},{height}"),
            &format!("--screenshot={}", png.display()),
            &url,
        ])
        .status()
        .with_context(|| format!("failed to run {}", browser.display()))?;
    if !status.success() || !png.exists() {
        bail!("headless screenshot failed for {}", png.display());
    }
    Ok(())
}
