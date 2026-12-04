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
| `porchlight-pages` | `crates/porchlight-pages` | The host command that validates, lints and describes a pages file |
| The schema | `schema/pages.schema.json` | The contract of a pages file (JSON Schema, draft 2020-12), vendored by the Remix Builder |
| The Afterglow tour | `pages/afterglow/pages.en-CA.toml` | The eight pages the program ships with |
| `AGPORCH.EXE` | `platforms/win32` | The ReactOS program: its own workspace, `no_std`, Pentium, Unicode Win32, built reproducibly |

## Behaviour

**Start.** At start the program reads the tour: `%SystemRoot%\Afterglow\Porchlight\pages.<locale>.toml`, then `pages.toml` in the same folder, else the pages embedded in the program (WLC-7). A file that does not read is ignored and the embedded pages show. With `/startup` it first exits silently when the machine switch `Autostart` is `0`, when `HKLM\SYSTEM\CurrentControlSet\Control\MiniNT` exists (the live disc), or in safe mode; started from the Start menu it always shows. A second start brings the first window forward (WLC-9).

**Window.** One fixed-size window, client area 640 × 440 at 96 DPI, scaled at 120 DPI. A left band with art and "Step n of m", the page title, the body, up to six action rows, and at the bottom "Show this at startup", Back, Next and Close. Everything works by keyboard: Tab and Shift+Tab, Enter, Alt+N and Alt+B, Page Down and Page Up between pages, Esc to close. The window title is the tour's `title`, a dash and the page title.

**Actions.** An action runs a program with arguments through `CreateProcessW`. A bare name is looked up in `%SystemRoot%\system32`; a path must be inside `%SystemRoot%` or the pages file's folder unless the tour says `allow_external_run = true` (a remix's own app folder). `when` hides a row: `exists:PATH`, `not-exists:PATH`, `live` or `installed`, and nothing more. Paths expand environment variables.

**Startup.** The per-user `Run` value `AfterglowPorchlight` is the single truth for "Show this at startup" (WLC-8). Unticking deletes it, ticking writes it back, and `LastPage` under `HKCU\Software\Liminal HQ\Afterglow Porchlight` reopens the tour where the person left it.

**What is built so far.** The model, the schema, the checker and a first-light window that reads the embedded tour and draws its first page. The paged window, the actions, the images, the autostart switches and the animation are not built yet (see `docs/plan.md`).

## Interfaces

**Pages file.** TOML, a strict subset: tables, arrays of tables, basic and literal strings (including `"""` and `'''` blocks), integers and booleans, and `#` comments. Arrays, inline tables, floats, dates, and dotted or quoted keys are refused with their line. Every table is closed: an unknown key is an error.

```toml
schema = 1
[welcome]
title = "Welcome to Afterglow"
product = "Afterglow for ReactOS"
# allow_external_run = false

[[page]]
id = "look"                     # 1 to 32 of a-z, 0-9 and -, unique
title = "Look and colours"      # at most 60 characters
image = "band.bmp"              # optional: a built-in name or a 24-bit BMP beside the file
alt = "The Appearance tab"      # needed with an image
body = """
Paragraphs are separated by a blank line.
- A line starting with a dash is a bullet.
"""

[[page.action]]                 # at most six per page
id = "appearance"
label = "Appearance"            # at most 32 characters
icon = "display"                # a built-in 32 px icon
run = "control.exe"
args = "desk.cpl,,2"
when = "exists:%SystemRoot%\\system32\\desk.cpl"
```

**Limits.** At most 16 pages and 6 actions a page. The checker also warns when a body will probably not fit its window: about 64 columns by 13 rows, less two rows for every two action rows. This is an estimate; the program's layout decides.

**Command line of `porchlight-pages`.** `check FILE [--json] [--deny-warnings] [--system-root PATH]` and `describe FILE`. Exit codes: 0 fine, 1 problems (a warning counts with `--deny-warnings`), 2 usage or an unreadable file.

**Command line of `AGPORCH.EXE`.** `/startup` (the automatic start, with the opt-outs above), `/selftest` (open, wait 400 ms, exit 0), later `/shot DIR`, `/dump`, `/play SCRIPT` and `/noanim` for tests. Exit codes: 0 fine, 3 the pages did not read, 4 no window.

## Settings and defaults

| Setting | Default | Meaning |
|---|---|---|
| `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` `AfterglowPorchlight` | Present on a fresh install of the Afterglow disc | Starts the tour at each logon until it is unticked or deleted |
| `HKLM\Software\Liminal HQ\Afterglow Porchlight` `Autostart` | Absent (automatic start allowed) | `0` stops every automatic start on the machine; the Start menu entry still works |
| `HKCU\Software\Liminal HQ\Afterglow Porchlight` `LastPage` | Absent | The page to reopen at |
| The fork's build switch `AFTERGLOW_PORCHLIGHT` | `autostart` | `autostart`, `menu` (the program and its Start menu entry, no `Run` value) or `off` (nothing) |
| A remix recipe's `[porchlight]` table | Per pattern | `enabled`, `autostart` and `pages` (a folder of pages and images copied to `%SystemRoot%\Afterglow\Porchlight\`) |

## Security and privacy

The program reads its own pages and the registry values above and writes only its own two keys and the `Run` value. It opens no network connection, collects nothing and phones nowhere. Actions run only what a pages file names, and only from `%SystemRoot%` or the pages folder unless the file says otherwise, so a pages file can be trusted exactly as far as the folder it sits in. `..` never climbs out of a root.

## Limits

- Code at most 96 KiB, the whole program with its pages and art at most 640 KiB (the check script holds the first until the art is in).
- The program has no writable data section: state lives on the heap and in window data.
- Fonts, DPI and high contrast follow the plan; none of it is built yet.
