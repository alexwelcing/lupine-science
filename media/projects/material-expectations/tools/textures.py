#!/usr/bin/env python3
"""The paper texture of the film's pages (numpy + Pillow, deterministic).

    python3 tools/textures.py   # writes media/paper.jpg
"""
from pathlib import Path

import numpy as np
from PIL import Image, ImageFilter

ROOT = Path(__file__).resolve().parent.parent
W, H = 1920, 1080
rng = np.random.default_rng(1861)  # the year thallium was found


def value_noise(w: int, h: int, cell: int) -> np.ndarray:
    """Smooth noise in 0..1: random values on a grid of `cell` px, bicubic upscaled."""
    small = rng.random((h // cell + 2, w // cell + 2)).astype(np.float32)
    img = Image.fromarray((small * 255).astype(np.uint8)).resize(
        ((w // cell + 2) * cell, (h // cell + 2) * cell), Image.BICUBIC)
    return np.asarray(img, dtype=np.float32)[:h, :w] / 255.0


def paper() -> None:
    base = np.array([238, 224, 197], dtype=np.float32)  # aged cream
    mottle = sum(value_noise(W, H, c) * a for c, a in ((480, 0.5), (160, 0.3), (40, 0.15), (8, 0.05)))
    mottle = (mottle - mottle.mean()) / (mottle.std() + 1e-6)
    img = base[None, None, :] * (1.0 + 0.024 * mottle[..., None])
    # warm the low spots slightly, as old paper browns unevenly
    img -= np.clip(-mottle, 0, None)[..., None] * np.array([1.0, 3.0, 6.0])
    # fine fibre grain
    fine = rng.normal(0, 1, (H, W)).astype(np.float32)
    fine = np.asarray(Image.fromarray(((fine * 18) + 128).clip(0, 255).astype(np.uint8))
                      .filter(ImageFilter.GaussianBlur(0.7)), dtype=np.float32) - 128
    img += fine[..., None] * 0.35
    # fibres: short faint strokes
    fibres = Image.new("L", (W, H), 0)
    from PIL import ImageDraw
    d = ImageDraw.Draw(fibres)
    for _ in range(2600):
        x, y = rng.random() * W, rng.random() * H
        a = rng.random() * np.pi
        length = 6 + rng.random() * 26
        d.line([(x, y), (x + np.cos(a) * length, y + np.sin(a) * length)], fill=int(20 + rng.random() * 40), width=1)
    fibres = np.asarray(fibres.filter(ImageFilter.GaussianBlur(0.6)), dtype=np.float32)
    img -= fibres[..., None] * np.array([0.30, 0.34, 0.40])
    # foxing: small brown stains
    stains = np.zeros((H, W), dtype=np.float32)
    yy, xx = np.mgrid[0:H, 0:W]
    for _ in range(26):
        cx, cy = rng.random() * W, rng.random() * H
        r = 3 + rng.random() ** 2 * 26
        stains += np.exp(-(((xx - cx) ** 2 + (yy - cy) ** 2) / (2 * r * r))) * (0.25 + rng.random() * 0.6)
    img -= stains[..., None] * np.array([8, 24, 38])
    # burnt edges
    nx, ny = (xx / W - 0.5) * 2, (yy / H - 0.5) * 2
    edge = np.clip(np.maximum(np.abs(nx) ** 6, np.abs(ny) ** 6) * 1.0 + (nx ** 2 + ny ** 2) * 0.05, 0, 1)
    img *= (1.0 - 0.20 * edge)[..., None]
    img -= edge[..., None] * np.array([0.0, 8.0, 16.0])
    Image.fromarray(img.clip(0, 255).astype(np.uint8)).save(ROOT / "media/paper.jpg", quality=90)


if __name__ == "__main__":
    paper()
    print("paper written")
