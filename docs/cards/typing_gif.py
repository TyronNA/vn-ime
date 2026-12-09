#!/usr/bin/env python3
"""Renders docs/images/typing.gif: one frame per key, text taken from the real engine
(`cargo run --example typing`), so the GIF can never show something VnIme does not do.
Usage: python3 docs/cards/typing_gif.py ["Telex keys"]   (macOS fonts, Pillow)"""
import json, subprocess, sys
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parents[2]
SENTENCE = sys.argv[1] if len(sys.argv) > 1 else "Tooi ddang gox tieengs Vieetj treen macOS, github vaanx giuwx nguyeen."
S = 2  # vẽ 2x cho màn retina, README hiển thị ở nửa kích thước
W, H = 880 * S, 250 * S
BG, CARD, LINE, TEXT, MUTED, RED, KEY = "#f6f8fa", "#ffffff", "#d8dee4", "#1f2328", "#8c959f", "#cf3b3b", "#fdeaea"

def font(path, size, idx=0):
    return ImageFont.truetype(path, size * S, index=idx)
SANS = lambda n: font("/System/Library/Fonts/SFNS.ttf", n)
MONO = lambda n: font("/System/Library/Fonts/SFNSMono.ttf", n)

out = subprocess.run(["cargo", "run", "-q", "--example", "typing", "--", SENTENCE], cwd=ROOT,
                     capture_output=True, text=True, check=True).stdout
steps = [json.loads(l) for l in out.splitlines()]

def frame(i):
    st = steps[i]
    im = Image.new("RGB", (W, H), BG); d = ImageDraw.Draw(im)
    d.rounded_rectangle((12*S, 12*S, W-12*S, H-12*S), 16*S, fill=CARD, outline=LINE, width=S)
    for k, c in enumerate(["#ff5f57", "#febc2e", "#28c840"]):
        d.ellipse(((32+k*20)*S, 30*S, (44+k*20)*S, 42*S), fill=c)
    d.text((W//2, 36*S), "Notes", font=SANS(13), fill=MUTED, anchor="mm")
    # Chữ V đỏ viền đen như trên menu bar.
    d.text((W-44*S, 36*S), "V", font=SANS(18), fill=RED, anchor="mm", stroke_width=S, stroke_fill="black")
    d.line((12*S, 58*S, W-12*S, 58*S), fill=LINE, width=S)
    f = SANS(30); text = st["text"]
    x0, y = 40*S, 108*S
    # Dòng dài thì cuộn trái để con trỏ luôn trong khung.
    tw = d.textlength(text, font=f); shift = max(0, tw - (W - 100*S))
    d.text((x0 - shift, y), text, font=f, fill=TEXT, anchor="lm")
    if i % 2 == 0 or st["key"]:
        cx = x0 - shift + tw + 3*S
        d.rectangle((cx, y - 20*S, cx + 2*S, y + 20*S), fill="#2f6fdd")
    # Dải phím: các phím vừa gõ, phím mới nhất tô đỏ.
    keys = [s["key"] for s in steps[:i+1] if s["key"]][-18:]
    d.text((40*S, 178*S), "TELEX", font=SANS(11), fill=MUTED, anchor="lm")
    kx = 100*S
    for j, k in enumerate(keys):
        last = j == len(keys) - 1 and st["key"]
        label = "␣" if k == " " else k
        d.rounded_rectangle((kx, 162*S, kx + 34*S, 196*S), 7*S, fill=KEY if last else CARD, outline=RED if last else LINE, width=S)
        d.text((kx + 17*S, 179*S), label, font=MONO(16), fill=RED if last else TEXT, anchor="mm")
        kx += 40*S
    d.text((40*S, 222*S), "Mỗi khung hình là output thật của engine: cargo run --example typing", font=SANS(11), fill=MUTED, anchor="lm")
    return im.quantize(colors=64, method=Image.Quantize.MEDIANCUT)

frames = [frame(i) for i in range(len(steps))]
dur = [140 if s["key"] in (" ", ",", ".") else 85 for s in steps]
dur[-1] = 2600
dst = ROOT / "docs" / "images" / "typing.gif"
frames[0].save(dst, save_all=True, append_images=frames[1:], duration=dur, loop=0, optimize=True)
print(dst.relative_to(ROOT), len(frames), "frames", dst.stat().st_size // 1024, "KB")
