#!/usr/bin/env bash
# Runs the built AGPORCH.EXE under Wine on a virtual display and checks it opens its window and exits 0 by itself.
# Usage: scripts/smoke-wine.sh [exe]
#
# (c) Copyright 2026 Liminal HQ, Scott Morris
# SPDX-License-Identifier: Apache-2.0 OR MIT

# `/selftest` closes the window after 400 ms, so a hang is a failure: the run is cut off at 60 s. The Wine prefix is a throwaway folder, never
# the user's own. This proves the program loads, reads its embedded pages and makes a window; it does not prove it looks right (fonts differ
# under Wine) and says nothing about ReactOS itself.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
exe="${1:-$root/platforms/win32/dist/AGPORCH.EXE}"
command -v wine >/dev/null || { echo "smoke-wine: wine is not installed" >&2; exit 2; }
command -v xvfb-run >/dev/null || { echo "smoke-wine: xvfb-run is not installed" >&2; exit 2; }
[ -f "$exe" ] || { echo "smoke-wine: $exe does not exist; run platforms/win32/build.sh first" >&2; exit 2; }

prefix="$(mktemp -d "${TMPDIR:-/tmp}/porchlight-wine.XXXXXX")"
# the Wine server outlives the program for a few seconds and would write its registry into a folder already deleted
trap 'WINEPREFIX="$prefix" wineserver -k 2>/dev/null || true; WINEPREFIX="$prefix" wineserver -w 2>/dev/null || true; rm -rf "$prefix"' EXIT
set +e
WINEPREFIX="$prefix" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" timeout 60 xvfb-run -a wine "$exe" /selftest
code=$?
set -e
if [ "$code" -ne 0 ]; then
	echo "FAIL smoke-wine: AGPORCH.EXE exited $code (3 = the embedded pages did not read, 4 = no window, 124 = it did not close)" >&2
	exit 1
fi
echo "ok smoke-wine: AGPORCH.EXE opened its window and exited 0"
