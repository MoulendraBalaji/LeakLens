//! Reproducible SVG-to-PNG brand icon and splash generator (`cargo xtask icons`).

use anyhow::{Context, Result};
use resvg::tiny_skia::{Pixmap, Transform};
use resvg::usvg::{Options, Tree};
use std::fs;
use std::path::Path;

/// Renders all Android, iOS, splash, banner, and social-preview PNGs from master SVGs.
pub fn run(root: &Path) -> Result<()> {
    let brand = root.join("assets").join("brand");
    let out = brand.join("rendered");
    fs::create_dir_all(out.join("android"))?;
    fs::create_dir_all(out.join("ios"))?;
    fs::create_dir_all(out.join("splash"))?;

    let icon = fs::read(brand.join("squint-icon.svg")).context("missing squint-icon.svg")?;
    let mono =
        fs::read(brand.join("squint-icon-mono.svg")).context("missing squint-icon-mono.svg")?;
    let dark =
        fs::read(brand.join("squint-icon-dark.svg")).context("missing squint-icon-dark.svg")?;
    let fg =
        fs::read(brand.join("squint-adaptive-fg.svg")).context("missing squint-adaptive-fg.svg")?;
    let banner = fs::read(brand.join("squint-banner.svg")).context("missing squint-banner.svg")?;

    // Android adaptive layers + legacy densities + Play 512 px.
    for (name, size) in [
        ("ic_launcher_foreground.png", 432),
        ("ic_launcher_mdpi.png", 48),
        ("ic_launcher_hdpi.png", 72),
        ("ic_launcher_xhdpi.png", 96),
        ("ic_launcher_xxhdpi.png", 144),
        ("ic_launcher_xxxhdpi.png", 192),
        ("playstore_512.png", 512),
    ] {
        let src = if name == "ic_launcher_foreground.png" {
            &fg
        } else {
            &icon
        };
        render_png(src, size, size, &out.join("android").join(name), false)?;
    }
    render_png(
        &mono,
        432,
        432,
        &out.join("android").join("ic_launcher_monochrome.png"),
        false,
    )?;

    // iOS AppIcon set including 1024 px (opaque, no alpha) + dark & tinted variants.
    for size in [40, 58, 60, 80, 87, 120, 152, 167, 180] {
        let name = format!("AppIcon-{size}.png");
        render_png(&icon, size, size, &out.join("ios").join(name), true)?;
    }
    render_png(
        &icon,
        1024,
        1024,
        &out.join("ios").join("AppIcon-1024.png"),
        true,
    )?;
    render_png(
        &dark,
        1024,
        1024,
        &out.join("ios").join("AppIcon-1024-dark.png"),
        true,
    )?;
    render_png(
        &mono,
        1024,
        1024,
        &out.join("ios").join("AppIcon-1024-tinted.png"),
        false,
    )?;

    // Splash assets (Android 12 + iOS launch).
    render_png(
        &fg,
        512,
        512,
        &out.join("splash").join("android12-splash.png"),
        false,
    )?;
    render_png(
        &icon,
        512,
        512,
        &out.join("splash").join("ios-launch.png"),
        true,
    )?;

    // Note: readme-banner.png, logo-banner.png, and social-preview.png are
    // rendered by `cargo xtask banners` using headless Chromium + bundled OFL
    // variable fonts (Bricolage Grotesque, Doto, Martian Mono).
    let _ = banner;

    println!("icons: OK (rendered under assets/brand/rendered/)");
    Ok(())
}

fn render_png(svg: &[u8], width: u32, height: u32, dest: &Path, flatten_rgb: bool) -> Result<()> {
    let mut opt = Options::default();
    opt.fontdb_mut().load_system_fonts();
    let tree = Tree::from_data(svg, &opt)
        .with_context(|| format!("failed to parse SVG for {}", dest.display()))?;
    let mut pixmap = Pixmap::new(width, height).context("invalid pixmap dimensions")?;
    #[allow(clippy::cast_precision_loss)]
    let sx = width as f32 / tree.size().width();
    #[allow(clippy::cast_precision_loss)]
    let sy = height as f32 / tree.size().height();
    resvg::render(&tree, Transform::from_scale(sx, sy), &mut pixmap.as_mut());

    if flatten_rgb {
        let img = image::RgbaImage::from_raw(width, height, pixmap.take())
            .context("failed to wrap RGBA pixels")?;
        let rgb = image::DynamicImage::ImageRgba8(img).to_rgb8();
        rgb.save(dest)
            .with_context(|| format!("failed to save {}", dest.display()))?;
    } else {
        pixmap
            .save_png(dest)
            .with_context(|| format!("failed to save {}", dest.display()))?;
    }
    Ok(())
}
