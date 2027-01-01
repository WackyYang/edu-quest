#!/usr/bin/env python3
"""Generate PWA icons for 蓁宝学堂 (green rounded square with white 蓁).

Run locally once after changing the design; the generated PNGs are committed so
CI/deploy does not need Pillow or a CJK font.

Usage: python3 scripts/generate_pwa_icons.py
"""

from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "crates" / "web" / "pwa" / "icons"

FONT_CANDIDATES = [
    "C:/Windows/Fonts/msyhbd.ttc",
    "C:/Windows/Fonts/simhei.ttf",
    "C:/Windows/Fonts/NotoSansSC-VF.ttf",
    "/usr/share/fonts/opentype/noto/NotoSansCJK-Bold.ttc",
    "/usr/share/fonts/truetype/noto/NotoSansCJK-Bold.ttc",
    "/usr/share/fonts/truetype/wqy/wqy-zenhei.ttc",
    "/System/Library/Fonts/PingFang.ttc",
    "/System/Library/Fonts/STHeiti Medium.ttc",
]

TOP = (98, 212, 12)      # #62d40a
BOTTOM = (70, 163, 2)    # #46a302
WHITE = (255, 255, 255, 255)


def pick_font() -> str:
    for path in FONT_CANDIDATES:
        if Path(path).exists():
            return path
    raise SystemExit("No CJK font found; pass a font path or install Noto Sans CJK.")


def gradient_square(size: int) -> Image.Image:
    img = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    draw = ImageDraw.Draw(img)
    for y in range(size):
        t = y / max(1, size - 1)
        color = tuple(round(TOP[i] + (BOTTOM[i] - TOP[i]) * t) for i in range(3)) + (255,)
        draw.line([(0, y), (size, y)], fill=color)
    return img


def draw_icon(size: int, font_path: str, *, rounded: bool, glyph_ratio: float) -> Image.Image:
    scale = 4
    big = size * scale
    base = gradient_square(big)
    if rounded:
        radius = round(big * 0.22)
        mask = Image.new("L", (big, big), 0)
        ImageDraw.Draw(mask).rounded_rectangle([0, 0, big - 1, big - 1], radius=radius, fill=255)
        base.putalpha(mask)

    font = ImageFont.truetype(font_path, round(big * glyph_ratio))
    draw = ImageDraw.Draw(base)
    box = draw.textbbox((0, 0), "蓁", font=font)
    w, h = box[2] - box[0], box[3] - box[1]
    x = (big - w) / 2 - box[0]
    y = (big - h) / 2 - box[1]
    draw.text((x, y), "蓁", font=font, fill=WHITE)

    # subtle top highlight to echo the app's button style
    sheen = Image.new("RGBA", (big, big), (0, 0, 0, 0))
    sdraw = ImageDraw.Draw(sheen)
    sdraw.rounded_rectangle(
        [big * 0.08, big * 0.05, big * 0.92, big * 0.42],
        radius=round(big * 0.18),
        fill=(255, 255, 255, 24),
    )
    base = Image.alpha_composite(base, sheen)
    if rounded:
        # keep the rounded silhouette after compositing
        mask = Image.new("L", (big, big), 0)
        ImageDraw.Draw(mask).rounded_rectangle([0, 0, big - 1, big - 1], radius=round(big * 0.22), fill=255)
        base.putalpha(mask)

    return base.resize((size, size), Image.LANCZOS)


def main() -> None:
    OUT.mkdir(parents=True, exist_ok=True)
    font_path = pick_font()
    specs = [
        ("icon-192.png", 192, True, 0.50),
        ("icon-512.png", 512, True, 0.50),
        ("icon-maskable-512.png", 512, False, 0.44),
        ("apple-touch-icon.png", 180, False, 0.52),
    ]
    for name, size, rounded, glyph_ratio in specs:
        img = draw_icon(size, font_path, rounded=rounded, glyph_ratio=glyph_ratio)
        img.save(OUT / name, format="PNG", optimize=True)
        print(f"wrote {OUT / name} ({size}x{size}) using {font_path}")


if __name__ == "__main__":
    main()
