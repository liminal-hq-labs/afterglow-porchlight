# Afterglow Porchlight specification

## Purpose

Afterglow Porchlight is a small welcome program for Afterglow for ReactOS, an unofficial remaster of ReactOS 0.4.16. It shows a short paged tour of what changed and where the settings are, in a window that opens at the first logon and again from the Start menu entry "Welcome to Afterglow". Its pages are data, so a remix of the disc can say its own thing without touching the program. The program is `AGPORCH.EXE` (WLC-5).

## Users and scenarios

- A person installs Afterglow for ReactOS and logs on for the first time. The tour opens, tells them what the system is and is not (unofficial, not endorsed by the ReactOS Project), and each page has buttons that open the ReactOS setting it describes.
- A person unticks "Show this at startup". The tour stays out of the way until they choose "Welcome to Afterglow" in the Start menu.
- A remixer builds a disc with their own pages: a different title, different text and buttons for their own programs, or no tour at all.
- An administrator sets one registry value and no user on the machine gets the tour by itself.

## Non-goals

- Not a first-logon action runner, a theme or scheme picker, an updater, or anything that reads the network.
- Not for Windows 9x, and not Lintel: the program is raw Win32 for ReactOS (WLC-6, WLC-11). It shares only data with other tools.
- Not a page editor and not the Remix Builder (WLC-10).
- Not translated yet: English (Canada) first, strings in data only.

## Components

| Part | Where | What |
|---|---|---|
| `porchlight-model` | `crates/porchlight-model` | `no_std` with `alloc`: the TOML subset parser, the page types, `when` conditions, lints and `describe()`. The program and the checker both use it |
| `porchlight-pages` | `crates/porchlight-pages` | The host command that validates, lints and describes a pages file, and reads and writes a settings file |
| `porchlight-settings` | `crates/porchlight-settings` | The settings backend: keys, the trait, the registry and file backends, layers and migrations |
| The schema | `schema/pages.schema.json` | The contract of a pages file (JSON Schema, draft 2020-12), vendored by the Remix Builder |
| The Afterglow tour | `pages/afterglow/pages.en.toml`, `pages.fr.toml` | The eight pages the program ships with, in English and a draft of Canadian French |
| The icon | `art/` | The masters (`gen_icons.py`), the renderer and check (`render_icons.py`) and `platforms/win32/res/agporch.ico` |
| `AGPORCH.EXE` | `platforms/win32` | The ReactOS program: its own workspace, `no_std`, Pentium, Unicode Win32, built reproducibly |

## Behaviour

**Start.** At start the program reads the tour: `pages*.toml` in the program's own folder, `%ProgramFiles%\Afterglow\Porchlight\` (WLC-43; the folder it runs from counts when it is named that way, so a localised Program Files works), else the pages embedded in the program (WLC-7). A file that does not read is ignored and the embedded pages show. With `/startup` it first exits silently when the machine switch `Autostart` is `0`, when `HKLM\SYSTEM\CurrentControlSet\Control\MiniNT` exists (the live disc), or in safe mode; started from the Start menu it always shows. A second start brings the first window forward (WLC-9).

**Window.** One fixed-size window, client area 640 × 440 at 96 DPI, scaled at 120 DPI, centred on the screen. A left band with placeholder art, "Step n of N" and a square for each page; the page title 14 pt bold and the body 8 pt, both in the face of the system message font (WLC-60; Tahoma if it cannot be read), with lines that start with a dash as bullets; up to six action buttons in two columns; and a bar with "Show this at startup", Back, Next and Close. Everything works by keyboard. Tab order (WLC-27, WLC-46): a chooser's Dark and Light pair and its pictures, then the page's actions in reading order, then on page 1 the language list (in its strip above the bar), then "Show this at startup", Back, Next and Close; a disabled Back is skipped, and Shift+Tab goes the other way round. The first focus is Next, or Close on the last page, whatever the page has. Enter, Alt+B, Alt+N, Alt+C and Alt+S, Page Down and Page Up between pages, Esc to close, F1 for the keys. The window title is the tour's `title`, a dash and the page title (just the title on the first page, whose title is the same).

**Actions.** An action runs a program with arguments through `CreateProcessW`. A bare name is looked up in `%SystemRoot%\system32`; a path must be inside `%SystemRoot%` or the pages file's folder unless the tour says `allow_external_run = true` (a remix's own app folder). `when` hides a row: `exists:PATH`, `not-exists:PATH`, `live` or `installed`, and nothing more. Paths expand environment variables.

