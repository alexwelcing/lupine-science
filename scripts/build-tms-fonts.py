"""Derive the conference article's self-hosted Newsreader faces offline.

Optional asset regeneration only, using fontTools 4.57.0 and Brotli 1.1.0.
The two inputs and the SIL Open Font License are in public/fonts.
"""
from pathlib import Path

from fontTools.ttLib import TTFont
from fontTools.varLib.instancer import instantiateVariableFont


FONTS = Path(__file__).resolve().parent.parent / "public" / "fonts"


def build(source, target, weight):
    original = TTFont(FONTS / source, recalcTimestamp=False)
    # Limit weight only. Retain the complete source character map, optical
    # size axis, kerning and copyright notice, including for future edits.
    face = instantiateVariableFont(original, {"wght": weight}, optimize=True)
    if face.getBestCmap().keys() != original.getBestCmap().keys():
        raise ValueError("Unexpected glyph coverage change")
    axes = {a.axisTag: (a.minValue, a.maxValue) for a in face["fvar"].axes}
    if axes.get("opsz") != (6, 72):
        raise ValueError("Expected the original optical size range")
    face.flavor = "woff2"
    face.save(FONTS / target)


if __name__ == "__main__":
    build("newsreader-var.woff2", "newsreader-tms.woff2", (400, 600))
    build("newsreader-italic-var.woff2", "newsreader-tms-italic.woff2", 400)
