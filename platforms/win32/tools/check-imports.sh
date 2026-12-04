#!/usr/bin/env bash
# Checks that every import of AGPORCH.EXE is on imports.allow (the functions Windows NT 5.0, ReactOS and later all export), and that none
# is an ANSI entry point. The list and the executable must agree both ways: an allowed function that is not imported is stale.
# Usage: check-imports.sh <exe>
#
# (c) Copyright 2026 Liminal HQ, Scott Morris
# SPDX-License-Identifier: Apache-2.0 OR MIT
# After `afterglow-savers` `platforms/win32/tools/check-imports.sh` (see PROVENANCE.md): the rule about `W` is turned round.

set -euo pipefail

exe="${1:?usage: check-imports.sh <exe>}"
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=objdump.sh
source "$here/objdump.sh"
objdump="$(find_objdump)"

fail() { echo "FAIL check-imports: $*" >&2; exit 1; }

got="$("$objdump" -p "$exe" | awk '/DLL Name:/ {dll=tolower($3)} /^ +[0-9]+ +[A-Za-z_]/ {print dll "!" $2}' | sort -u)"
allow="$(grep -v '^#' "$here/../imports.allow" | grep -v '^$' | awk '{print $1}' | sort -u)"
[ -n "$got" ] || fail "no imports found (is $exe a PE file?)"

lower() { tr '[:upper:]' '[:lower:]'; }
while IFS= read -r import; do
	grep -qixF "$import" <<<"$allow" || fail "not on the allowlist: $import"
	# An ANSI entry point is a name ending in `A` after a lower case letter, for a function that has a Unicode twin.
	case "$import" in *[a-z]A) fail "ANSI entry point: $import" ;; esac
done <<<"$got"
stale="$(comm -13 <(lower <<<"$got" | sort -u) <(lower <<<"$allow" | sort -u) | tr '\n' ' ')"
[ -z "$stale" ] || fail "imports.allow lists functions the executable does not import: $stale"
echo "ok check-imports: $(wc -l <<<"$got") imports, all on the allowlist, none ANSI"