**Startup.** The per-user `Run` value `AfterglowPorchlight` is the single truth for "Show this at startup" (WLC-8). Unticking deletes it, ticking writes it back, and `LastPage` under `HKCU\Software\Liminal HQ\Afterglow Porchlight` reopens the tour where the person left it.

**Languages.** A tour is one pages file per language (WLC-30). The language list (the page declares `language_picker = true`; page 1 does) is a small label and a drop-down in a strip just above the bottom bar's rule, shown only when there is more than one file, in each language's own name (WLC-48; there is no Windows language button). The program shows the saved language, else the one that fits the system's, else English. Every word the program says comes from the file (WLC-49): the `[welcome]` words (Back, Next, Close, the startup box, "Step n of N", the list's label) and the `[messages]` table (the F1 keys box, the error boxes, Dark and Light, the shown file's buttons); `porchlight-pages check` fails a file that lacks one. A remix's files in `%ProgramFiles%\Afterglow\Porchlight\` replace the shipped English and French.

**Settings.** The program keeps four things: the language, the page it was closed on, whether it starts at logon and the machine's switch. They live behind one trait (WLC-37): a person's values in a TOML file in the config folder (WLC-38; `%APPDATA%\Liminal HQ\Afterglow Porchlight\` on ReactOS), with the registry under the names the program has always used for the autostart and as the place they go when the file cannot be written (WLC-39), layered under the machine's `HKLM` switch and a remix's `settings.toml` (WLC-40). `porchlight-pages settings` reads and writes the file on a host (WLC-42). Where everything lives is WLC-43. See [docs/settings.md](docs/settings.md).

**Art.** The band is the Dusk landscape drawn in code (sky, stars, glow, sun, two hills; WLC-31). The program's icon, 16, 32 and 48 px, is the Afterglow-language icon of `art/` (WLC-32): in the title bar, the taskbar and Explorer, and what the Start menu shortcut's `AGPORCH.EXE,0` picks.

**What is built so far.** The model, the schema, the checker, the paged window with its buttons and keys, the actions, the "Show this at startup" box and the machine, live-disc and safe-mode switches. High contrast is built (WLC-47), and so are the choosers (the colour scheme and pointer set pictures, WLC-50 to WLC-52) and the in-window list of changes (WLC-53). Page images with alt text and the animation are not built yet; the French file is a draft (see `docs/plan.md`). Everything has run under Wine; ReactOS is recorded in the frames folder of the Afterglow fork's journey notes, not here.

**Choosers.** One choice applies at a time, because its command runs on its own for a moment. A click on a picture is marked at once. If a choice is still applying, the click waits and the latest one applies when the first has settled: at least 1.8 seconds after it started, and once the system's `current` value reports it, for up to six seconds more (WLC-59). No click is dropped, at any pace or in either direction along the row. The chooser reads the system again three seconds after the last choice applied, and not before the queue is empty.

## Interfaces

**Pages file.** One file per language, TOML, a strict subset: tables, arrays of tables, basic and literal strings (including `"""` and `'''` blocks), integers and booleans, and `#` comments. Arrays, inline tables, floats, dates, and dotted or quoted keys are refused with their line. Every table is closed: an unknown key is an error.

```toml
schema = 1
[welcome]
title = "Welcome to Afterglow"
product = "Afterglow for ReactOS"
language = "en"                 # with language_name; needed in every file when there is more than one
language_name = "English"
# back, next, close, startup, step ("Step {n} of {total}") and language_label: the words around the pages
# allow_external_run = false

[messages]                      # every other word the program says; all of them are required (WLC-49)
keys_help = "..."               # keys_caption, not_allowed, not_started, startup_not_saved, not_applied,
mode_dark = "&Dark"             # mode_light, view_notepad, view_back

[[page]]
id = "look"                     # 1 to 32 of a-z, 0-9 and -, unique
title = "Look and colours"      # at most 60 characters
image = "band.bmp"              # optional: a built-in name or a 24-bit BMP beside the file
alt = "The Appearance tab"      # needed with an image
body = """
Paragraphs are separated by a blank line.
- A line starting with a dash is a bullet.
"""

[[page.chooser]]                # at most two per page: pictures to pick from (WLC-50)
id = "palette"
label = "Colour scheme"
modes = true                    # a Dark and a Light choice; each choice then has value_light
apply = "command"              # or "cursors": switch the pointer set the value names
run = "rundll32.exe"           # command: {value} in args is the choice's value
args = "... /color:{value}"
current = "HKCU\\Software\\...\\ThemeManager|ColorName"   # where the system keeps the choice now

[[page.choice]]                 # at most six per chooser
chooser = "palette"
id = "ember"
label = "Ember"
image = "afterglow-preview-ember.bmp"          # a BMP in the program's images folder (180 x 163)
image_light = "afterglow-preview-ember-light.bmp"
value = "Ember"
value_light = "Ember Light"     # value_alt: another name the value may go by

[[page.action]]                 # at most six per page
id = "appearance"
label = "Appearance"            # at most 32 characters
icon = "display"                # a built-in 32 px icon
run = "control.exe"
args = "desk.cpl,,2"
when = "exists:%SystemRoot%\\system32\\desk.cpl"
# an action may instead have  view = "%SystemRoot%\\AFTERGLOW-CHANGES.txt"  to read a text file in the window (WLC-53)
```

**Limits.** At most 16 pages and 6 actions a page. The checker also warns when a body will probably not fit its window: about 64 columns by 13 rows, less two rows for every two action rows. This is an estimate; the program's layout decides.

**Command line of `porchlight-pages`.** `check FILE [--json] [--deny-warnings] [--system-root PATH]` and `describe FILE`. Exit codes: 0 fine, 1 problems (a warning counts with `--deny-warnings`), 2 usage or an unreadable file.

**Command line of `AGPORCH.EXE`.** `/startup` (the automatic start, with the opt-outs above), and for tests `/selftest` (open, wait 400 ms, exit 0; with `/startup`, a skipped start exits 10), `/autoplay MS` (step through the pages and exit), `/play STEPS` (`next`, `back`, `check`, `close`, `dark`, `light`, `escape`, `action:N` and `choose:N` separated by commas, 700 ms apart or `/playms MS` apart; Esc and the window's close are ignored until the steps run out) and `/countpages` (exit with the number of pages read) and `/countlanguages` (the number of language files). `/noanim` is read and does nothing yet. Exit codes: 0 fine, 3 the embedded pages did not read, 4 no window, 10 a skipped start under `/selftest`, or the page count under `/countpages`.

## Settings and defaults

| Setting | Default | Meaning |
|---|---|---|
| `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` `AfterglowPorchlight` | Present on a fresh install of the Afterglow disc | Starts the tour at each logon until it is unticked or deleted |
| `HKLM\Software\Liminal HQ\Afterglow Porchlight` `Autostart` | Absent (automatic start allowed) | `0` stops every automatic start on the machine; the Start menu entry still works |
| `%APPDATA%\Liminal HQ\Afterglow Porchlight\settings.toml` `last_page`, `language` | Absent | The page to reopen at, and the tag of the language file the person chose (WLC-43). `%APPDATA%` is `%USERPROFILE%\Application Data` where it is not set |
| `HKCU\Software\Liminal HQ\Afterglow Porchlight` `LastPage`, `Language` | Absent | The same two values where the file cannot be written (the live disc), and where an older install put them (still read) |
| `settings.toml` in the program's folder | Absent | A remix's defaults, under the person's own values and `HKLM` (WLC-40) |
| The fork's build switch `AFTERGLOW_PORCHLIGHT` | `autostart` | `autostart`, `menu` (the program and its Start menu entry, no `Run` value) or `off` (nothing) |
| A remix recipe's `[porchlight]` table | Per pattern | `enabled`, `autostart` and `pages` (a folder of pages, images and an optional `settings.toml` copied to `%ProgramFiles%\Afterglow\Porchlight\`, beside `AGPORCH.EXE`) |

## Security and privacy

The program reads its own pages and the registry values above and writes only its own two keys and the `Run` value. It opens no network connection, collects nothing and phones nowhere. Actions run only what a pages file names, and only from `%SystemRoot%` or the pages folder unless the file says otherwise, so a pages file can be trusted exactly as far as the folder it sits in. `..` never climbs out of a root.

## Limits

- The whole program at most 160 KiB until the images are in, and 640 KiB after (WLC-19).
- The program has no writable data section: state lives on the heap and in window data.
- High contrast (WLC-47) draws the band as a window-coloured panel with system-coloured words and dots, and every other word in the system's text colour; it was checked with the `/contrast` switch, not with a real scheme. At 120 DPI the window is 800 × 550, which does not fit an 800 × 600 screen with its frame; such a screen is at 96.
