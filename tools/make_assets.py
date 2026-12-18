#!/usr/bin/env python3
"""Generate assets/print.png and assets/demo.gif (PIL, deterministic)."""
import math, os
from PIL import Image, ImageDraw, ImageFont

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "assets")
ACCENT = "#f97316"
NAME = "Rocket Launch Diary"
N = "1411"
MOTIF = "gantry"

def font(size, bold=False):
    for p in ("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold else
              "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",):
        if os.path.exists(p):
            return ImageFont.truetype(p, size)
    return ImageFont.load_default()

def hexrgb(h):
    return tuple(int(h[i:i+2], 16) for i in (1, 3, 5))

def scene(t=0.0):
    W, H = 1200, 750
    img = Image.new("RGB", (W, H), (7, 10, 20))
    d = ImageDraw.Draw(img, "RGBA")
    acc = hexrgb(ACCENT)
    for i in range(90):  # deterministic stars
        x = (i * 137 + 41) % W; y = (i * 89 + 17) % 430
        r = 1 + (i % 3); d.ellipse([x, y, x + r, y + r], fill=(200, 215, 255, 160))
    d.rounded_rectangle([36, 30, 1164, 720], 28, fill=(255, 255, 255, 14), outline=(255, 255, 255, 40))
    d.rounded_rectangle([60, 54, 124, 118], 16, fill=acc)
    d.text((92, 86), N, font=font(20, True), fill=(10, 14, 26), anchor="mm")
    d.text((142, 62), NAME, font=font(38, True), fill=(238, 242, 255))
    d.text((142, 108), "ARA " + N + " · EN / PT / ES · 127.0.0.1", font=font(19), fill=(154, 167, 199))
    for i, lab in enumerate(("EN", "PT", "ES")):
        x = 980 + i * 62
        d.rounded_rectangle([x, 58, x + 52, 96], 19, fill=acc if i == 0 else (255, 255, 255, 22))
        d.text((x + 26, 77), lab, font=font(17, True), fill=(10, 14, 26) if i == 0 else (220, 228, 250), anchor="mm")
    # hero motif
    cx, cy = 600, 400
    if MOTIF == "dome":
        for r in (300, 235, 170, 105):
            d.arc([cx - r, cy - r + 90, cx + r, cy + r + 90], 180, 360, fill=acc + (200,), width=4)
        d.line([cx - 330, cy + 90, cx + 330, cy + 90], fill=acc, width=4)
        sx = cx - 260 + int(520 * t); sy = cy + 90 - int(210 * math.sin(math.pi * t))
        d.ellipse([sx - 11, sy - 11, sx + 11, sy + 11], fill=acc)
    elif MOTIF == "wheel":
        for r in (215, 160, 105):
            d.ellipse([cx - r, cy - r + 30, cx + r, cy + r + 30], outline=acc + (190,), width=3)
        for i in range(12):
            a = math.radians(i * 30 + 360 * t)
            d.line([cx, cy + 30, cx + 215 * math.cos(a), cy + 30 + 215 * math.sin(a)], fill=acc + (90,), width=2)
        for i in range(26):
            a = i * 2.39996; r = 28 + (i * 53) % 180
            x, y = cx + r * math.cos(a), cy + 30 + r * math.sin(a)
            d.ellipse([x - 3, y - 3, x + 3, y + 3], fill=(255, 244, 200, 255))
    elif MOTIF == "arc":
        pts = [(cx - 340 + int(680 * k / 60), cy + 110 - int(250 * math.sin(math.pi * k / 60))) for k in range(61)]
        d.line(pts, fill=acc, width=5)
        d.line([cx - 360, cy + 110, cx + 360, cy + 110], fill=(255, 255, 255, 90), width=3)
        k = int(60 * t); x, y = pts[k]
        d.ellipse([x - 13, y - 13, x + 13, y + 13], fill=acc)
        d.text((cx, cy + 150), "AOS ---- TCA ---- LOS", font=font(20, True), fill=(190, 205, 240), anchor="mm")
    else:  # gantry
        gx = cx - 130
        d.rectangle([gx, cy - 230, gx + 26, cy + 130], fill=acc + (220,))
        for i in range(7):
            y = cy - 220 + i * 52
            d.line([gx, y, gx + 130, y + 40], fill=acc + (150,), width=5)
            d.rectangle([gx, y, gx + 150, y + 12], fill=acc + (180,))
        rx = cx + 60; lift = int(90 * t)
        d.rounded_rectangle([rx - 26, cy - 240 - lift, rx + 26, cy + 60 - lift], 24, fill=(240, 244, 255, 255))
        d.polygon([(rx - 26, cy + 60 - lift), (rx + 26, cy + 60 - lift), (rx, cy + 130 - lift)], fill=acc)
        d.line([cx - 320, cy + 130, cx + 320, cy + 130], fill=acc, width=4)
    for i in range(3):
        x = 70 + i * 360
        d.rounded_rectangle([x, 622, x + 320, 692], 18, fill=(255, 255, 255, 18), outline=(255, 255, 255, 36))
        d.text((x + 22, 640), ["127.0.0.1", "EN · PT · ES", "zero deps"][i], font=font(21, True), fill=acc)
    return img

def main():
    os.makedirs(ROOT, exist_ok=True)
    scene(0.55).save(os.path.join(ROOT, "print.png"))
    frames = [scene(i / 11).resize((720, 450)) for i in range(12)]
    frames[0].save(os.path.join(ROOT, "demo.gif"), save_all=True, append_images=frames[1:],
                   duration=140, loop=0)
    print("assets ok")

if __name__ == "__main__":
    main()
