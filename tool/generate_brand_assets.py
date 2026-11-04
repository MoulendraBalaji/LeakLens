#!/usr/bin/env python3
"""Generate every LeakLens brand asset from one geometry definition.

The mark is an aperture/lens with a redaction bar stamped across it. SVG files
are the design masters; PNG exports are rendered from the same coordinates so
the launcher, splash, iOS, and web assets stay in sync.

Requires Pillow (``python -m pip install pillow``). Run from the repository
root or anywhere else:

    python tool/generate_brand_assets.py

No network access is used.
"""

from __future__ import annotations

import json
import math
import os
from pathlib import Path
from xml.sax.saxutils import escape

from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parents[1]

# Bureau palette (kept in sync with lib/theme/neo_theme.dart).
PAPER = (242, 235, 221)
SURFACE = (250, 245, 233)
INK = (22, 18, 12)
INK_SECONDARY = (94, 83, 67)
MUTED = (139, 127, 107)
RED = (163, 42, 32)
GREEN = (62, 107, 79)
BLUE = (51, 86, 111)

PAPER_HEX = "#F2EBDD"
SURFACE_HEX = "#FAF5E9"
INK_HEX = "#16120C"
INK_SECONDARY_HEX = "#5E5343"
MUTED_HEX = "#8B7F6B"
RED_HEX = "#A32A20"
GREEN_HEX = "#3E6B4F"
BLUE_HEX = "#33566F"

# Geometry in a 1024x1024 design space.
C = 512.0
R_OUTER = 330.0
W_OUTER = 44.0
R_INNER = 178.0
W_INNER = 26.0
SPOKE_IN = 196.0
SPOKE_OUT = 312.0
W_SPOKE = 24.0
BAR = (150.0, 470.0, 874.0, 554.0)
W_BAR = 20.0
SPOKE_ANGLES = (30.0, 90.0, 150.0, 210.0, 270.0, 330.0)

SUPERSAMPLE = 4

WINDIR = Path(os.environ.get("WINDIR", "C:/Windows"))
FONT_DIR = WINDIR / "Fonts"
FONT_SERIF = FONT_DIR / "georgiab.ttf"
FONT_SERIF_REGULAR = FONT_DIR / "georgia.ttf"
FONT_MONO = FONT_DIR / "consolab.ttf"
FONT_MONO_REGULAR = FONT_DIR / "consola.ttf"


# ---------------------------------------------------------------------------
# Shared geometry helpers
# ---------------------------------------------------------------------------


def _point(angle: float, radius: float) -> tuple[float, float]:
    a = math.radians(angle)
    return C + math.cos(a) * radius, C + math.sin(a) * radius


def _spokes() -> list[tuple[float, float, float, float]]:
    return [
        (*_point(angle, SPOKE_IN), *_point(angle, SPOKE_OUT))
        for angle in SPOKE_ANGLES
    ]


def _circle_path(radius: float) -> str:
    left = C - radius
    right = C + radius
    return (
        f"M{left:g},{C:g} "
        f"a{radius:g},{radius:g} 0 1,0 {right - left:g},0 "
        f"a{radius:g},{radius:g} 0 1,0 {-(right - left):g},0"
    )


def _bar_path() -> str:
    x0, y0, x1, y1 = BAR
    return f"M{x0:g},{y0:g} H{x1:g} V{y1:g} H{x0:g} Z"


# ---------------------------------------------------------------------------
# SVG masters
# ---------------------------------------------------------------------------


def mark_svg_group(*, monochrome: bool = False, compact: bool = False) -> str:
    ink = "#000000" if monochrome else INK_HEX
    accent = "#000000" if monochrome else RED_HEX
    outer_width = 56 if compact else W_OUTER
    inner_width = 34 if compact else W_INNER
    parts = []
    if not compact:
        parts.append(
            f'<g fill="none" stroke="{ink}" stroke-width="{W_SPOKE:g}" '
            'stroke-linecap="square">'
        )
        for x0, y0, x1, y1 in _spokes():
            parts.append(
                f'<line x1="{x0:.2f}" y1="{y0:.2f}" '
                f'x2="{x1:.2f}" y2="{y1:.2f}" />'
            )
        parts.append("</g>")
    parts.append(
        f'<circle cx="{C:g}" cy="{C:g}" r="{R_OUTER:g}" fill="none" '
        f'stroke="{ink}" stroke-width="{outer_width:g}" />'
    )
    parts.append(
        f'<circle cx="{C:g}" cy="{C:g}" r="{R_INNER:g}" fill="none" '
        f'stroke="{accent}" stroke-width="{inner_width:g}" />'
    )
    parts.append(
        f'<path d="{_bar_path()}" fill="{accent}" stroke="{ink}" '
        f'stroke-width="{W_BAR:g}" />'
    )
    return "\n  ".join(parts)


