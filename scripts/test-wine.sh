#!/usr/bin/env bash
# Runs AGPORCH.EXE under Wine through the things its buttons and switches do, and checks each result. Usage: scripts/test-wine.sh [exe]
#
# (c) Copyright 2026 Liminal HQ, Scott Morris
# SPDX-License-Identifier: Apache-2.0 OR MIT

# One throwaway Wine prefix and one Wine at a time, on one virtual display that every Wine command shares: the script starts itself again under
# `xvfb-run`. A Wine server that first starts with no display (the prefix's `wineboot -u`, a `wine reg`) settles on a desktop with no
# graphics driver for good, and every window after that fails with exit 4 (Wine 9, as on the ubuntu-24.04 runners).
# It checks: the window opens and closes (`/selftest`); the "Show
# this at startup" box writes and then deletes the per-user Run value; an automatic start (`/startup`) is skipped by the machine switch
# `Autostart = 0` and by the live disc's `MiniNT` key; a remix's pages file under `%ProgramFiles%\Afterglow\Porchlight\` is read, as is its `settings.toml`, which a person's own settings file under `%APPDATA%` beats, and one that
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

if [ -z "${PORCHLIGHT_WINE_DISPLAY:-}" ]; then
	PORCHLIGHT_WINE_DISPLAY=1 exec xvfb-run -a -s "-screen 0 1024x768x24" bash "${BASH_SOURCE[0]}" "$@"
fi

prefix="$(mktemp -d "${TMPDIR:-/tmp}/porchlight-wine.XXXXXX")"
cleanup() {
	WINEPREFIX="$prefix" wineserver -k 2>/dev/null || true
	WINEPREFIX="$prefix" wineserver -w 2>/dev/null || true
	rm -rf "$prefix"
}
trap cleanup EXIT
export WINEPREFIX="$prefix" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml="
failures=0

