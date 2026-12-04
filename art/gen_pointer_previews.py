#!/usr/bin/env python3
# Draws the three pointer-set pictures the tour's "Pointers" page shows: the arrow, zoomed, on a plain tile (180 x 163, 24-bit BMP).
#
# (c) Copyright 2026 Liminal HQ, Scott Morris
# SPDX-License-Identifier: Apache-2.0 OR MIT

"""Usage: python3 art/gen_pointer_previews.py FORK_ROOT OUT_DIR

Reads the arrow of each set from the fork's tree (`win32ss/user/user32/resources/ocr_normal.cur` for Afterglow Default,
`media/cursors/afterglow-outline-arrow.cur` and `afterglow-large-arrow.cur`), scales it up with nearest neighbour so the pixels stay
square, centres it on a dusk-navy tile with a lighter panel, and writes `afterglow-pointer-default.bmp`, `-outline.bmp` and `-large.bmp`.
The tile is the size of the palette previews (180 x 163), so the tour lays both out the same way. Needs Pillow."""

import sys
from pathlib import Path

from PIL import Image, ImageDraw

SOURCES = (
	("default", "win32ss/user/user32/resources/ocr_normal.cur"),
	("outline", "media/cursors/afterglow-outline-arrow.cur"),
	("large", "media/cursors/afterglow-large-arrow.cur"),
)
SIZE = (180, 163)
TILE = (22, 26, 48)
PANEL = (214, 214, 224)


def arrow(path):
	image = Image.open(path).convert("RGBA")
	box = image.getbbox()
	return image.crop(box) if box else image


def tile(pointer):
	zoom = 3 if max(pointer.size) * 3 <= 130 else 2  # the same zoom for the two normal sets, so the Large one looks larger
	big = pointer.resize((pointer.width * zoom, pointer.height * zoom), Image.NEAREST)
	out = Image.new("RGB", SIZE, TILE)
	draw = ImageDraw.Draw(out)
	draw.rectangle((14, 14, SIZE[0] - 15, SIZE[1] - 15), fill=PANEL)
	out.paste(big, ((SIZE[0] - big.width) // 2, (SIZE[1] - big.height) // 2), big)
	return out


def main(argv):
	if len(argv) != 3:
		sys.exit(__doc__)
	root, out_dir = Path(argv[1]), Path(argv[2])
	out_dir.mkdir(parents=True, exist_ok=True)
	for name, relative in SOURCES:
		tile(arrow(root / relative)).save(out_dir / f"afterglow-pointer-{name}.bmp")
	return 0


if __name__ == "__main__":
	sys.exit(main(sys.argv))