def write_mark_svg(
    path: Path,
    *,
    background: str | None,
    monochrome: bool = False,
    compact: bool = False,
    scale: float = 1.0,
    width: int = 1024,
    height: int = 1024,
) -> None:
    body = mark_svg_group(monochrome=monochrome, compact=compact)
    if scale != 1.0:
        body = (
            f'<g transform="translate({C:g} {C:g}) scale({scale:g}) '
            f'translate({-C:g} {-C:g})">\n  {body}\n  </g>'
        )
    bg = f'<rect width="1024" height="1024" fill="{background}" />\n  ' if background else ""
    svg = (
        '<svg xmlns="http://www.w3.org/2000/svg" '
        f'viewBox="0 0 1024 1024" width="{width}" height="{height}" '
        'role="img" aria-label="LeakLens lens and redaction bar">\n'
        f"  {bg}{body}\n"
        "</svg>\n"
    )
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(svg, encoding="utf-8")


def write_banner_svg(path: Path, *, width: int, height: int, layout: dict) -> None:
    mark_size = layout["mark_size"]
    mark_x = layout["mark_x"]
    mark_y = layout["mark_y"]
    scale = mark_size / 1024.0
    mark = mark_svg_group()
    lines = [
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {width} {height}" '
        f'width="{width}" height="{height}" role="img" '
        'aria-label="LeakLens — The Redaction Bureau">',
        f'  <rect width="{width}" height="{height}" fill="{PAPER_HEX}" />',
        f'  <rect x="{layout["rule_x"]}" y="{layout["rule_y"]}" width="4" '
        f'height="{layout["rule_h"]}" fill="{RED_HEX}" />',
        f'  <g transform="translate({mark_x} {mark_y}) scale({scale:.6f})">',
        f"    {mark}",
        "  </g>",
        f'  <text x="{layout["text_x"]}" y="{layout["title_y"]}" '
        f'font-family="Georgia, serif" font-size="{layout["title_size"]}" '
        f'font-weight="bold" fill="{INK_HEX}">LeakLens</text>',
        f'  <text x="{layout["text_x"]}" y="{layout["subtitle_y"]}" '
        f'font-family="Consolas, monospace" font-size="{layout["subtitle_size"]}" '
        f'font-weight="bold" letter-spacing="4" fill="{RED_HEX}">'
        "THE REDACTION BUREAU</text>",
        f'  <text x="{layout["text_x"]}" y="{layout["tagline_y"]}" '
        f'font-family="Consolas, monospace" font-size="{layout["tagline_size"]}" '
        f'fill="{INK_SECONDARY_HEX}">ON-DEVICE CREDENTIAL SCANNER</text>',
        f'  <text x="{layout["text_x"]}" y="{layout["promise_y"]}" '
        f'font-family="Consolas, monospace" font-size="{layout["promise_size"]}" '
        f'fill="{MUTED_HEX}">NO NETWORK · NO UPLOAD · NO RAW SECRETS</text>',
        f'  <rect x="{layout["stamp_x"]}" y="{layout["stamp_y"]}" '
        f'width="{layout["stamp_w"]}" height="{layout["stamp_h"]}" '
        f'fill="none" stroke="{GREEN_HEX}" stroke-width="3" />',
        f'  <text x="{layout["stamp_x"] + 18}" '
        f'y="{layout["stamp_y"] + layout["stamp_h"] * 0.66:.0f}" '
        f'font-family="Consolas, monospace" font-size="{layout["stamp_size"]}" '
        f'font-weight="bold" letter-spacing="3" fill="{GREEN_HEX}">'
        "VERIFIED ON-DEVICE</text>",
        f'  <rect x="{layout["text_x"]}" y="{height - 42}" width="{width - layout["text_x"] - 60}" '
        f'height="2" fill="{INK_HEX}" opacity="0.35" />',
        "</svg>\n",
    ]
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text("\n".join(lines), encoding="utf-8")


