#!/usr/bin/env bash
# Checks the built AGPORCH.EXE: structure, imports, Pentium instructions and the size budget. Usage: check.sh [directory]
#
# (c) Copyright 2026 Liminal HQ, Scott Morris
# SPDX-License-Identifier: Apache-2.0 OR MIT

set -euo pipefail

here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
dir="${1:-$here/dist}"
exe="$dir/AGPORCH.EXE"
# The plan's budget is 640 KiB for the whole program with its pages and art; the code alone stays under 96 KiB. Until the art is in, the
# whole file has the code's 96 KiB.
limit=98304

bash "$here/tools/check-pe.sh" "$exe"
bash "$here/tools/check-imports.sh" "$exe"
bash "$here/tools/scan-pentium.sh" "$exe"
size="$(stat -c %s "$exe")"
if [ "$size" -gt "$limit" ]; then
	echo "FAIL check: AGPORCH.EXE is $size bytes, over the $limit byte budget" >&2
	exit 1
fi
echo "ok check win32: AGPORCH.EXE $size bytes of $limit"
