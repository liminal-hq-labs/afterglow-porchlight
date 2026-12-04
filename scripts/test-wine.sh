#!/usr/bin/env bash
# Runs AGPORCH.EXE under Wine through the things its buttons and switches do, and checks each result. Usage: scripts/test-wine.sh [exe]
#
# (c) Copyright 2026 Liminal HQ, Scott Morris
# SPDX-License-Identifier: Apache-2.0 OR MIT

# One throwaway Wine prefix and one Wine at a time, on a virtual display. It checks: the window opens and closes (`/selftest`); the "Show
# this at startup" box writes and then deletes the per-user Run value; an automatic start (`/startup`) is skipped by the machine switch
# `Autostart = 0` and by the live disc's `MiniNT` key; a remix's pages file under `%SystemRoot%\Afterglow\Porchlight\` is read, and one that
# does not read is ignored; every action of the shipped tour starts its program; and an action that cannot start shows an error box.
# `/play` presses the buttons from inside, half a second apart. This is Wine: it proves the logic and the registry code, not that ReactOS
# opens the settings window each button names.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
exe="${1:-$root/platforms/win32/dist/AGPORCH.EXE}"
for tool in wine xvfb-run; do
	command -v "$tool" >/dev/null || { echo "test-wine: $tool is not installed" >&2; exit 2; }
done
[ -f "$exe" ] || { echo "test-wine: $exe does not exist; run platforms/win32/build.sh first" >&2; exit 2; }

prefix="$(mktemp -d "${TMPDIR:-/tmp}/porchlight-wine.XXXXXX")"
cleanup() {
	WINEPREFIX="$prefix" wineserver -k 2>/dev/null || true
	rm -rf "$prefix"
}
trap cleanup EXIT
export WINEPREFIX="$prefix" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml="
failures=0

# agporch ARGS...: runs the program on a virtual display; prints nothing; its exit code is the result. Cut off at 40 s.
agporch() {
	local code=0
	timeout 40 xvfb-run -a wine "$exe" "$@" >/dev/null 2>&1 || code=$?
	return "$code"
}
expect() { # expect NAME WANTED ARGS...
	local name="$1" wanted="$2" code=0
	shift 2
	agporch "$@" || code=$?
	if [ "$code" -eq "$wanted" ]; then echo "ok   $name"; else echo "FAIL $name: exit $code, wanted $wanted" >&2; failures=$((failures + 1)); fi
}
run_value() { wine reg query 'HKCU\Software\Microsoft\Windows\CurrentVersion\Run' /v AfterglowPorchlight /reg:32 2>/dev/null | tr -d '\r'; }
check() { # check NAME COMMAND...
	local name="$1"
	shift
	if "$@"; then echo "ok   $name"; else echo "FAIL $name" >&2; failures=$((failures + 1)); fi
}

wine wineboot -u >/dev/null 2>&1 || true

expect "the window opens and closes by itself" 0 /selftest

# The box writes the Run value, and clicking it again deletes it.
if grep -q AfterglowPorchlight <<<"$(run_value)"; then echo "FAIL no Run value at first" >&2; failures=$((failures + 1)); else echo "ok   no Run value at first"; fi
agporch /play check,close || true
check "the box writes the Run value, with /startup" grep -q 'AGPORCH.EXE" /startup' <<<"$(run_value)"
agporch /play check,close || true
if grep -q AfterglowPorchlight <<<"$(run_value)"; then echo "FAIL the box deletes it again" >&2; failures=$((failures + 1)); else echo "ok   the box deletes it again"; fi

# Skipping an automatic start: exit 10 means skipped (with /selftest), 0 means the window opened.
expect "an automatic start runs by default" 0 /startup /selftest
# the program is 32-bit, and Wine's 64-bit prefix redirects its HKLM\Software; ReactOS has no such redirection
wine reg add 'HKLM\Software\Liminal HQ\Afterglow Porchlight' /v Autostart /t REG_DWORD /d 0 /f /reg:32 >/dev/null 2>&1
expect "Autostart = 0 skips an automatic start" 10 /startup /selftest
expect "Autostart = 0 does not stop a start from the menu" 0 /selftest
wine reg delete 'HKLM\Software\Liminal HQ\Afterglow Porchlight' /v Autostart /f /reg:32 >/dev/null 2>&1
wine reg add 'HKLM\SYSTEM\CurrentControlSet\Control\MiniNT' /f >/dev/null 2>&1
expect "the live disc (MiniNT) skips an automatic start" 10 /startup /selftest
expect "the live disc still opens from the menu" 0 /selftest
wine reg delete 'HKLM\SYSTEM\CurrentControlSet\Control\MiniNT' /f >/dev/null 2>&1

# The shipped tour: eight pages, and every action starts its program (an action that cannot start would block on an error box).
expect "the shipped tour has eight pages" 8 /countpages
expect "every button of the tour starts its program" 0 /play next,next,action:0,action:1,action:2,next,action:0,next,action:0,action:1,action:2,next,action:0,action:1,next,action:0,action:1,close

# Languages: the program ships English and French; a language is picked by the saved choice, else the system's language, else English.
expect "the program ships two languages" 2 /countlanguages

# A remix's pages.
pages_dir="$prefix/drive_c/windows/Afterglow/Porchlight"
mkdir -p "$pages_dir"
cat >"$pages_dir/pages.toml" <<'TOML'
schema = 1
[welcome]
title = "Meet the remix"
product = "A remix"
[[page]]
id = "one"
title = "One"
body = "First."
[[page]]
id = "two"
title = "Two"
body = "Second."
[[page.action]]
id = "broken"
label = "Cannot start"
run = "no-such-program-here.exe"
TOML
expect "a remix's pages file is read" 2 /countpages
agporch /play next,action:0 && code=0 || code=$?
if [ "$code" -eq 124 ]; then echo "ok   a button that cannot start shows an error box (the run waited on it)"; else echo "FAIL a failing button: exit $code, wanted the error box to block (124)" >&2; failures=$((failures + 1)); fi
wineserver -k 2>/dev/null || true
# A remix with two language files of its own replaces the shipped ones; the saved language picks between them, else the first.
rm -f "$pages_dir/pages.toml"
cp "$root/tests/fixtures/pages.xx.toml" "$root/tests/fixtures/pages.yy.toml" "$pages_dir/"
expect "a remix's two language files replace the shipped ones" 2 /countlanguages
expect "with no saved choice and no match the first language shows (3 pages)" 3 /countpages
wine reg add 'HKCU\Software\Liminal HQ\Afterglow Porchlight' /v Language /t REG_SZ /d yy /f /reg:32 >/dev/null 2>&1
expect "the saved language shows (5 pages)" 5 /countpages
wine reg delete 'HKCU\Software\Liminal HQ\Afterglow Porchlight' /v Language /f /reg:32 >/dev/null 2>&1
rm -f "$pages_dir/pages.xx.toml" "$pages_dir/pages.yy.toml"
printf 'schema = 1\n[welcome]\n' >"$pages_dir/pages.toml"
expect "a pages file that does not read is ignored for the embedded tour" 8 /countpages

if [ "$failures" -ne 0 ]; then
	echo "FAIL test-wine: $failures check(s) failed" >&2
	exit 1
fi
echo "ok test-wine: every check passed under Wine"