def write_wordmark_svg(path: Path) -> None:
    mark = mark_svg_group()
    svg = f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1600 400" width="1600" height="400" role="img" aria-label="LeakLens wordmark">
  <g transform="translate(40 50) scale({300 / 1024:.6f})">
    {mark}
  </g>
  <text x="390" y="215" font-family="Georgia, serif" font-size="140" font-weight="bold" fill="{INK_HEX}">LeakLens</text>
  <text x="396" y="285" font-family="Consolas, monospace" font-size="30" font-weight="bold" letter-spacing="4" fill="{RED_HEX}">THE REDACTION BUREAU</text>
  <text x="396" y="335" font-family="Consolas, monospace" font-size="24" fill="{INK_SECONDARY_HEX}">ON-DEVICE CREDENTIAL SCANNER</text>
</svg>
"""
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(svg, encoding="utf-8")


# ---------------------------------------------------------------------------
# PNG rendering
# ---------------------------------------------------------------------------


def render_mark(
    target: int,
    *,
    background: tuple[int, int, int] | None = None,
    scale: float = 1.0,
    compact: bool = False,
    monochrome: bool = False,
) -> Image.Image:
    size = target * SUPERSAMPLE
    if background is None:
        image = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    else:
        image = Image.new("RGBA", (size, size), (*background, 255))
    draw = ImageDraw.Draw(image)

    ink = (0, 0, 0, 255) if monochrome else (*INK, 255)
    accent = (0, 0, 0, 255) if monochrome else (*RED, 255)
    unit = size / 1024.0 * scale
    cx = cy = size / 2.0

    def px(value: float) -> float:
        return cx + (value - C) * unit

    def width(value: float) -> int:
        return max(1, round(value * unit))

    if not compact:
        spoke_width = width(W_SPOKE)
        for x0, y0, x1, y1 in _spokes():
            a = (px(x0), px(y0))
            b = (px(x1), px(y1))
            draw.line([a, b], fill=ink, width=spoke_width)
            half = spoke_width / 2.0
            for x, y in (a, b):
                draw.rectangle(
                    [x - half, y - half, x + half, y + half],
                    fill=ink,
                )

    outer_width = 56 if compact else W_OUTER
    inner_width = 34 if compact else W_INNER
    outer_r = R_OUTER * unit
    inner_r = R_INNER * unit
    draw.ellipse(
        [cx - outer_r, cy - outer_r, cx + outer_r, cy + outer_r],
        outline=ink,
        width=width(outer_width),
    )
    draw.ellipse(
        [cx - inner_r, cy - inner_r, cx + inner_r, cy + inner_r],
        outline=accent,
        width=width(inner_width),
    )

    x0, y0, x1, y1 = BAR
    draw.rectangle(
        [px(x0), px(y0), px(x1), px(y1)],
        fill=accent,
        outline=ink,
        width=width(W_BAR),
    )

    return image.resize((target, target), Image.LANCZOS)


def save_png(image: Image.Image, path: Path, *, opaque: bool = False) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    out = image.convert("RGB") if opaque else image
    out.save(path, "PNG", optimize=True)


def _font(path: Path, size: int) -> ImageFont.FreeTypeFont:
    return ImageFont.truetype(str(path), size=size)


def draw_tracked(
    draw: ImageDraw.ImageDraw,
    xy: tuple[int, int],
    text: str,
    font: ImageFont.FreeTypeFont,
    fill: tuple[int, int, int],
    tracking: int,
) -> None:
    x, y = xy
    for character in text:
        draw.text((x, y), character, font=font, fill=fill)
        x += draw.textlength(character, font=font) + tracking


def render_banner(
    path: Path,
    *,
    width: int,
    height: int,
    layout: dict,
) -> None:
    image = Image.new("RGB", (width, height), PAPER)
    draw = ImageDraw.Draw(image)

    mark_size = layout["mark_size"]
    mark = render_mark(
        mark_size,
        background=None,
        scale=0.92,
        compact=False,
    )
    image.paste(mark, (layout["mark_x"], layout["mark_y"]), mark)

    draw.rectangle(
        [
            layout["rule_x"],
            layout["rule_y"],
            layout["rule_x"] + 4,
            layout["rule_y"] + layout["rule_h"],
        ],
        fill=RED,
    )

    title_font = _font(FONT_SERIF, layout["title_size"])
    subtitle_font = _font(FONT_MONO, layout["subtitle_size"])
    tagline_font = _font(FONT_MONO_REGULAR, layout["tagline_size"])
    promise_font = _font(FONT_MONO_REGULAR, layout["promise_size"])
    stamp_font = _font(FONT_MONO, layout["stamp_size"])

    draw.text(
        (layout["text_x"], layout["title_y"] - layout["title_size"]),
        "LeakLens",
        font=title_font,
        fill=INK,
    )
    draw_tracked(
        draw,
        (layout["text_x"], layout["subtitle_y"] - layout["subtitle_size"]),
        "THE REDACTION BUREAU",
        subtitle_font,
        RED,
        4,
    )
    draw.text(
        (layout["text_x"], layout["tagline_y"] - layout["tagline_size"]),
        "ON-DEVICE CREDENTIAL SCANNER",
        font=tagline_font,
        fill=INK_SECONDARY,
    )
    draw.text(
        (layout["text_x"], layout["promise_y"] - layout["promise_size"]),
        "NO NETWORK · NO UPLOAD · NO RAW SECRETS",
        font=promise_font,
        fill=MUTED,
    )

    stamp = (
        layout["stamp_x"],
        layout["stamp_y"],
        layout["stamp_x"] + layout["stamp_w"],
        layout["stamp_y"] + layout["stamp_h"],
    )
    draw.rectangle(stamp, outline=GREEN, width=3)
    draw_tracked(
        draw,
        (stamp[0] + 18, stamp[1] + layout["stamp_h"] // 2 - layout["stamp_size"] // 2),
        "VERIFIED ON-DEVICE",
        stamp_font,
        GREEN,
        3,
    )

    draw.rectangle(
        [layout["text_x"], height - 42, width - 60, height - 40],
        fill=INK,
    )

    path.parent.mkdir(parents=True, exist_ok=True)
    image.save(path, "PNG", optimize=True)


# ---------------------------------------------------------------------------
# Platform writers
# ---------------------------------------------------------------------------


def write_android_icons() -> None:
    res = ROOT / "android" / "app" / "src" / "main" / "res"
    legacy = {
        "mdpi": 48,
        "hdpi": 72,
        "xhdpi": 96,
        "xxhdpi": 144,
        "xxxhdpi": 192,
    }
    adaptive = {
        "mdpi": 108,
        "hdpi": 162,
        "xhdpi": 216,
        "xxhdpi": 324,
        "xxxhdpi": 432,
    }
    for density, size in legacy.items():
        icon = render_mark(size, background=PAPER, scale=0.82, compact=size < 72)
        save_png(icon, res / f"mipmap-{density}" / "ic_launcher.png")
        # Legacy round icon for API 25, before adaptive icons (API 26) exist.
        save_png(icon, res / f"mipmap-{density}" / "ic_launcher_round.png")
    for density, size in adaptive.items():
        save_png(
            render_mark(size, background=None, scale=0.62),
            res / f"mipmap-{density}" / "ic_launcher_foreground.png",
        )
        save_png(
            render_mark(size, background=None, scale=0.62, monochrome=True),
            res / f"mipmap-{density}" / "ic_launcher_monochrome.png",
        )

    (res / "mipmap-anydpi-v26").mkdir(parents=True, exist_ok=True)
    adaptive_xml = """<?xml version="1.0" encoding="utf-8"?>
