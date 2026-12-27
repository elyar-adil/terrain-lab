#!/bin/sh
# Rasterizer-independent, small CJK subset for the inspector (fonttools).
set -eu
cd "$(dirname "$0")/.."
cat crates/native/src/gui/*.rs crates/native/src/edit.rs crates/native/src/mapped.rs | pyftsubset /usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc --font-number=2 --text-file=- --output-file=crates/native/assets/ui.otf --no-hinting
