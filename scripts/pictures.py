"""The README's pictures, drawn by the app's own code with made-up content.

    python scripts/pictures.py        (needs Pillow)

Tests called `picture_...` draw the tabs and the dock without a background;
this puts them on matte black over a made-up wallpaper, into docs/pictures.
"""
import glob
import math
import os
import re
import subprocess
import tempfile

from PIL import Image, ImageChops, ImageDraw, ImageFilter

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
OUT = os.path.join(ROOT, "docs", "pictures")
TINT = (0x12, 0x12, 0x12, 0xF2)  # matte black
S = 2  # pixels to a DIP


def wallpaper(w, h):
    """Dim hills under an amber glow."""
    n = 4  # drawn small: it is smooth, and the hills are drawn after
    sky = Image.new("RGB", (w // n, h // n))
    px = sky.load()
    for y in range(h // n):
        for x in range(w // n):
            u, v = x * n / w, y * n / h
            t = min(1, v * 1.25)
            glow = max(0, 1 - math.hypot(u - 0.72, (v - 0.55) * 0.8) * 1.9) ** 2
            px[x, y] = tuple(int(min(255, a + (b - a) * t + g * glow)) for a, b, g in zip((36, 36, 40), (86, 80, 76), (110, 72, 8)))
    img = sky.resize((w, h), Image.BICUBIC)
    for i, c in enumerate([(74, 70, 68), (58, 55, 55), (44, 42, 44), (30, 29, 32)]):
        hill = Image.new("L", (w, h), 0)
        top = [(x, h * (0.6 + 0.1 * i + 0.05 * math.sin(x / w * (5 + i * 1.7) + i * 2.1) + 0.015 * math.sin(x / w * 17 + i))) for x in range(0, w + 8, 8)]
        ImageDraw.Draw(hill).polygon(top + [(w, h), (0, h)], fill=255)
        img.paste(c, mask=hill)
    return img


def floating(w, h, r):
    big = Image.new("L", (w * 2, h * 2), 0)
    ImageDraw.Draw(big).rounded_rectangle([0, 0, w * 2 - 1, h * 2 - 1], r * 2, fill=255)
    return big.resize((w, h), Image.LANCZOS)


def put(img, drawn, shape, at):
    """Glass in `shape` at `at`, with what was drawn in its middle."""
    mask = Image.new("L", img.size, 0)
    mask.paste(shape, at)
    shadow = ImageChops.offset(mask, 0, 8 * S).filter(ImageFilter.GaussianBlur(14 * S)).point(lambda v: int(v * 0.35))
    img.paste((0, 0, 0), mask=ImageChops.subtract(shadow, mask))
    glass = img.filter(ImageFilter.GaussianBlur(30 * S))
    glass = Image.blend(glass, Image.new("RGB", img.size, TINT[:3]), TINT[3] / 255)
    img.paste(glass, mask=mask)
    img.paste(drawn, (at[0] + (shape.width - drawn.width) // 2, at[1] + (shape.height - drawn.height) // 2), drawn)


def drawings(*tests):
    with tempfile.TemporaryDirectory() as d:
        subprocess.run(["cargo", "test", "--quiet", "--", *tests, "--include-ignored"], cwd=ROOT, env={**os.environ, "NP_SHOTS": d, "NP_LANG": "pt-BR"}, check=True)
        found = {}
        for f in glob.glob(os.path.join(d, "*.raw")):
            name, w, h = re.fullmatch(r"(.+)-(\d+)x(\d+)\.raw", os.path.basename(f)).groups()
            with open(f, "rb") as raw:
                found[name] = Image.frombytes("RGBa", (int(w), int(h)), raw.read(), "raw", "BGRa").convert("RGBA")
        return found


def island(img, d):
    put(img, d, floating(d.width, d.height, 28 * S), ((img.width - d.width) // 2, 12 * S))


def bottom(img, d):
    put(img, d, floating(d.width, d.height, 14 * S), ((img.width - d.width) // 2, img.height - d.height - 8 * S))


def main():
    os.makedirs(OUT, exist_ok=True)
    made = drawings("picture_")
    save = lambda img, name: img.save(os.path.join(OUT, name + ".png"), optimize=True)

    whole = wallpaper(1100 * S, 560 * S)
    island(whole, made["tab-music"])
    bottom(whole, made["dock"])
    save(whole.resize((1650, 840), Image.LANCZOS), "desktop")

    back = wallpaper(1100 * S, 560 * S)
    for name in ("ai", "work", "controls"):
        img = back.crop((230 * S, 60 * S, 870 * S, 360 * S))
        island(img, made["tab-" + name])
        save(img.resize((960, 450), Image.LANCZOS), name)

    strip = back.crop((230 * S, 60 * S, 870 * S, 130 * S))
    d = made["closed"]
    put(strip, d, floating(d.width, d.height, 20 * S), ((strip.width - d.width) // 2, 12 * S))
    save(strip.resize((960, 105), Image.LANCZOS), "closed")


if __name__ == "__main__":
    main()