<adaptive-icon xmlns:android="http://schemas.android.com/apk/res/android">
    <background android:drawable="@color/ic_launcher_background" />
    <foreground android:drawable="@mipmap/ic_launcher_foreground" />
    <monochrome android:drawable="@mipmap/ic_launcher_monochrome" />
</adaptive-icon>
"""
    (res / "mipmap-anydpi-v26" / "ic_launcher.xml").write_text(
        adaptive_xml, encoding="utf-8"
    )
    (res / "mipmap-anydpi-v26" / "ic_launcher_round.xml").write_text(
        adaptive_xml, encoding="utf-8"
    )

    colors = """<?xml version="1.0" encoding="utf-8"?>
<resources>
    <color name="leaklens_paper">#F2EBDD</color>
    <color name="leaklens_night">#14110D</color>
    <color name="ic_launcher_background">#F2EBDD</color>
</resources>
"""
    (res / "values" / "colors.xml").write_text(colors, encoding="utf-8")

    launch_background = """<?xml version="1.0" encoding="utf-8"?>
<layer-list xmlns:android="http://schemas.android.com/apk/res/android">
    <item android:drawable="@color/leaklens_paper" />
    <item
        android:drawable="@drawable/leaklens_splash_mark"
        android:gravity="center" />
</layer-list>
"""
    (res / "drawable" / "launch_background.xml").write_text(
        launch_background, encoding="utf-8"
    )
    (res / "drawable-v21").mkdir(parents=True, exist_ok=True)
    (res / "drawable-v21" / "launch_background.xml").write_text(
        launch_background, encoding="utf-8"
    )

    splash_vector = f"""<?xml version="1.0" encoding="utf-8"?>
