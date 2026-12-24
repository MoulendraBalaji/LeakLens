//! High-craft brand banners rendered with headless Chromium + bundled OFL fonts
//! (`Bricolage Grotesque`, `Doto`, `Martian Mono`). Zero remote URLs, zero AI slop.

use anyhow::{Context, Result, bail};
use std::fmt::Write;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Renders `readme-banner.png`, `logo-banner.png`, `social-preview.png`, and `motion-banner.png`.
pub fn render_banners(root: &Path) -> Result<()> {
    let browser = find_browser().context("no Chrome or Edge executable found for banners")?;
    let out = root.join("assets").join("brand").join("rendered");
    fs::create_dir_all(&out)?;
    let tmp = root.join("target").join("banner-tmp");
    fs::create_dir_all(&tmp)?;

    let fonts_dir = root
        .join("assets")
        .join("fonts")
        .join("squint")
        .to_string_lossy()
        .replace('\\', "/");
    let font_css = format!(
        "@font-face{{font-family:'Bricolage Grotesque';src:url('file:///{fonts_dir}/BricolageGrotesque.ttf') format('truetype');font-weight:200 800;font-stretch:75% 100%;}}\
@font-face{{font-family:'Doto';src:url('file:///{fonts_dir}/Doto.ttf') format('truetype');font-weight:100 900;}}\
@font-face{{font-family:'Martian Mono';src:url('file:///{fonts_dir}/MartianMono.ttf') format('truetype');font-weight:100 800;}}"
    );

    let hero_html = build_hero_banner(&font_css);
    let logo_html = build_logo_banner(&font_css);
    let social_html = build_social_banner(&font_css);

    for (name, html, w, h) in [
        ("readme-banner", hero_html, 1280, 440),
        ("logo-banner", logo_html, 1280, 260),
        ("social-preview", social_html, 1280, 640),
    ] {
        let html_path = tmp.join(format!("{name}.html"));
        let png_path = out.join(format!("{name}.png"));
        fs::write(&html_path, html)?;
        capture(&browser, &html_path, &png_path, w, h)?;
        println!("banner {name}: OK ({w}x{h} -> {})", png_path.display());
    }

    // Build motion-banner.png only if the real iris-wipe frame captures exist.
    let motion_tmp = root.join("target").join("motion-tmp");
    let all_frames_exist = [0, 60, 120, 240, 420, 700]
        .iter()
        .all(|t| motion_tmp.join(format!("iris-wipe-{t}.png")).exists());
    if all_frames_exist {
        let motion_html = build_motion_banner(&font_css, &motion_tmp);
        let html_path = tmp.join("motion-banner.html");
        let png_path = out.join("motion-banner.png");
        fs::write(&html_path, motion_html)?;
        capture(&browser, &html_path, &png_path, 1280, 560)?;
        println!(
            "banner motion-banner: OK (1280x560 -> {})",
            png_path.display()
        );
    } else {
        println!("banner motion-banner: skipped (run `cargo xtask motion-film` first)");
    }
    Ok(())
}

fn reticle_svg(size: u32, ring_color: &str, eye_bg: &str, pupil_color: &str) -> String {
    let mut ticks = String::new();
    for deg in (0..360).step_by(10) {
        let inner = if deg % 90 == 0 {
            162
        } else if deg % 30 == 0 {
            172
        } else {
            180
        };
        let stroke_w = if deg % 30 == 0 { 3.0 } else { 1.5 };
        let _ = write!(
            ticks,
            "<line x1=\"210\" y1=\"{}\" x2=\"210\" y2=\"16\" stroke=\"{ring_color}\" stroke-width=\"{stroke_w}\" transform=\"rotate({deg} 210 210)\"/>",
            210 - inner
        );
    }
    format!(
        "<svg width=\"{size}\" height=\"{size}\" viewBox=\"0 0 420 420\" xmlns=\"http://www.w3.org/2000/svg\">\
{ticks}\
<circle cx=\"210\" cy=\"210\" r=\"142\" fill=\"{eye_bg}\" stroke=\"#111110\" stroke-width=\"10\"/>\
<circle cx=\"210\" cy=\"210\" r=\"118\" fill=\"none\" stroke=\"#111110\" stroke-width=\"2\" opacity=\"0.2\"/>\
<rect x=\"176\" y=\"178\" width=\"122\" height=\"64\" fill=\"{pupil_color}\"/>\
<line x1=\"210\" y1=\"0\" x2=\"210\" y2=\"40\" stroke=\"#111110\" stroke-width=\"3\"/>\
<line x1=\"210\" y1=\"380\" x2=\"210\" y2=\"420\" stroke=\"#111110\" stroke-width=\"3\"/>\
<line x1=\"0\" y1=\"210\" x2=\"40\" y2=\"210\" stroke=\"#111110\" stroke-width=\"3\"/>\
<line x1=\"380\" y1=\"210\" x2=\"420\" y2=\"210\" stroke=\"#111110\" stroke-width=\"3\"/>\
</svg>"
    )
}

