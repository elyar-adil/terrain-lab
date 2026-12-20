"""Rebuild the native sign type atlas from Debian fonts-noto-cjk and Pillow."""
from pathlib import Path
import re
from PIL import Image, ImageDraw, ImageFont

root = Path(__file__).resolve().parents[1]
src = (root / 'crates/city-scene/src/facades/cn_signs.rs').read_text()
out = root / 'crates/native/assets'
# Include all literals, even those unused by today's catalogue seed.
alphabet = ''.join(sorted(set(''.join(re.findall(r'"([^"\n]*)"', src)) + '0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz东西南北路街大道中山建设人民解放和平青年长安新华北京上海南京重庆天山团结沪渝新') - {'\t'}))
size = 48
rows = (len(alphabet)+31)//32
sheet = Image.new('L', (size*32, size*rows*2))
draw = ImageDraw.Draw(sheet)
for face, family in enumerate(('Sans', 'Serif')):
    font = ImageFont.truetype(f'/usr/share/fonts/opentype/noto/Noto{family}CJK-Bold.ttc', 46, index=2)
    for i,c in enumerate(alphabet):
        x = (i % 32)*size
        y = (i//32+rows*face)*size
        left, top, right, bottom = draw.textbbox((0,0),c,font=font)
        draw.text((x+(size-left-right)//2,y+(size-top-bottom)//2),c,font=font,fill=255)
sheet.save(out / 'type.png', optimize=True)
(out / 'type.txt').write_text(alphabet+'\n')
