#!/bin/sh
# Paint portraits and lay them side by side: look.sh [name...] > /tmp/portraits/sheet.png
# (needs rustc, and Python with Pillow)
set -e
here=$(cd "$(dirname "$0")" && pwd)
out=${PORTRAITS_OUT:-/tmp/portraits}
mkdir -p "$out" && rm -f "$out"/*.rgba
rustc --edition 2021 -O "$here/main.rs" -o "$out/paint"
"$out/paint" "$out" "$@"
python3 - "$out" "$@" <<'P'
import glob, os, sys
from PIL import Image, ImageDraw
out, names = sys.argv[1], sys.argv[2:]
names = names or sorted(os.path.basename(f)[:-5] for f in glob.glob(out + "/*.rgba"))
w, h, z = 150, 186, 3
cols = min(3, len(names))
rows = -(-len(names) // cols)
sheet = Image.new("RGB", (cols * (w * z + 15) + 15, rows * (h * z + 15) + 15), (20, 16, 12))
d = ImageDraw.Draw(sheet)
for i, n in enumerate(names):
    im = Image.frombytes("RGBA", (w, h), open(f"{out}/{n}.rgba", "rb").read()).convert("RGB")
    x, y = 15 + (i % cols) * (w * z + 15), 15 + (i // cols) * (h * z + 15)
    sheet.paste(im.resize((w * z, h * z), 0), (x, y))
    d.text((x + 8, y + 8), n, fill=(255, 240, 180), stroke_width=2, stroke_fill=(20, 16, 12))
sheet.save(out + "/sheet.png")
print(out + "/sheet.png")
P
