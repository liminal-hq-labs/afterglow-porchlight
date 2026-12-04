#!/usr/bin/env python3
# Draw the contact sheet of the three Porchlight icon options beside sibling icons, on classic grey and on the Dusk desktop.
#
# (c) Copyright 2026 Liminal HQ, Scott Morris
# SPDX-License-Identifier: Apache-2.0 OR MIT
#
# Usage: contact_sheet.py OPTIONS_DIR OUT.png   (OPTIONS_DIR is what `render_icons.py --options` wrote)
# The siblings are read from the author's machine: Quill's app icon, two of the screen savers and Afterglow's browser icon in the ReactOS fork.
# It is a review aid for the owner, not part of the build, and it is not checked.
import os
import sys

from PIL import Image, ImageDraw

sys.dont_write_bytecode = True
HOME = os.path.expanduser("~")
SIBLINGS = [
	("Quill", f"{HOME}/source/experiments/quill16/assets/icon/QUILL.ICO"),
	("Savers: maze", f"{HOME}/source/liminal-hq-labs/afterglow-savers/platforms/win32/res/agmaze.ico"),
	("Savers: twilight", f"{HOME}/source/liminal-hq-labs/afterglow-savers/platforms/win32/res/agtwilit.ico"),
	("Afterglow: browser", f"{HOME}/source/worktrees/afterglow-for-reactos/shots-mouse/dll/win32/shell32/res/icons/512.ico"),
]
NAMES = {1: "Option 1: Doorway", 2: "Option 2: Porch lamp", 3: "Option 3: Lit window"}
CELL = 230


def frame(path, size):
	image = Image.open(path)
	return image.ico.getimage((size, size)).convert("RGBA")


def main():
	folder, out = sys.argv[1], sys.argv[2]
	width = CELL * 5 + 20
	sheet = Image.new("RGBA", (width * 2, 3 * 330 + 40), (40, 40, 48, 255))
	draw = ImageDraw.Draw(sheet)
	for row, number in enumerate((1, 2, 3)):
		items = [(NAMES[number], os.path.join(folder, f"porchlight-{number}.ico"))] + SIBLINGS
		for half, ground in enumerate(((212, 208, 200, 255), (9, 14, 42, 255))):
			left, top = half * width + 10, 20 + row * 330
			draw.rectangle([left - 5, top - 5, left + width - 15, top + 315], fill=ground)
			ink = (0, 0, 0, 255) if half == 0 else (230, 230, 235, 255)
			for column, (label, path) in enumerate(items):
				x = left + column * CELL
				draw.text((x + 4, top), label, fill=ink)
				sheet.alpha_composite(frame(path, 48).resize((192, 192), Image.NEAREST), (x + 4, top + 16))
				step = x + 4
				for size in (48, 32, 16):
					sheet.alpha_composite(frame(path, size), (step, top + 220))
					step += size + 8
				sheet.alpha_composite(frame(path, 16).resize((64, 64), Image.NEAREST), (x + 116, top + 212))
	sheet.convert("RGB").save(out)


if __name__ == "__main__":
	main()
