#!/usr/bin/env bash
# Takes a frame of every page of the tour under Wine and writes them to a folder. Usage: scripts/shots-wine.sh OUT_DIR [exe] [interval-ms]
#
# (c) Copyright 2026 Liminal HQ, Scott Morris
# SPDX-License-Identifier: Apache-2.0 OR MIT

# The program runs with `/autoplay`, which steps through the pages on a timer and exits after the last, inside a Wine desktop window of its
# own (so Wine draws the title bar) on a virtual 1024 x 768 display. A screenshot of the whole display is taken every 300 ms while the program
# runs, and a frame identical to the one before it is dropped. One Wine at a time: the script starts one and waits for that one only. The
# Wine prefix is a throwaway. Fonts differ under Wine, so the frames are for review, not for gating.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
out="${1:?usage: shots-wine.sh OUT_DIR [exe] [interval-ms]}"
exe="${2:-$root/platforms/win32/dist/AGPORCH.EXE}"
interval="${3:-2000}"
language="${4:-}"
for tool in wine xvfb-run import; do
	command -v "$tool" >/dev/null || { echo "shots-wine: $tool is not installed" >&2; exit 2; }
done
[ -f "$exe" ] || { echo "shots-wine: $exe does not exist; run platforms/win32/build.sh first" >&2; exit 2; }
mkdir -p "$out"
prefix="$(mktemp -d "${TMPDIR:-/tmp}/porchlight-wine.XXXXXX")"
trap 'rm -rf "$prefix"' EXIT

export WINEPREFIX="$prefix" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml="
# shellcheck disable=SC2016  # the inner script is expanded by the shell xvfb-run starts
xvfb-run -a -s "-screen 0 1024x768x24" bash -c '
	exe="$1"; out="$2"; interval="$3"; language="$4"; images="$5"; docs="$6"
	# the program runs from a folder named Afterglow\Porchlight, so it finds its pictures beside it, and the disc documents sit in the Windows folder
	wine wineboot -u >/dev/null 2>&1 || true
	mkdir -p "$WINEPREFIX/drive_c/Afterglow/Porchlight"
	cp "$exe" "$WINEPREFIX/drive_c/Afterglow/Porchlight/AGPORCH.EXE"
	[ -d "$images" ] && cp -r "$images" "$WINEPREFIX/drive_c/Afterglow/Porchlight/images"
	[ -d "$docs" ] && cp "$docs"/*.txt "$WINEPREFIX/drive_c/windows/" 2>/dev/null || true
	exe="C:\\Afterglow\\Porchlight\\AGPORCH.EXE"
	if [ -n "$language" ]; then wine reg add "HKCU\\Software\\Liminal HQ\\Afterglow Porchlight" /v Language /t REG_SZ /d "$language" /f /reg:32 >/dev/null 2>&1; fi
	wine explorer /desktop=porchlight,1024x768 "$exe" /autoplay "$interval" >/dev/null 2>&1 &
	pid=$!
	sleep 3
	n=0
	last=""
	while kill -0 "$pid" 2>/dev/null; do
		frame="$out/raw-$(printf %03d "$n").png"
		import -window root "$frame" 2>/dev/null || true
		if [ -n "$last" ] && cmp -s "$frame" "$last"; then rm -f "$frame"; else last="$frame"; n=$((n + 1)); fi
		sleep 0.3
	done
	wait "$pid" || true
' bash "$exe" "$out" "$interval" "$language" "${PORCHLIGHT_IMAGES:-$root/pages/afterglow/images}" "${PORCHLIGHT_DOCS:-}"
count=0
for frame in "$out"/raw-*.png; do
	[ -f "$frame" ] || continue
	count=$((count + 1))
	mv "$frame" "$out/frame-$(printf %02d "$count").png"
done
echo "ok shots-wine: $count frames in $out"