fn build_hero_banner(font_css: &str) -> String {
    let eye = reticle_svg(320, "#111110", "#F2EEE6", "#111110");
    format!(
        "<!doctype html><html><head><meta charset=\"utf-8\"><style>\
{font_css}\
*{{box-sizing:border-box;margin:0;padding:0;}}\
html,body{{width:1280px;height:440px;overflow:hidden;background:#0E0E0D;color:#F2EEE6;font-family:'Bricolage Grotesque',sans-serif;}}\
.frame{{display:grid;grid-template-columns:420px 1fr;width:1280px;height:440px;border:3px solid #F2EEE6;}}\
.left{{background:#FF4B1F;border-right:3px solid #F2EEE6;display:flex;flex-direction:column;align-items:center;justify-content:center;position:relative;padding:24px;}}\
.corner{{position:absolute;font-family:'Martian Mono',monospace;font-size:11px;font-weight:700;color:#111110;letter-spacing:0.08em;}}\
.tl{{top:16px;left:18px;}}.tr{{top:16px;right:18px;}}.bl{{bottom:16px;left:18px;}}.br{{bottom:16px;right:18px;}}\
.right{{display:flex;flex-direction:column;justify-content:space-between;background:#0E0E0D;}}\
.meta-bar{{display:flex;justify-content:space-between;align-items:center;padding:18px 40px;border-bottom:2px solid #2A2927;font-family:'Martian Mono',monospace;font-size:12px;font-weight:700;letter-spacing:0.08em;color:#E4DFD3;}}\
.pill{{background:#FF4B1F;color:#111110;padding:5px 14px;border-radius:9999px;font-weight:800;}}\
.center{{padding:16px 40px 12px 40px;display:flex;flex-direction:column;gap:14px;}}\
.wordmark{{font-size:128px;font-weight:800;line-height:0.84;letter-spacing:-0.045em;font-variation-settings:'opsz' 96,'wdth' 85,'wght' 800;color:#F2EEE6;}}\
.tagline{{font-size:30px;font-weight:600;letter-spacing:-0.015em;color:#E4DFD3;display:flex;align-items:center;gap:10px;}}\
.redact{{display:inline-block;background:#FF4B1F;color:#111110;padding:0 10px 2px 10px;font-weight:800;}}\
.bottom-bar{{display:grid;grid-template-columns:1fr auto;border-top:2px solid #2A2927;}}\
.pillars{{display:flex;align-items:stretch;}}\
.p-chip{{display:flex;align-items:center;gap:10px;padding:16px 26px;font-family:'Martian Mono',monospace;font-size:13px;font-weight:800;letter-spacing:0.08em;border-right:2px solid #2A2927;}}\
.dot{{width:12px;height:12px;display:inline-block;}}\
.d-m{{background:#FF4B1F;}}.d-s{{background:#1F3BFF;}}.d-p{{background:#BFF3D2;}}\
.stats{{display:flex;align-items:stretch;}}\
.stat{{padding:10px 24px;border-left:2px solid #2A2927;display:flex;flex-direction:column;justify-content:center;align-items:flex-end;}}\
.stat-n{{font-family:'Doto',monospace;font-size:34px;font-weight:800;line-height:0.95;color:#FF4B1F;}}\
.stat-n.mint{{color:#BFF3D2;}}\
.stat-l{{font-family:'Martian Mono',monospace;font-size:10px;font-weight:700;letter-spacing:0.08em;color:#E4DFD3;margin-top:2px;}}\
</style></head><body>\
<div class=\"frame\">\
  <div class=\"left\">\
    <span class=\"corner tl\">SQ-01</span>\
    <span class=\"corner tr\">OPTICAL</span>\
    {eye}\
    <span class=\"corner bl\">AIR-GAPPED</span>\
    <span class=\"corner br\">100% RUST</span>\
  </div>\
  <div class=\"right\">\
    <div class=\"meta-bar\">\
      <span>POCKET EXPOSURE INSTRUMENT</span>\
      <span class=\"pill\">BETA · OFFLINE</span>\
    </div>\
    <div class=\"center\">\
      <div class=\"wordmark\">LeakLens</div>\
      <div class=\"tagline\">Measure what you <span class=\"redact\">expose.</span></div>\
    </div>\
    <div class=\"bottom-bar\">\
      <div class=\"pillars\">\
        <div class=\"p-chip\"><span class=\"dot d-m\"></span>MEASURE</div>\
        <div class=\"p-chip\"><span class=\"dot d-s\"></span>SEAL</div>\
        <div class=\"p-chip\"><span class=\"dot d-p\"></span>PROVE</div>\
      </div>\
      <div class=\"stats\">\
        <div class=\"stat\"><span class=\"stat-n\">42</span><span class=\"stat-l\">RULES</span></div>\
        <div class=\"stat\"><span class=\"stat-n mint\">00</span><span class=\"stat-l\">NET CRATES</span></div>\
      </div>\
    </div>\
  </div>\
</div>\
</body></html>"
    )
}