<vector xmlns:android="http://schemas.android.com/apk/res/android"
    android:width="160dp"
    android:height="160dp"
    android:viewportWidth="1024"
    android:viewportHeight="1024">
    <group
        android:pivotX="512"
        android:pivotY="512"
        android:scaleX="0.82"
        android:scaleY="0.82">
        <path
            android:fillColor="@android:color/transparent"
            android:strokeColor="{INK_HEX}"
            android:strokeWidth="{W_OUTER:g}"
            android:pathData="{_circle_path(R_OUTER)}" />
        <path
            android:fillColor="@android:color/transparent"
            android:strokeColor="{RED_HEX}"
            android:strokeWidth="{W_INNER:g}"
            android:pathData="{_circle_path(R_INNER)}" />
        <path
            android:fillColor="{RED_HEX}"
            android:strokeColor="{INK_HEX}"
            android:strokeWidth="{W_BAR:g}"
            android:pathData="{_bar_path()}" />
    </group>
</vector>
"""
    (res / "drawable" / "leaklens_splash_mark.xml").write_text(
        splash_vector, encoding="utf-8"
    )

    v31 = """<?xml version="1.0" encoding="utf-8"?>
<resources>
    <!-- Android 12+ system splash. The Bureau splash is paper in both modes so
         the ink mark stays legible. -->
    <style name="LaunchTheme" parent="@android:style/Theme.Light.NoTitleBar">
        <item name="android:windowSplashScreenBackground">@color/leaklens_paper</item>
        <item name="android:windowSplashScreenAnimatedIcon">@drawable/leaklens_splash_mark</item>
        <item name="android:windowSplashScreenIconBackgroundColor">@color/leaklens_paper</item>
        <item name="android:windowBackground">@drawable/launch_background</item>
    </style>
    <style name="NormalTheme" parent="@android:style/Theme.Light.NoTitleBar">
        <item name="android:windowBackground">?android:colorBackground</item>
    </style>
