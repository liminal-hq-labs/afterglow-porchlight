#!/usr/bin/env python3
# Render the Porchlight icon masters to .ico files, and check the committed icon against them.
#
# (c) Copyright 2026 Liminal HQ, Scott Morris
# SPDX-License-Identifier: Apache-2.0 OR MIT
#
# Usage: render_icons.py                  write art/masters/*.svg and platforms/win32/res/agporch.ico (option 1)
#        render_icons.py --options DIR    also write porchlight-1.ico, -2.ico and -3.ico into DIR, for the contact sheet
#        render_icons.py --check          write nothing; fail if the masters, the icon or art/SHA256SUMS have drifted
#
# The icon is built the way Afterglow's own set is (themes repo docs/reactos-desktop-icons.md): 16, 32 and 48 px in that order, each
# frame 32-bit BGRA as an uncompressed BMP DIB with no PNG, an all-zero AND mask because the alpha does the shaping, the 48 and 32 px frames
# rendered from the 48 grid master and the 16 px frame from its own pixel-placed master. ReactOS 0.4.16 loads that form. Needs rsvg-convert
# and Pillow. `--check` compares the committed icon with a fresh render within a small tolerance, because librsvg's anti-aliasing is not the
# same in every release, and compares everything else byte for byte: the masters (the generator is deterministic), the committed icon's hash
# in art/SHA256SUMS, and the icon's structure.
import hashlib
import io
import os
import struct
import subprocess
import sys
import tempfile

from PIL import Image

sys.dont_write_bytecode = True
HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
sys.path.insert(0, HERE)
import gen_icons  # noqa: E402

MASTERS = os.path.join(HERE, "masters")
ICON = os.path.join(ROOT, "platforms", "win32", "res", "agporch.ico")
SUMS = os.path.join(HERE, "SUMS")
SIZES = (16, 32, 48)
CHOSEN = 1  # the option the build uses until the owner picks
TOLERANCE_MEAN = 1.5  # mean absolute difference per channel, of 255
TOLERANCE_MAX = 64


def rasterise(svg, size):
	try:
		png = subprocess.run(["rsvg-convert", "--format", "png", "--width", str(size), "--height", str(size), svg], check=True, stdout=subprocess.PIPE).stdout
	except FileNotFoundError:
		sys.exit("render_icons.py: rsvg-convert is required (the librsvg2-bin package)")
	return Image.open(io.BytesIO(png)).convert("RGBA")


