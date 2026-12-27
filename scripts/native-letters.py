"""Rebuild the OFL Noto Sans CJK roof lettering mask from an SC OTF."""
from pathlib import Path
import sys
from PIL import Image, ImageDraw, ImageFont

root = Path(__file__).resolve().parents[1] / "crates"
alphabet = root / "city-scene/src/facades/letters.txt"
chars = sorted(set((root / "native/assets/type.txt").read_text("utf8") +
                   "新疆友好集团奎屯友好时尚购物中心融昌大厦云通中金广场爱家" +
                   (alphabet.read_text("utf8") if alphabet.exists() else "")) - set(" \r\n\t"))
font = ImageFont.truetype(sys.argv[1], 54)
sheet = Image.new("L", (32 * 64, (len(chars) + 31) // 32 * 64))
draw = ImageDraw.Draw(sheet)
for i, char in enumerate(chars):
    l, t, r, b = draw.textbbox((0, 0), char, font=font, stroke_width=1)
    x = i % 32 * 64 + (64 - l - r) // 2
    y = i // 32 * 64 + (64 - t - b) // 2
    draw.text((x, y), char, font=font, fill=255, stroke_width=1)
sheet.save(root / "native/assets/letters.png", optimize=True)
alphabet.write_text("".join(chars) + "\n", encoding="utf8")
