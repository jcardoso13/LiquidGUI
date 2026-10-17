#!/usr/bin/env python3
"""Generate the LiquidGUI application icon (256x256 PNG).

The generated PNG is checked into packaging/ so package builds don't
depend on Pillow; re-run this only when changing the design.
"""
from PIL import Image, ImageDraw, ImageFilter, ImageFont

W = 256
SS = 4  # supersampling for smooth edges
size = W * SS

im = Image.new("RGBA", (size, size), (0, 0, 0, 0))
d = ImageDraw.Draw(im)

# Gradient background: deep navy -> violet-navy
top = (28, 24, 66)
bottom = (17, 19, 26)
grad = Image.new("RGBA", (size, size))
gd = ImageDraw.Draw(grad)
for y in range(size):
    t = y / size
    r = int(top[0] + (bottom[0] - top[0]) * t)
    g = int(top[1] + (bottom[1] - top[1]) * t)
    b = int(top[2] + (bottom[2] - top[2]) * t)
    gd.line([(0, y), (size, y)], fill=(r, g, b, 255))

# Rounded-rect mask
mask = Image.new("L", (size, size), 0)
md = ImageDraw.Draw(mask)
md.rounded_rectangle([0, 0, size - 1, size - 1], radius=int(size * 0.22), fill=255)
im.paste(grad, (0, 0), mask)

# Subtle violet glow ring
d.rounded_rectangle(
    [int(size * 0.03), int(size * 0.03), int(size * 0.97), int(size * 0.97)],
    radius=int(size * 0.19),
    outline=(139, 124, 247, 90),
    width=int(size * 0.012),
)

font = ImageFont.truetype(
    "/usr/share/fonts/truetype/dejavu/DejaVuSansMono-Bold.ttf", int(size * 0.30)
)
label = "{{ }}"
bbox = d.textbbox((0, 0), label, font=font)
tw, th = bbox[2] - bbox[0], bbox[3] - bbox[1]
x = (size - tw) / 2 - bbox[0]
y = (size - th) / 2 - bbox[1] - size * 0.045

# soft shadow
shadow = Image.new("RGBA", (size, size), (0, 0, 0, 0))
sd = ImageDraw.Draw(shadow)
sd.text((x, y + size * 0.012), label, font=font, fill=(0, 0, 0, 140))
shadow = shadow.filter(ImageFilter.GaussianBlur(size * 0.01))
im.alpha_composite(shadow)

d.text((x, y), label, font=font, fill=(230, 233, 242, 255))

# violet caret under the label
cw = int(size * 0.035)
ch = int(size * 0.035)
cx = size / 2 - size * 0.10
cy = y + th + size * 0.075
d.rounded_rectangle([cx, cy, cx + cw, cy + ch], radius=cw // 3, fill=(139, 124, 247, 255))

im = im.resize((W, W), Image.LANCZOS)
im.save("/home/jpcardoso/NTTDATA/liquid/LiquidGUI/packaging/liquid-gui.png")
print("icon written")