# agporch ARGS...: runs the program on a virtual display; prints nothing; its exit code is the result. Cut off at 40 s.
agporch() {
	local code=0
	timeout 40 wine "$exe" "$@" >/dev/null 2>&1 || code=$?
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

expect "the high contrast switch opens the window" 0 /contrast /selftest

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

# Choosers (WLC-48, WLC-49): a pointer set is written under HKCU\Control Panel\Cursors from the system's own list of schemes, and a colour scheme is
# a command; both are one choice per click. The system's list is seeded the way hivesft.inf has it (the default's paths are empty).
schemes='HKLM\Software\Microsoft\Windows\CurrentVersion\Control Panel\Cursors\Schemes'
wine reg add "$schemes" /v "Afterglow Default" /t REG_EXPAND_SZ /d ",,,,,,,,,,,,,," /f /reg:32 >/dev/null 2>&1
wine reg add "$schemes" /v "Afterglow Outline" /t REG_EXPAND_SZ /d '%SystemRoot%\Cursors\afterglow-outline-arrow.cur,%SystemRoot%\Cursors\afterglow-outline-help.cur,,,,,,,,,,,,,' /f /reg:32 >/dev/null 2>&1
cursors() { wine reg query 'HKCU\Control Panel\Cursors' "$@" /reg:32 2>/dev/null | tr -d '\r'; }
expect "choosing a pointer set runs without an error box" 0 /play next,next,next,next,choose:1,close
check "the Outline set's name is written as the scheme" grep -q 'REG_SZ    Afterglow Outline' <<<"$(cursors /ve)"
check "its arrow is the scheme's own path, as an expandable string" grep -q 'REG_EXPAND_SZ    %SystemRoot%.Cursors.afterglow-outline-arrow.cur' <<<"$(cursors /v Arrow)"
check "the system scheme source is recorded" grep -q '0x2' <<<"$(cursors /v 'Scheme Source')"
expect "going back to the default" 0 /play next,next,next,next,choose:0,close
check "the default set's name is written" grep -q 'REG_SZ    Afterglow Default' <<<"$(cursors /ve)"
if grep -q 'afterglow-outline' <<<"$(cursors /v Arrow)"; then echo "FAIL the default's empty slot replaces the Outline arrow" >&2; failures=$((failures + 1)); else echo "ok   the default's empty slot replaces the Outline arrow"; fi
# Clicks 300 ms apart: the second waits for the first to settle (1.8 s) and then applies, so the last click is the one that stays (it was
# dropped). The dark steps only pass the time. The set is the default here, so the Outline set can only come from the second click.
expect "two choices 300 ms apart" 0 /playms 300 /play next,next,next,next,choose:0,choose:1,dark,dark,dark,dark,dark,dark,dark,close
check "the second click is applied after the first: the Outline set is written" grep -q 'REG_SZ    Afterglow Outline' <<<"$(cursors /ve)"
expect "one back to the first, 300 ms apart" 0 /playms 300 /play next,next,next,next,choose:1,choose:0,dark,dark,dark,dark,dark,dark,dark,close
check "the click back wins too: the default set is written" grep -q 'REG_SZ    Afterglow Default' <<<"$(cursors /ve)"
expect "choosing a colour scheme, light, runs its command" 0 /play next,next,light,choose:1,dark,close
mkdir -p "$prefix/drive_c/windows"
printf 'Line one\r\nLine two\r\n' >"$prefix/drive_c/windows/AFTERGLOW-CHANGES.txt"
expect "the list of changes opens in the window and Esc comes back" 0 /play next,action:0,escape,next,close
rm -f "$prefix/drive_c/windows/AFTERGLOW-CHANGES.txt"

# Languages: the program ships English and French; a language is picked by the saved choice, else the system's language, else English.
expect "the program ships two languages" 2 /countlanguages

# A remix's pages.
# the program is 32-bit: under a 64-bit Wine its Program Files is the x86 one, and its folder is the one it reports for itself
if [ -d "$prefix/drive_c/Program Files (x86)" ]; then program_files="$prefix/drive_c/Program Files (x86)"; else program_files="$prefix/drive_c/Program Files"; fi
pages_dir="$program_files/Afterglow/Porchlight"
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
rm -f "$pages_dir/pages.toml"

# Settings (WLC-37 to WLC-41): a remix's settings.toml gives a default, the person's own file under %APPDATA% beats it, and the registry values
# the program wrote before the file existed still count.
appdata="$(wine cmd /c 'echo %APPDATA%' 2>/dev/null | tr -d '\r' | tail -1)"
appdata_dir="$(wine winepath -u "$appdata" 2>/dev/null | tr -d '\r')"
settings_file="$appdata_dir/Liminal HQ/Afterglow Porchlight/settings.toml"
cp "$root/tests/fixtures/pages.xx.toml" "$root/tests/fixtures/pages.yy.toml" "$pages_dir/"
printf 'version = 1\nlanguage = "yy"\n' >"$pages_dir/settings.toml"
expect "a remix's settings.toml gives the default language (5 pages)" 5 /countpages
mkdir -p "$(dirname "$settings_file")"
printf 'version = 1\nlanguage = "xx"\n' >"$settings_file"
expect "the person's own settings file beats the remix's default (3 pages)" 3 /countpages
printf 'lang = "yy"\n' >"$settings_file"
expect "a settings file from before versions is migrated (5 pages)" 5 /countpages
rm -f "$pages_dir/settings.toml"
printf 'version = 1\nlanguage = "xx"\nfuture_key = 1\n' >"$settings_file"
agporch /play next,close /remember || true
check "the page the tour closed on is written to the person's file" grep -q '^last_page = 1' "$settings_file"
check "a key this version does not know is kept" grep -q '^future_key = 1' "$settings_file"
check "the language stays in the file" grep -q '^language = "xx"' "$settings_file"
check "the file replaced is kept once as settings.toml.previous" test -f "$settings_file.previous"
rm -f "$settings_file" "$settings_file.previous" "$pages_dir/pages.xx.toml" "$pages_dir/pages.yy.toml"

# The program's own folder counts when it is named Afterglow\Porchlight, whatever Program Files is called (German ReactOS says Programme).
own="$prefix/drive_c/Programme/Afterglow/Porchlight"
mkdir -p "$own"
cp "$exe" "$own/AGPORCH.EXE"
cp "$root/tests/fixtures/pages.xx.toml" "$own/"
code=0
timeout 40 wine "$own/AGPORCH.EXE" /countlanguages >/dev/null 2>&1 || code=$?
if [ "$code" -eq 1 ]; then echo "ok   a remix's files beside the program, in a Programme folder, are read"; else echo "FAIL the program's own folder: exit $code, wanted 1" >&2; failures=$((failures + 1)); fi

if [ "$failures" -ne 0 ]; then
	echo "FAIL test-wine: $failures check(s) failed" >&2
	exit 1
fi
echo "ok test-wine: every check passed under Wine"
