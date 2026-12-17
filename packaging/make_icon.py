#!/usr/bin/env python3
"""Rasterize packaging/liquid-gui.svg into packaging/liquid-gui.png (256x256).

The generated PNG is checked into packaging/ so package builds don't depend on
librsvg/ImageMagick; re-run this script only when changing liquid-gui.svg.
"""
from pathlib import Path
import shutil
import subprocess
import sys

HERE = Path(__file__).resolve().parent
SVG = HERE / "liquid-gui.svg"
PNG = HERE / "liquid-gui.png"

if shutil.which("rsvg-convert"):
    subprocess.run(
        ["rsvg-convert", "-w", "256", "-h", "256", "-o", str(PNG), str(SVG)],
        check=True,
    )
elif shutil.which("magick"):
    subprocess.run(
        ["magick", "-background", "none", "-density", "384", str(SVG), "-resize", "256x256", str(PNG)],
        check=True,
    )
else:
    sys.exit("error: install rsvg-convert (librsvg) or magick (ImageMagick) to render the PNG icon")

print(f"icon written: {PNG}")