fn build_logo_banner(font_css: &str) -> String {
    let eye = reticle_svg(156, "#F2EEE6", "#FF4B1F", "#111110");
    format!(
        "<!doctype html><html><head><meta charset=\"utf-8\"><style>\
{font_css}\
*{{box-sizing:border-box;margin:0;padding:0;}}\
html,body{{width:1280px;height:260px;overflow:hidden;background:#0E0E0D;color:#F2EEE6;font-family:'Bricolage Grotesque',sans-serif;}}\
.wrap{{width:1280px;height:260px;display:flex;align-items:center;justify-content:center;gap:48px;border:3px solid #2A2927;position:relative;}}\
.tick-strip{{position:absolute;bottom:0;left:0;right:0;height:12px;display:flex;justify-content:space-between;padding:0 24px;}}\
.t{{width:2px;height:12px;background:#2A2927;}}\
.t.m{{background:#FF4B1F;height:12px;}}\
.mark-text{{font-size:132px;font-weight:800;line-height:0.85;letter-spacing:-0.05em;font-variation-settings:'opsz' 96,'wdth' 88,'wght' 800;color:#F2EEE6;}}\
.bar{{width:18px;height:112px;background:#FF4B1F;}}\
</style></head><body>\
<div class=\"wrap\">\
  {eye}\
  <div class=\"bar\"></div>\
  <div class=\"mark-text\">LeakLens</div>\
  <div class=\"tick-strip\">{}</div>\
</div>\
</body></html>",
        (0..48)
            .map(|i| if i % 8 == 0 {
                "<span class=\"t m\"></span>"
            } else {
                "<span class=\"t\"></span>"
            })
            .collect::<String>()
    )
}

