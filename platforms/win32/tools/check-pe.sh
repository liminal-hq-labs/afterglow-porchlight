#!/usr/bin/env bash
# Checks the structure of AGPORCH.EXE: a 32-bit Intel GUI program for Windows NT 5.0 and later, fixed at its base with no relocations, with only
# code and read-only data, and no C runtime. Usage: check-pe.sh <exe>
#
# (c) Copyright 2026 Liminal HQ, Scott Morris
# SPDX-License-Identifier: Apache-2.0 OR MIT
# After `afterglow-savers` `platforms/win32/tools/check-pe.sh` (see PROVENANCE.md): the subsystem version is 5.0, and the resource checks wait for
# the package that adds the icon and version information.

set -euo pipefail

exe="${1:?usage: check-pe.sh <exe>}"
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=objdump.sh
source "$here/objdump.sh"
objdump="$(find_objdump)"

fail() { echo "FAIL check-pe: $*" >&2; exit 1; }
[ -f "$exe" ] || fail "$exe does not exist"

[ "$("$objdump" -f "$exe" | awk '/file format/ {print $NF}')" = "coff-i386" ] || fail "the machine is not coff-i386"
header="$("$objdump" -p "$exe")"
field() { awk -v key="$1" '$1 == key {print $2}' <<<"$header" | head -1; }
grep -q "^Magic.*(PE32)" <<<"$header" || fail "not a PE32 file"
[ "$(field MajorSubsystemVersion).$(field MinorSubsystemVersion)" = "5.0" ] || fail "the subsystem version is not 5.0"
grep -qi "Subsystem *00000002" <<<"$header" || fail "not a GUI program"
grep -q "relocations stripped" <<<"$header" || fail "the executable has relocations (it is built /FIXED)"
grep -q "NX_COMPAT" <<<"$header" || fail "NX_COMPAT is not set"

# Code and read-only data only: a `.data` section would be writable data the program should not have, and the `/MERGE:.data=.rdata` in
# .cargo/config.toml would make it fault. `.rsrc` joins the list when the icon and version information do.
found="$("$objdump" -h "$exe" | awk '$1 ~ /^[0-9]+$/ {print $2}' | tr '\n' ' ')"
[ "$found" = ".text .rdata " ] || fail "sections are '$found', expected '.text .rdata '"

dlls="$(awk '/DLL Name:/ {print tolower($3)}' <<<"$header" | sort -u | tr '\n' ' ')"
case "$dlls" in
*msvcrt* | *ucrt* | *vcruntime* | *api-ms-*) fail "imports a C runtime: $dlls" ;;
esac
echo "ok check-pe: PE32 GUI, subsystem 5.0, sections $found, imports from $dlls"