def dib(image):
	"""A 32-bit BGRA DIB for an icon frame: the header with the doubled height, the colour rows bottom first, an all-zero AND mask."""
	width, height = image.size
	header = struct.pack("<IiiHHIIiiII", 40, width, height * 2, 1, 32, 0, width * height * 4, 0, 0, 0, 0)
	pixels = image.tobytes()
	rows = []
	for y in range(height - 1, -1, -1):
		row = pixels[y * width * 4 : (y + 1) * width * 4]
		rows.append(b"".join(row[x : x + 4][2::-1] + row[x + 3 : x + 4] for x in range(0, len(row), 4)))
	mask = bytes(((width + 31) // 32) * 4 * height)
	return header + b"".join(rows) + mask


def ico(frames):
	"""An .ico of the frames in order: the directory, then each DIB."""
	directory = struct.pack("<HHH", 0, 1, len(frames))
	offset = 6 + 16 * len(frames)
	body = b""
	for image in frames:
		data = dib(image)
		width, height = image.size
		directory += struct.pack("<BBBBHHII", width % 256, height % 256, 0, 0, 1, 32, len(data), offset)
		offset += len(data)
		body += data
	return directory + body


def frames_for(number, folder):
	big = os.path.join(folder, f"porchlight-{number}.svg")
	small = os.path.join(folder, f"porchlight-{number}-16.svg")
	return [rasterise(small if size == 16 else big, size) for size in SIZES]


def read_ico(data):
	"""The frames of an .ico written by `ico()`, as RGBA images, with the structure checked on the way."""
	reserved, kind, count = struct.unpack_from("<HHH", data, 0)
	assert (reserved, kind, count) == (0, 1, len(SIZES)), "the icon directory is wrong"
	frames = []
	for index, size in enumerate(SIZES):
		width, height, colours, zero, planes, bits, length, offset = struct.unpack_from("<BBBBHHII", data, 6 + 16 * index)
		assert (width, height, colours, zero, planes, bits) == (size, size, 0, 0, 1, 32), f"frame {index} is not a {size} px 32-bit frame"
		header = struct.unpack_from("<IiiHHIIiiII", data, offset)
		assert header[0] == 40 and header[1] == size and header[2] == size * 2 and header[4] == 32 and header[5] == 0, f"frame {size} has the wrong DIB header"
		colour_bytes = size * size * 4
		mask = data[offset + 40 + colour_bytes : offset + length]
		assert len(mask) == ((size + 31) // 32) * 4 * size and not any(mask), f"frame {size}: the AND mask is not all zero"
		raw = data[offset + 40 : offset + 40 + colour_bytes]
		pixels = bytearray()
		for y in range(size - 1, -1, -1):
			row = raw[y * size * 4 : (y + 1) * size * 4]
			for x in range(size):
				b, g, r, a = row[x * 4 : x * 4 + 4]
				pixels += bytes((r, g, b, a))
		frames.append(Image.frombytes("RGBA", (size, size), bytes(pixels)))
	return frames


def sha(path):
	with open(path, "rb") as f:
		return hashlib.sha256(f.read()).hexdigest()


def write_masters(folder):
	os.makedirs(folder, exist_ok=True)
	gen_icons.main_to(folder)


def sums_text():
	lines = [f"{sha(os.path.join(MASTERS, name))}  masters/{name}" for name in sorted(os.listdir(MASTERS)) if name.endswith(".svg")]
	lines += [f"{sha(ICON)}  ../platforms/win32/res/agporch.ico", f"{sha(os.path.join(HERE, 'gen_icons.py'))}  gen_icons.py", f"{sha(os.path.abspath(__file__))}  render_icons.py"]
	return "\n".join(lines) + "\n"


def check():
	problems = []
	with tempfile.TemporaryDirectory() as scratch:
		gen_icons.main_to(scratch)
		for name in sorted(os.listdir(scratch)):
			path = os.path.join(MASTERS, name)
			if not os.path.exists(path) or open(path, "rb").read() != open(os.path.join(scratch, name), "rb").read():
				problems.append(f"art/masters/{name} differs from what gen_icons.py draws")
		frames = frames_for(CHOSEN, MASTERS)
	try:
		committed = read_ico(open(ICON, "rb").read())
	except (AssertionError, OSError, struct.error) as error:
		return problems + [f"platforms/win32/res/agporch.ico: {error}"]
	for size, fresh, old in zip(SIZES, frames, committed):
		a, b = fresh.tobytes(), old.tobytes()
		differences = [abs(x - y) for x, y in zip(a, b)]
		mean = sum(differences) / len(differences)
		if mean > TOLERANCE_MEAN or max(differences) > TOLERANCE_MAX:
			problems.append(f"the {size} px frame of agporch.ico differs from a fresh render (mean {mean:.2f}, largest {max(differences)})")
		if old.getchannel("A").getextrema()[0] != 0 or old.getchannel("A").getextrema()[1] != 255:
			problems.append(f"the {size} px frame has no clear corners and solid middle")
	if not os.path.exists(SUMS) or open(SUMS).read() != sums_text():
		problems.append("art/SUMS does not match the masters, the icon and the scripts: run render_icons.py and look at the result before recording it")
	return problems


def main():
	args = sys.argv[1:]
	if "--check" in args:
		problems = check()
		for problem in problems:
			print(f"FAIL render_icons: {problem}", file=sys.stderr)
		if problems:
			sys.exit(1)
		print("ok render_icons: the masters, agporch.ico and art/SUMS match")
		return
	write_masters(MASTERS)
	os.makedirs(os.path.dirname(ICON), exist_ok=True)
	with open(ICON, "wb") as f:
		f.write(ico(frames_for(CHOSEN, MASTERS)))
	if "--options" in args:
		folder = args[args.index("--options") + 1]
		os.makedirs(folder, exist_ok=True)
		for number in gen_icons.OPTIONS:
			with open(os.path.join(folder, f"porchlight-{number}.ico"), "wb") as f:
				f.write(ico(frames_for(number, MASTERS)))
	with open(SUMS, "w") as f:
		f.write(sums_text())
	print(f"render_icons: wrote art/masters, agporch.ico (option {CHOSEN}) and art/SUMS")


if __name__ == "__main__":
	main()