fn build_social_banner(font_css: &str) -> String {
    let eye = reticle_svg(360, "#111110", "#F2EEE6", "#111110");
    format!(
        "<!doctype html><html><head><meta charset=\"utf-8\"><style>\
{font_css}\
*{{box-sizing:border-box;margin:0;padding:0;}}\
html,body{{width:1280px;height:640px;overflow:hidden;background:#0E0E0D;color:#F2EEE6;font-family:'Bricolage Grotesque',sans-serif;}}\
.grid{{display:grid;grid-template-columns:1fr 480px;width:1280px;height:640px;border:4px solid #F2EEE6;}}\
.l{{padding:48px 56px;display:flex;flex-direction:column;justify-content:space-between;}}\
.r{{background:#FF4B1F;border-left:4px solid #F2EEE6;display:flex;align-items:center;justify-content:center;position:relative;}}\
.top{{display:flex;justify-content:space-between;font-family:'Martian Mono',monospace;font-size:14px;font-weight:700;letter-spacing:0.08em;color:#E4DFD3;}}\
.wordmark{{font-size:138px;font-weight:800;line-height:0.84;letter-spacing:-0.05em;font-variation-settings:'opsz' 96,'wdth' 85,'wght' 800;}}\
.tag{{font-size:38px;font-weight:600;color:#E4DFD3;margin-top:20px;}}\
.doto{{font-family:'Doto',monospace;font-size:48px;font-weight:800;color:#BFF3D2;line-height:1;}}\
.row{{display:flex;gap:14px;align-items:center;}}\
.chip{{padding:10px 20px;font-family:'Martian Mono',monospace;font-size:14px;font-weight:800;border:2px solid #F2EEE6;}}\
.c-m{{background:#FF4B1F;color:#111110;border-color:#FF4B1F;}}\
.c-s{{background:#1F3BFF;color:#F2EEE6;border-color:#1F3BFF;}}\
.c-p{{background:#BFF3D2;color:#111110;border-color:#BFF3D2;}}\
.corner{{position:absolute;bottom:20px;right:24px;font-family:'Martian Mono',monospace;font-size:12px;font-weight:800;color:#111110;letter-spacing:0.08em;}}\
</style></head><body>\
<div class=\"grid\">\
  <div class=\"l\">\
    <div class=\"top\"><span>OFFLINE · PURE RUST</span><span>SQUINT ENGINE</span></div>\
    <div>\
      <div class=\"wordmark\">LeakLens</div>\
      <div class=\"tag\">Measure what you expose.</div>\
    </div>\
    <div class=\"row\" style=\"justify-content:space-between;\">\
      <div class=\"row\">\
        <span class=\"chip c-m\">MEASURE</span>\
        <span class=\"chip c-s\">SEAL</span>\
        <span class=\"chip c-p\">PROVE</span>\
      </div>\
      <span class=\"doto\">42/00</span>\
    </div>\
  </div>\
  <div class=\"r\">{eye}<span class=\"corner\">SQ-01 / NO NETWORK</span></div>\
</div>\
</body></html>"
    )
}

