#!/usr/bin/env bash
# Builds AGPORCH.EXE in three different directories and compares the bytes. Usage: scripts/repro-win32.sh
#
# (c) Copyright 2026 Liminal HQ, Scott Morris
# SPDX-License-Identifier: Apache-2.0 OR MIT
# After `afterglow-savers` `scripts/repro-win32.sh` (see platforms/win32/PROVENANCE.md).

# The three paths differ in depth and length, because a build that depends on the checkout path can hide behind two lucky ones. The copies
# and their build output live in a folder of their own under the cache (one per run) and are removed when the script ends. Set
# REPRO_ROOT to put them somewhere other than ~/.cache/afterglow-porchlight, for a disk with room.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
base="${REPRO_ROOT:-${HOME}/.cache/afterglow-porchlight}"
mkdir -p "$base"
work="$(mktemp -d "$base/repro-win32.XXXXXX")"
trap 'rm -rf "$work"' EXIT

copies=(one/afterglow two/second-place three/a/much/deeper/directory/with-a-longer-name)
for copy in "${copies[@]}"; do
	mkdir -p "$work/$copy"
	(cd "$root" && git ls-files --cached --others --exclude-standard -z | xargs -0 -I{} cp -P --parents {} "$work/$copy/")
done
first=""
for copy in "${copies[@]}"; do
	(cd "$work/$copy" && CARGO_TARGET_DIR="$work/$copy/target" bash platforms/win32/build.sh --out "$work/$copy/out" >/dev/null 2>&1) || {
		echo "FAIL repro win32: the build in $copy failed" >&2
		exit 1
	}
	sum="$(sha256sum "$work/$copy/out/AGPORCH.EXE" | awk '{print $1}')"
	if [ -z "$first" ]; then
		first="$sum"
	elif [ "$sum" != "$first" ]; then
		echo "FAIL repro win32: the build in $copy differs ($sum, not $first)" >&2
		exit 1
	fi
done
echo "ok repro win32: three directories, one file ($first)"