</resources>
"""
    (res / "values-v31").mkdir(parents=True, exist_ok=True)
    (res / "values-v31" / "styles.xml").write_text(v31, encoding="utf-8")


def write_ios_icons() -> None:
    app_icon_dir = ROOT / "ios" / "Runner" / "Assets.xcassets" / "AppIcon.appiconset"
    contents = json.loads((app_icon_dir / "Contents.json").read_text(encoding="utf-8"))
    for entry in contents["images"]:
        filename = entry.get("filename")
        if not filename:
            continue
        points = float(entry["size"].split("x")[0])
        scale = int(entry["scale"].rstrip("x"))
        pixels = round(points * scale)
        save_png(
            render_mark(
                pixels,
                background=PAPER,
                scale=0.78,
                compact=pixels < 48,
            ),
            app_icon_dir / filename,
            opaque=True,
        )

    launch_dir = ROOT / "ios" / "Runner" / "Assets.xcassets" / "LaunchImage.imageset"
    for scale, pixels in (("", 160), ("@2x", 320), ("@3x", 480)):
        save_png(
            render_mark(pixels, background=None, scale=0.9, compact=False),
            launch_dir / f"LaunchImage{scale}.png",
        )


def write_web_icons() -> None:
    web = ROOT / "web"
    save_png(
        render_mark(128, background=PAPER, scale=0.82, compact=False),
        web / "favicon.png",
    )
    for size in (192, 512):
        save_png(
            render_mark(size, background=PAPER, scale=0.72),
            web / "icons" / f"Icon-{size}.png",
        )
        save_png(
            render_mark(size, background=PAPER, scale=0.56),
            web / "icons" / f"Icon-maskable-{size}.png",
        )
    write_mark_svg(web / "favicon.svg", background=PAPER_HEX)


def write_exports() -> None:
    generated = ROOT / "assets" / "brand" / "generated"
    save_png(
        render_mark(1024, background=PAPER, scale=0.82),
        generated / "leaklens-mark-1024.png",
    )
    save_png(
        render_mark(512, background=None, scale=0.82),
        generated / "leaklens-splash-512.png",
    )
    render_banner(
        generated / "leaklens-banner-1600x600.png",
        width=1600,
        height=600,
        layout={
            "mark_size": 400,
            "mark_x": 80,
            "mark_y": 100,
            "rule_x": 540,
            "rule_y": 110,
            "rule_h": 380,
            "text_x": 590,
            "title_y": 250,
            "title_size": 120,
            "subtitle_y": 320,
            "subtitle_size": 32,
            "tagline_y": 380,
            "tagline_size": 28,
            "promise_y": 430,
            "promise_size": 22,
            "stamp_x": 590,
            "stamp_y": 468,
            "stamp_w": 420,
            "stamp_h": 56,
            "stamp_size": 22,
        },
    )
    render_banner(
        generated / "leaklens-social-preview-1280x640.png",
        width=1280,
        height=640,
        layout={
            "mark_size": 340,
            "mark_x": 70,
            "mark_y": 150,
            "rule_x": 460,
            "rule_y": 140,
            "rule_h": 360,
            "text_x": 510,
            "title_y": 270,
            "title_size": 100,
            "subtitle_y": 335,
            "subtitle_size": 28,
            "tagline_y": 390,
            "tagline_size": 24,
            "promise_y": 435,
            "promise_size": 20,
            "stamp_x": 510,
            "stamp_y": 480,
            "stamp_w": 380,
            "stamp_h": 52,
            "stamp_size": 20,
        },
    )


def write_svg_masters() -> None:
    brand = ROOT / "assets" / "brand"
    write_mark_svg(brand / "leaklens-mark.svg", background=PAPER_HEX)
    write_mark_svg(brand / "leaklens-mark-transparent.svg", background=None)
    write_mark_svg(
        brand / "leaklens-mark-monochrome.svg",
        background=None,
        monochrome=True,
    )
    write_mark_svg(
        brand / "leaklens-splash.svg",
        background=None,
        scale=0.82,
    )
    write_wordmark_svg(brand / "leaklens-wordmark.svg")
    write_banner_svg(
        brand / "leaklens-banner.svg",
        width=1600,
        height=600,
        layout={
            "mark_size": 400,
            "mark_x": 80,
            "mark_y": 100,
            "rule_x": 540,
            "rule_y": 110,
            "rule_h": 380,
            "text_x": 590,
            "title_y": 250,
            "title_size": 120,
            "subtitle_y": 320,
            "subtitle_size": 32,
            "tagline_y": 380,
            "tagline_size": 28,
            "promise_y": 430,
            "promise_size": 22,
            "stamp_x": 590,
            "stamp_y": 468,
            "stamp_w": 420,
            "stamp_h": 56,
            "stamp_size": 22,
        },
    )
    write_banner_svg(
        brand / "leaklens-social-preview.svg",
        width=1280,
        height=640,
        layout={
            "mark_size": 340,
            "mark_x": 70,
            "mark_y": 150,
            "rule_x": 460,
            "rule_y": 140,
            "rule_h": 360,
            "text_x": 510,
            "title_y": 270,
            "title_size": 100,
            "subtitle_y": 335,
            "subtitle_size": 28,
            "tagline_y": 390,
            "tagline_size": 24,
            "promise_y": 435,
            "promise_size": 20,
            "stamp_x": 510,
            "stamp_y": 480,
            "stamp_w": 380,
            "stamp_h": 52,
            "stamp_size": 20,
        },
    )


def main() -> None:
    if not FONT_SERIF.exists() or not FONT_MONO.exists():
        raise SystemExit(
            "Brand banner generation needs Georgia and Consolas from the "
            "Windows font directory."
        )
    write_svg_masters()
    write_exports()
    write_android_icons()
    write_ios_icons()
    write_web_icons()
    print("Brand assets generated.")


if __name__ == "__main__":
    main()
