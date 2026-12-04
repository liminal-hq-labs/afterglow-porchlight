#!/usr/bin/env python3
# Draw the contact sheet of the three Porchlight icon options beside sibling icons, on classic grey and on the Dusk desktop.
#
# (c) Copyright 2026 Liminal HQ, Scott Morris
# SPDX-License-Identifier: Apache-2.0 OR MIT
#
# Usage: contact_sheet.py OPTIONS_DIR SIBLINGS_DIR OUT.png   (OPTIONS_DIR is what `render_icons.py --options` wrote)
# It is a review aid for the owner, not part of the build, and it is not checked.
import os
import sys

from PIL import Image, ImageDraw

sys.dont_write_bytecode = True
HOME = os.path.expanduser("~")
# Sibling icons as 16, 32 and 48 px PNG frames named <name>-<size>.png, rendered from each app's master by the icon survey (the folder is
# the survey's `frames`). Quill is its real logo (quill.svg); Lintel's glyph is shown on a plate drawn for the survey.
SIBLINGS = [
	("Quill", "quillpng"),
	("Planboard", "planboard"),
	("Folio", "folio"),
	("Lintel", "lintel"),
	("Savers: maze", "agmaze"),
]
NAMES = {1: "Option 1: Hanging lantern", 2: "Option 2: Wall light", 3: "Option 3: Lamp post", 4: "Option 4: Globe lamp"}
CELL = 215


def frame(path, size):
	if path.endswith(".ico"):
		return Image.open(path).ico.getimage((size, size)).convert("RGBA")
	return Image.open(path).convert("RGBA")


def main():
	folder, siblings, out = sys.argv[1], sys.argv[2], sys.argv[3]
	width = CELL * 6 + 20
	rows = len(NAMES)
	sheet = Image.new("RGBA", (width * 2, rows * 330 + 40), (40, 40, 48, 255))
	draw = ImageDraw.Draw(sheet)
	for row, number in enumerate(NAMES):
		items = [(NAMES[number], lambda size, n=number: frame(os.path.join(folder, f"porchlight-{n}.ico"), size))]
		for label, name in SIBLINGS:
			items.append((label, lambda size, name=name: frame(os.path.join(siblings, f"{name}-{size}.png"), size)))
		for half, ground in enumerate(((212, 208, 200, 255), (9, 14, 42, 255))):
			left, top = half * width + 10, 20 + row * 330
			draw.rectangle([left - 5, top - 5, left + width - 15, top + 315], fill=ground)
			ink = (0, 0, 0, 255) if half == 0 else (230, 230, 235, 255)
			for column, (label, get) in enumerate(items):
				x = left + column * CELL
				draw.text((x + 4, top), label, fill=ink)
				sheet.alpha_composite(get(48).resize((192, 192), Image.NEAREST), (x + 4, top + 16))
				step = x + 4
				for size in (48, 32, 16):
					sheet.alpha_composite(get(size), (step, top + 220))
					step += size + 8
				sheet.alpha_composite(get(16).resize((64, 64), Image.NEAREST), (x + 116, top + 212))
	sheet.convert("RGB").save(out)


if __name__ == "__main__":
	main()
