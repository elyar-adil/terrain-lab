#!/bin/sh
# Rasterizer-independent, small CJK subset for the inspector (fonttools).
set -eu
cd "$(dirname "$0")/.."
pyftsubset /usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc --font-number=2 --text-file=crates/native/src/gui/mod.rs --output-file=crates/native/assets/ui.otf --no-hinting
