#!/usr/bin/env bash
# Builds, or lints, AGPORCH.EXE with no C compiler and no C library.
# Usage: build.sh [build|clippy] [--out DIR]
#
# (c) Copyright 2026 Liminal HQ, Scott Morris
# SPDX-License-Identifier: Apache-2.0 OR MIT

# Rust, rust-lld's lld-link and a custom target for a Pentium (`i586-win32.json`). The program is copied to DIR, default
# platforms/win32/dist, as AGPORCH.EXE. `core` and `alloc` are built from source (-Zbuild-std): the prebuilt ones for a Pentium assume
# SSE2, which a Pentium lacks, and none of them carries the memory routines (`memcpy` and the rest) a program with no C library needs. The
# options are unstable, so RUSTC_BOOTSTRAP=1 lets the pinned stable toolchain accept them. Set CARGO_TARGET_DIR to keep the build output
# outside the tree. The result is reproducible: the same source and toolchain give the same file. After the savers' build.sh (see PROVENANCE.md).

set -euo pipefail

action="build"
out=""
while [ $# -gt 0 ]; do
	case "$1" in
	build | clippy) action="$1" ;;
	--out) shift; out="${1:?--out needs a directory}" ;;
	*) echo "usage: build.sh [build|clippy] [--out DIR]" >&2; exit 2 ;;
	esac
	shift
done

here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$here"
out="${out:-$here/dist}"
export RUSTC_BOOTSTRAP=1
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-4}"
target="i586-win32"
# shellcheck disable=SC2054  # the commas are inside the -Zbuild-std value, not between array elements
cargo_args=(--release --locked --target "$target.json" -Zbuild-std=core,alloc,compiler_builtins -Zbuild-std-features=compiler-builtins-mem -Zjson-target-spec)

case "$action" in
clippy)
	cargo clippy "${cargo_args[@]}" -- -D warnings
	;;
build)
	cargo build "${cargo_args[@]}"
	mkdir -p "$out"
	cp "${CARGO_TARGET_DIR:-$here/target}/$target/release/agporch.exe" "$out/AGPORCH.EXE"
	echo "build: $out/AGPORCH.EXE ($(stat -c %s "$out/AGPORCH.EXE") bytes)"
	;;
esac