fn build_motion_banner(font_css: &str, motion_tmp: &Path) -> String {
    let dir = motion_tmp.to_string_lossy().replace('\\', "/");
    let meta: [(u32, &str, &str); 6] = [
        (0, "REST", "MEASURE FIELD"),
        (60, "IRIS EXPAND", "SCALE FROM RING"),
        (120, "SWEEP 72%", "COVERS HEADLINE"),
        (240, "FULL COVER", "SWAP UNDER IRIS"),
        (420, "REVEAL SEAL", "WORDS RISE IN"),
        (700, "SETTLED", "DETENT LOCKED"),
    ];
    let mut cards = String::new();
    for (idx, (t, tag, sub)) in meta.iter().enumerate() {
        let accent = if *t < 240 { "#FF4B1F" } else { "#5C73FF" };
        let num = format!("{t:03}");
        let step = format!("0{}", idx + 1);
        let _ = write!(
            cards,
            "<div class=\"card\">\
  <div class=\"card-head\">\
    <span class=\"step\">{step}</span>\
    <span class=\"ts\" style=\"color:{accent}\">{num}<small>ms</small></span>\
  </div>\
  <div class=\"viewport\">\
    <img src=\"file:///{dir}/iris-wipe-{t}.png\" alt=\"iris-wipe {num}ms\" />\
  </div>\
  <div class=\"card-foot\">\
    <span class=\"tag\">{tag}</span>\
    <span class=\"sub\">{sub}</span>\
  </div>\
</div>"
        );
    }
    format!(
        "<!doctype html><html><head><meta charset=\"utf-8\"><style>\
{font_css}\
*{{box-sizing:border-box;margin:0;padding:0;}}\
html,body{{width:1280px;height:560px;overflow:hidden;background:#0E0E0D;color:#F2EEE6;font-family:'Bricolage Grotesque',sans-serif;}}\
.shell{{width:1280px;height:560px;border:3px solid #F2EEE6;display:flex;flex-direction:column;background:#0E0E0D;overflow:hidden;}}\
.header{{display:grid;grid-template-columns:1fr auto;align-items:center;padding:16px 28px 12px 28px;border-bottom:2px solid #2A2927;gap:16px;flex-shrink:0;}}\
.title-row{{display:flex;align-items:baseline;gap:18px;}}\
.title{{font-size:36px;font-weight:800;line-height:0.95;letter-spacing:-0.03em;font-variation-settings:'opsz' 72,'wdth' 90,'wght' 800;}}\
.subtitle{{font-family:'Martian Mono',monospace;font-size:11.5px;font-weight:700;letter-spacing:0.06em;color:#E4DFD3;}}\
.route-pill{{display:inline-flex;align-items:center;gap:10px;border:2px solid #F2EEE6;padding:6px 14px;border-radius:9999px;font-family:'Martian Mono',monospace;font-size:11px;font-weight:800;letter-spacing:0.06em;}}\
.sw{{width:12px;height:12px;display:inline-block;}}\
.sw-m{{background:#FF4B1F;}}.sw-s{{background:#1F3BFF;}}\
.strip{{display:grid;grid-template-columns:repeat(6, 1fr);gap:14px;padding:14px 28px;flex:1;min-height:0;align-items:stretch;}}\
.card{{display:flex;flex-direction:column;border:2px solid #2A2927;background:#141413;overflow:hidden;min-height:0;}}\
.card-head{{display:flex;justify-content:space-between;align-items:baseline;padding:6px 10px;border-bottom:2px solid #2A2927;background:#0E0E0D;flex-shrink:0;}}\
.step{{font-family:'Martian Mono',monospace;font-size:10px;font-weight:700;color:#E4DFD3;opacity:0.75;}}\
.ts{{font-family:'Doto',monospace;font-size:20px;font-weight:800;line-height:1;font-variant-numeric:tabular-nums;}}\
.ts small{{font-family:'Martian Mono',monospace;font-size:9px;margin-left:1px;color:#E4DFD3;font-weight:700;}}\
.viewport{{flex:1;min-height:0;display:flex;align-items:center;justify-content:center;background:#0E0E0D;padding:8px;overflow:hidden;}}\
.viewport img{{height:100%;max-height:336px;width:auto;display:block;border:2px solid #2A2927;}}\
.card-foot{{display:flex;flex-direction:column;gap:2px;padding:6px 10px;border-top:2px solid #2A2927;background:#0E0E0D;flex-shrink:0;}}\
.tag{{font-family:'Martian Mono',monospace;font-size:10px;font-weight:800;letter-spacing:0.05em;color:#F2EEE6;}}\
.sub{{font-family:'Martian Mono',monospace;font-size:8.5px;font-weight:600;letter-spacing:0.04em;color:#E4DFD3;opacity:0.78;}}\
.progress{{height:6px;display:grid;grid-template-columns:1fr 1fr;border-top:2px solid #2A2927;flex-shrink:0;}}\
.p-m{{background:#FF4B1F;}}.p-s{{background:#1F3BFF;}}\
.footer{{display:flex;justify-content:space-between;align-items:center;padding:10px 28px;font-family:'Martian Mono',monospace;font-size:10.5px;font-weight:700;letter-spacing:0.06em;color:#E4DFD3;background:#0E0E0D;border-top:2px solid #2A2927;flex-shrink:0;}}\
.ok{{color:#BFF3D2;}}\
</style></head><body>\
<div class=\"shell\">\
  <div class=\"header\">\
    <div class=\"title-row\">\
      <span class=\"title\">Iris Wipe</span>\
      <span class=\"subtitle\">TRANSITION FILMSTRIP · COMPOSITOR-ONLY · REAL CHROMIUM FRAMES</span>\
    </div>\
    <div class=\"route-pill\">\
      <span class=\"sw sw-m\"></span>MEASURE<span style=\"opacity:.6\">→</span><span class=\"sw sw-s\"></span>SEAL\
    </div>\
  </div>\
  <div class=\"strip\">{cards}</div>\
  <div class=\"progress\"><div class=\"p-m\"></div><div class=\"p-s\"></div></div>\
  <div class=\"footer\">\
    <span>--dur-scene: 420ms &nbsp;·&nbsp; --ease-out: cubic-bezier(.16,1,.3,1)</span>\
    <span>BLUE CIRCLE = .iris-wipe (transform: scale 0 → 1.05)</span>\
    <span class=\"ok\">TRANSFORM + OPACITY ONLY</span>\
  </div>\
</div>\
</body></html>"
    )
}

fn find_browser() -> Option<PathBuf> {
    for candidate in [
        r"C:\Program Files\Google\Chrome\Application\chrome.exe",
        r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe",
        r"C:\Program Files\Microsoft\Edge\Application\msedge.exe",
    ] {
        let path = PathBuf::from(candidate);
        if path.exists() {
            return Some(path);
        }
    }
    None
}

fn capture(browser: &Path, html: &Path, png: &Path, width: u32, height: u32) -> Result<()> {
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
        .with_context(|| format!("failed to spawn {}", browser.display()))?;
    if !status.success() || !png.exists() {
        bail!("banner capture failed for {}", png.display());
    }
    Ok(())
}
