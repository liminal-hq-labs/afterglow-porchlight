# Plan: Afterglow Porchlight, the welcome program

> **Status of this document.** The planner's plan for the program, copied here so the repository carries it, with the owner's decisions of 2026-12-04 applied: the product is **Porchlight** (the tour is "Welcome to Afterglow"), the repository `afterglow-porchlight`, the binary `AGPORCH.EXE`, the data folder `%SystemRoot%\Afterglow\Porchlight\`, the registry keys under `Software\Liminal HQ\Afterglow Porchlight`, the host crates `porchlight-model`, `porchlight-pages` and `porchlight-image`, and the decision prefix `WLC-`. The remix recipe's table is `[porchlight]` (the pages file's own `[welcome]` table keeps its name). The name candidates in section 1 are kept as history. [decisions.md](decisions.md) is the record of what was decided and [SPEC.md](../SPEC.md) of what the program does; where they and this plan differ, they win. What is built so far: the repository, the decision registry, the page model, the schema, `porchlight-pages` and a first-light window (WP-WLC-0, most of WP-WLC-2 and the start of WP-WLC-1).

Planner: Opus, 2026-12-04. Nothing is built, no repository is created and no tracked file is changed. Decision ids proposed: `WLC-` in the new repository, a `SHELL-` block in the fork (reserved with `scripts/next-id.sh SHELL 6 welcome-app` when the fork package starts), and `RMX-45` to `RMX-47` for the Remix Builder plan (its last row is RMX-44): the `[welcome]` keys, the vendored schema, the pattern defaults.

## The recommendation in four sentences

Build a new Labs repository, `afterglow-porchlight`, local first, holding a tiny `no_std` Rust Win32 program (`AGPORCH.EXE`, i586, raw `user32`/`gdi32` bindings in the afterglow-savers style) that shows a short paged walkthrough whose pages are data: a TOML file embedded in the program, which a remix can replace with its own file beside it. The fork ships it the way it ships `AGLOGON.SCR` (a built file pinned by source commit and checked by CI), under a CMake switch `AFTERGLOW_WELCOME = autostart | menu | off`, with a Start menu shortcut and a per-user `Run` value that the app's "Show this at startup" box removes. Lintel cannot target ReactOS 0.4.16 (it is std, winit and wgpu on Windows 10 1809 and later), so the app uses raw Win32 and shares only data with Lintel and the Remix Builder: the page schema as a vendored JSON Schema file and the message-catalogue format. The Remix Builder stays a separate repository (inside reactos-liminal, RMX-1) and talks to the welcome app only through a `[welcome]` table in `remix.toml` and a pages file it drops into the remix.

## What this plan was read from

The fork's `AGENTS.md`, `SPEC.md`, `docs/savers.md`, `assets/afterglow/savers.toml`, `media/inf/shortcuts.inf`, `boot/bootdata/CMakeLists.txt`, `txtsetup.sif`, `base/shell/explorer/startup.cpp`, `dll/win32/syssetup/install.c` and `wizard.c`, `dll/cpl/{desk,main,mmsys,intl}`, `base/applications/control/control.c`, `dll/win32/shell32/dialogs/folder_options.cpp`, `sdk/cmake/CMakeMacros.cmake`, `modules/rosapps/CMakeLists.txt`; labs-template (`docs/new-project.md`, `scripts/init-project.sh`, `assets/hero.svg`); afterfetch, afterglow-savers and liminal-installer (through a read-only survey); reactos-liminal at `origin/main` and Quill's `site/try-reactos/` (survey); Lintel's `README.md`, `SPEC.md`, `rust-toolchain.toml`, `messages/en-CA.toml`; `~/Documents/Liminal HQ/Remix builder/` (`PLAN.md`, `SCREENS.md`, `OWNER DECISIONS.md`); the fork's own `PLAN.md` section 7; Workflow chapters 02 and 09.

Facts that shape the plan:

- **No "Try Me" page exists** in Quill or reactos-liminal. The nearest is the browser page "Try Quill on ReactOS": a tip card ("Tip 1 of 4", Next tip, Hide tips) kept in `localStorage` `quill-try-tips` (SITE-135). It runs in the web page, not in the guest. Inside the guest, Quill's remix starts its programs with a plain HKCU `Run` key (`qagrr/quill-run.reg`), and opting out means dropping that file from `reg_files`.
- **The Remix Builder is planned, not built.** `rl` (Python) stays the engine; a Rust `remix` CLI and a Lintel app live in `remix/` inside reactos-liminal (RMX-1). A remix is a delta on the published AGR disc: it rewrites `afterglow.cab`, and first-logon items go through `AGSETUP.CMD` and `[[startup]]` → `remix-run.reg` (RMX-21).
- **No Rust Win32 repo has a manifest, DPI handling, image loading or `ShellExecute`.** Every one uses hand-written `raw-dylib` ANSI imports, a custom i586 target, `-Zbuild-std`, `/SUBSYSTEM:WINDOWS,4.0`, `/Brepro`, an `imports.allow` list and PE and Pentium scans. liminal-installer's Win32 `SETUP.EXE` already has a fixed-size paged window on real controls with `IsDialogMessageA`, a `describe()` text golden per page and `/PLAY` and `/DUMP` for Wine tests.
- **ReactOS's own `welcome.exe` is installed** (`add_cd_file … DESTINATION reactos FOR all`) and is the disc's autorun; its icon is already Afterglow's (REL-30). The new program must not be called `welcome.exe`.

## 1. Name

The planner weighed four names; the owner chose Porchlight (WLC-4) with the repository `afterglow-porchlight` and the binary `AGPORCH.EXE` (WLC-5).

| Candidate | Repo | Binary | Start menu name | Notes |
|---|---|---|---|---|
| Afterglow Welcome | `afterglow-welcome` | `AGWELCOME.EXE` | Welcome to Afterglow | The planner's recommendation: matches `afterglow-savers` and `afterglow-themes`; says what it is |
| **Porchlight** (chosen) | `afterglow-porchlight` | `AGPORCH.EXE` | Welcome to Afterglow | House-word codename (Lintel, Mailslot, Threshold); neutral for remixes, but one more name to learn |
| Afterglow Tour | `afterglow-tour` | `AGTOUR.EXE` | Afterglow tour | "Tour" undersells the shortcuts |
| First Light | `first-light` | `FIRSTLT.EXE` | Welcome to Afterglow | Pretty, but dawn against a dusk brand |

The identifiers below are as chosen.

Recommended identifiers:

- **Decision prefix:** `WLC-n` (sub-decisions `WLC-n.m`). Checked free: no `WLC-` id in any Labs repo, Quill's docs, the owner's decisions file or the Workflow chapters. It survives a product rename.
- **Binary:** `AGPORCH.EXE` in `%SystemRoot%\system32` (the `AGLOGON.SCR` family; no clash with ReactOS's `welcome.exe`).
- **Start menu:** "Welcome to Afterglow" at the top of All Programs, description "Afterglow for ReactOS, an unofficial remaster: what changed and where the settings are".
- **Registry:** per user `HKCU\Software\Liminal HQ\Afterglow Porchlight` (as the savers' `…\Afterglow Screensavers`); machine switch `HKLM\Software\Liminal HQ\Afterglow Porchlight`; `Run` value name `AfterglowPorchlight`.
- **App id:** window class `LiminalHQ.AfterglowPorchlight`; single-instance mutex of the same name (a second start brings the window forward).

## 2. Platform and toolkit

**Lintel is not an option for the guest.** Its `rust-toolchain.toml` targets `x86_64-pc-windows-msvc`, it is std with winit, softbuffer, vello and wgpu, and its SPEC lists Windows 10 1809 and Windows 11. ReactOS 0.4.16 is NT 5.2, i586, without DirectX 12, Vulkan or the modern APIs winit needs. A port would be a different toolkit. Shared with Lintel as data only: the message-catalogue format (`messages/en-CA.toml`, `# translator:` comments, `{name}` tokens) and the colours of `themes/afterglow-classic.json`.

**The program:**

| Area | Choice | Why |
|---|---|---|
| Runtime | `no_std` + `alloc`, `ProcessHeap` allocator, `panic = abort` → `ExitProcess`, entry `start`; copied from `afterglow-savers/platforms/win32/src/{rt,rt_x86}.rs` with a provenance note | Proven on ReactOS; no CRT |
| Target | the savers' `i586-win32.json` (Pentium, x87 on, MMX and SSE off), Rust 1.98.0, `-Zbuild-std=core,alloc,compiler_builtins`, `rust-lld`, `/SUBSYSTEM:WINDOWS,4.0 /FIXED /Brepro /DEBUG:NONE` | Same bytes in any folder; same toolchain the fork's `savers.toml` names |
| Bindings | hand-written `raw-dylib` blocks, **Unicode `…W` functions** (OWNER DECISION 6), policed by an `imports.allow` | NT-only target, and em dashes, ©, é and later fr-CA must survive any code page. The house list rejects `W`; this repo's list allows it |
| Window | one fixed-size window, client 640 × 440 at 96 DPI (fits 800 × 600 with the taskbar), real controls (static, button, checkbox), `WS_EX_CONTROLPARENT`, `IsDialogMessageW` | liminal-installer's paged pattern; the look comes from the visual style |
| Layout | left band 160 px with the art and "Step n of m"; page title; body paragraphs and bullet lines drawn with `DrawTextW` (`DT_WORDBREAK`); up to six action rows ("Open" buttons with a 32 px icon); bottom bar: "Show this at startup", Back, Next, Close | Readable at 800 × 600, nothing scrolls on the AGR pages; a body that overflows gets a scroll bar |
| Fonts | Tahoma 8 pt body (ReactOS ships `tahoma.ttf`, the shell's face), Trebuchet MS bold 14 pt titles (`trebucbd.ttf` ships); `CreateFontW` with `DEFAULT_QUALITY` so the font-smoothing setting (SHELL-52) applies | No bundled fonts |
| DPI | scale every metric by `GetDeviceCaps(LOGPIXELSY) / 96`; images stay 1× and are centred at 120 DPI | ReactOS has no per-monitor DPI; 96 and 120 are the cases |
| Images | built-in art embedded as **QOI** (a lossless format whose decoder is about 120 lines of `no_std` Rust) and drawn with `StretchDIBits`; a remix's own images as 24-bit **BMP** files loaded with `LoadImageW(LR_LOADFROMFILE)` (no decoder) | PNG needs inflate (miniz_oxide, ~30 KB); embedded BMP resources are 3–5× larger than QOI for flat dusk art; the Remix Builder already converts user images to 24-bit BMP (RMX-34) |
| Animation | one 1.5 s glow on the first page's sun (a `SetTimer` at 30 ms, CPU-drawn into the DIB), then still; none when `/noanim` or the machine switch says so | Cheap, and nothing moves while someone reads |
| Launching | `CreateProcessW` on `%SystemRoot%\system32\control.exe` or `rundll32.exe` with the action's arguments; `ShellExecuteExW` only for "open this document" | No shell32 dependency for applets |
| Size budget | code ≤ 96 KiB, whole exe with the AGR pages and art ≤ 640 KiB, checked in CI | afterfetch is 24 KiB and a saver about 150 KiB; the art is most of it |

**Keyboard and accessibility.** ReactOS 0.4.16 has no screen reader, so the feasible bar is: everything works by keyboard (Tab and Shift+Tab, Enter on the focused button, Alt+N and Alt+B mnemonics, Page Down and Page Up between pages, Esc closes), the focus rectangle is always visible, every page sets the window title ("Welcome to Afterglow — Settings tour"), high contrast (`SPI_GETHIGHCONTRAST`) swaps the art band for system colours, and every image has alt text in the data, shown when the file is missing. Real controls mean MSAA names exist for any future reader; this is not tested.

**Wine and QEMU.** `/shot DIR` writes each page as a BMP (`BitBlt` + `GetDIBits`, as liminal-installer's `/SHOT`); `/dump` prints each page's `describe()` text; `/play SCRIPT` presses buttons. Wine gives layout frames on CI (fonts differ, so frames are for review, not gating). QEMU with the fork's live disc proves the applet buttons, which only ReactOS can.

## 3. Content model

**Pages are data.** The repository holds `pages/afterglow/pages.en.toml` and its images; the build compiles them into the program. At start the program looks for `pages.toml` and `pages.<locale>.toml` in its own folder, `%ProgramFiles%\Afterglow\Porchlight\` (WLC-43 replaced the plan's `%SystemRoot%\Afterglow\Porchlight\`); if found and valid it wins, else the embedded pages show. A remixer edits text, never Rust.

**Format: TOML, a strict subset** (tables, arrays of tables, strings including `"""` blocks, integers, booleans), parsed at run time by a small `no_std` parser (about 500 lines), fuzzed on the host against the `toml` crate. The INI alternative (`GetPrivateProfileStringW`, zero code, as ReactOS's `welcome.ini`) cannot hold paragraphs well (OWNER DECISION 7).

```toml
schema = 1
[welcome]
title = "Welcome to Afterglow"          # window title prefix and Start menu name for remixes
product = "Afterglow for ReactOS"
[[page]]
id = "settings"
title = "Make it yours"
image = "settings.bmp"                  # embedded name, or a BMP beside the pages file
alt = "The Display Properties window in the Dusk colours"
body = """
Afterglow sets up colours, sounds and pointers for you. Change any of them here.
- Each button opens the ReactOS setting it names.
"""
[[page.action]]
id = "screensaver"
label = "Screen saver"
icon = "display"                        # an embedded 32 px icon name
run = "control.exe"
args = "desk.cpl,,1"
when = "exists:%SystemRoot%\\system32\\desk.cpl"   # hide the row when false
```

`when` takes `exists:PATH`, `not-exists:PATH` and `live` / `installed`; nothing else, no expressions. Paths expand environment variables. `run` must resolve inside `%SystemRoot%` or the pages file's folder unless the pages file sets `allow_external_run = true` (a remix's own app folder, such as `C:\Quill`).

**Schema file.** `schema/pages.schema.json` (JSON Schema, draft 2020-12) is the contract; a host tool `porchlight-pages check FILE` (std Rust in the same workspace) validates and lints a pages file (unknown keys, missing images, text that will not fit the body box at 640 × 440, actions whose `run` is not allowed). The Remix Builder vendors the schema file pinned by commit and SHA-256 (section 6).

**AGR pages (en-CA) and what each button runs.** Tab indices come from the 0.4.16 sources and are to be verified by frames (section 8).

| Page | Content | Buttons (command) | Verify in 0.4.16 |
|---|---|---|---|
| 1 Welcome | What Afterglow is: an unofficial remaster of ReactOS 0.4.16 by Liminal HQ Labs; not made or endorsed by the ReactOS Project | — | text only |
| 2 What changed | The Dusk look: style, wallpaper, sounds, pointers with shadow, Start orb, cards, boot menu, logon saver (summarized from `AFTERGLOW-CHANGES.txt`) | Read the full list (`notepad.exe %SystemRoot%\AFTERGLOW-CHANGES.txt`) | file exists on installed systems (REL-29) |
| 3 Look and colours | Visual style and colour scheme | Appearance (`control.exe desk.cpl,,2`); Wallpaper (`desk.cpl,,0`); Screen resolution (`desk.cpl,,3`) | `desk.c` reads `_wtoi` of the argument: Desktop 0, Screen Saver 1, Appearance 2, Settings 3 (Themes is commented out). `@Screen Saver` is split at the space by `CommandLineToArgvW`, so indices, not names |
| 4 Screen savers | The five savers and the logon saver | Screen saver (`desk.cpl,,1`) | |
| 5 Pointers, sounds, fonts | Pointer schemes apply at once (SHELL-59), font smoothing (SHELL-52) | Pointers (`rundll32.exe shell32.dll,Control_RunDLL main.cpl,@0,1`); Sounds (`control.exe mmsys.cpl,,1`); Fonts folder (`control.exe fonts`); Font smoothing is under Appearance → Effects (button opens `desk.cpl,,2`) | `main.cpl` applet 0 is Mouse, page 1 Pointers (`mouse.c` `PropPages[]`); the `@0,1` form through `Control_RunDLL` must be checked; `mmsys.c` pages: Volume 0, Sounds 1 |
| 6 Region and Start menu | English (Canada), 24-hour time, ISO dates (SETUP-27/28); taskbar and Start menu | Regional settings (`control.exe intl.cpl`); Taskbar and Start menu (`rundll32.exe shell32.dll,Options_RunDLL 1`) | `Options_RunDLL 1` posts `WM_PROGMAN_OPENSHELLSETTINGS` to the shell window, so it needs Explorer as the shell |
| 7 More | System Properties (`control.exe sysdm.cpl`); afterfetch tip (`cmd.exe /k afterfetch`, `when = exists:…\afterfetch.exe`, absent in the fork today); Quill (`when = exists:C:\Quill\QUILL32.EXE`) | Read Me (`notepad.exe %SystemRoot%\README-AFTERGLOW.txt`); Report a bug (opens the readme's issues line, no browser call) | `sysdm.cpl` opens; credits are Ctrl+double-click |
| 8 Credits | ReactOS Team credit and copyright line, Afterglow additions © 2026 Liminal HQ, licences (`%SystemRoot%\LICENSES` is not installed: point at the disc's `LICENSES\` and the readme) | Licences (`notepad.exe %SystemRoot%\README-AFTERGLOW.txt`) | wording checked against REL-19 to REL-25 |

**Localisation.** English (Canada) first; strings in data only. Page text per locale in `pages.<locale>.toml`; chrome strings (Back, Next, Close, Show this at startup, Step n of m) in `messages/en-CA.toml` in Lintel's format, compiled in. Locale from `GetUserDefaultUILanguage`, falling back to en-CA. fr-CA is the natural second (OWNER DECISION 15). Pseudo-locale `en-XA` (+30 % length) in tests catches overflow.

## 4. Autostart and opting out

**What ReactOS offers** (`base/shell/explorer/startup.cpp`, `syssetup/wizard.c`):

| Mechanism | When it runs | Fit |
|---|---|---|
| HKLM `RunOnce` (and `[GuiRunOnce]` in `unattend.inf`, which syssetup copies into it) | Once per machine, synchronously before the desktop, only for an administrator, deleted after | Wrong: one user only, blocks the desktop; the published disc carries no unattended answers |
| HKCU `RunOnce` | Once per user, asynchronously | Gone after one show; re-showing needs a `Run` value anyway |
| HKLM `Run` | Every logon, every user | The checkbox cannot turn it off per user without admin rights |
| Startup folder | Every logon | Shows as a Startup item users delete by hand; fine but clumsier |
| **HKCU `Run` in the default hive** (recommended) | Every logon of every new user until they untick the box | `registry.inf` feeds `.DEFAULT`, and `SaveDefaultUserHive` makes it the Default User profile, so each new account gets it |

**Recommended behaviour.**

- The value is `HKCU\…\Run` `AfterglowPorchlight = "%SystemRoot%\system32\AGPORCH.EXE" /startup` (`REG_EXPAND_SZ`).
- "Show this at startup" is ticked while the value exists. Unticking deletes the value; ticking writes it back. The value is the single truth; the app also records `HKCU\Software\Liminal HQ\Afterglow Porchlight` `LastPage` so the menu entry reopens where the user left.
- With `/startup` the app first exits silently when the machine switch `HKLM\Software\Liminal HQ\Afterglow Porchlight` `Autostart` is `0`, or when `HKLM\SYSTEM\CurrentControlSet\Control\MiniNT` exists (the live disc, whose shell runs as SYSTEM with `.DEFAULT`, as SHELL-25 notes), or in safe mode.
- Started from the Start menu, the app always shows.

**Start menu shortcut.** `ProgramShortcuts` (CSIDL 2) are created by syssetup in the Default User profile (`SHGetFolderPathAndSubDirW` with token `-1`), so every new user gets it. `shortcuts.inf` is one file with no conditions; syssetup already opens a second, optional `rosapps_shortcuts.inf` and skips it when absent (`install.c:335`). The fork patch does the same for an optional `afterglow_shortcuts.inf` (about 10 lines in `install.c`, SETUP area), which the welcome module installs only when the switch is not `off`.

**Not embedding it — three levels:**

- **(a) Fork build switch.** `set(AFTERGLOW_WELCOME "autostart" CACHE STRING …)` with `autostart`, `menu` (program and shortcut, no `Run` value) and `off` (nothing). The module's `CMakeLists.txt` adds the file, `add_registry_inf(agwelcome_reg.inf)` (only for `autostart`) and the shortcuts INF accordingly; `add_registry_inf` is global, so no ReactOS INF is edited. CI: a `workflow_dispatch` input `welcome` (choice, default `autostart`) passed by `scripts/ci-build.sh` as `-DAFTERGLOW_WELCOME=…`; pull requests always build the default.
- **(b) rl recipes and remixes.** A `[welcome]` table: `enabled = true|false` (false drops the file, the shortcut and the `Run` value from the payload), `autostart = true|false`, `pages = "welcome/pages.toml"` (a folder copied to `%ProgramFiles%\Afterglow\Porchlight\`, beside the program: WLC-43). Pattern defaults: `afterglow` and `dark` on; `minimal`, `retro`, `kiosk` and `quill-style` off (a slim custom environment stays slim). Section 6.
- **(c) Registry switch.** `HKLM\Software\Liminal HQ\Afterglow Porchlight` `Autostart = 0` stops every automatic start on that machine; a remix or an admin sets it with one `.reg` file and the menu entry still works.

## 5. How it gets into the fork

**Recommended: the built file, pinned like `AGLOGON.SCR`** (SHELL-21, SHELL-22), not source in the fork. Source in the fork would bring a second toolchain (Rust nightly features through `RUSTC_BOOTSTRAP`) into the ReactOS build, which `AGENTS.md` forbids.

- `base/applications/afterglow/welcome/AGPORCH.EXE` (committed built file), `CMakeLists.txt` (`add_cd_file … DESTINATION reactos/system32 FOR all` under the switch), `agwelcome_reg.inf` (the `Run` value), `afterglow_shortcuts.inf` (the Start menu line; strings English in every language section, as the Read Me line is). `base/applications/CMakeLists.txt` gains `add_subdirectory(afterglow)`.
- `assets/afterglow/welcome.toml`: `[source]` repo, commit, `tar_sha256`, `script = "scripts/build-exe.sh"`, toolchain; one `[[file]]` with `sha256`, `bytes`, `licence = module_licence = "Apache-2.0 OR MIT"` (the module holds no ReactOS code, as the aglogon module).
- `scripts/check-savers.py` gains `--manifest` and CI runs it on both manifests (smallest change; renaming it `check-programs.py` is a later tidy, OWNER DECISION 11). `docs/savers.md` becomes "Built programs" with a section per program.
- `dll/win32/syssetup/install.c`: open `afterglow_shortcuts.inf` as optional (dated notice, `CHANGES-AFTERGLOW.md` row).
- `README-AFTERGLOW.txt` names the program, its licence, repository and pinned commit (the written offer covers it); `AFTERGLOW-CHANGES.txt` gains a line; `SPEC.md` gains "Welcome program"; decisions in the reserved `SHELL-` block.
- The pin starts at the welcome repo's local commit only after it is pushed; until then the fork package waits (the build script must be reproducible from a public tar).

## 6. Relation to `rl`, the Remix Builder and Quill

Three tools, three jobs, data between them:

| Tool | Where | Job |
|---|---|---|
| `rl` | reactos-liminal (Python) | Engine: builds the AGR disc and applies a remix's delta |
| Remix Builder (`remix` CLI and app) | `remix/` workspace in reactos-liminal (RMX-1), separate from this repo | Authoring: a person picks a pattern and edits a remix folder |
| Afterglow Porchlight | `afterglow-porchlight` (new) | Runs inside the installed OS: explains the disc that `rl` built and the builder shaped |

**The interface is data only.**

- **Pages file and images.** A remix folder gains `welcome/` (`pages.toml`, `pages.<locale>.toml`, `*.bmp`). The builder's Apps screen (S4) gets a "Welcome pages" row: on or off, autostart, "use Afterglow's pages" or "my own pages", with `porchlight-pages check` errors shown. Later, the builder can generate a "What this remix changes" page from `remix explain`; not now.
- **Recipe keys** (an `RMX-` addition to WP-RMX-1's list): `[welcome] enabled, autostart, pages`, resolved by `rl` onto the payload: `[[files]] built:welcome/AGPORCH.EXE`, the `welcome/` folder, the `Programs` shortcut, and a named settings file `guest/reg/welcome-run.reg` (the `Run` value), applied by `AGSETUP.CMD` at the first logon so the `Run` value fires after its restart. In the base recipe the program comes from `[builds.welcome]`, a remote build pinned by commit and tar sum, like the savers.
- **Shared code: none.** The schema is one vendored file, `remix/schema/porchlight-pages.schema.json`, pinned by the welcome repo's commit and SHA-256 with a drift check, validated in the builder with the crates it already has (`toml`, a JSON Schema validator). A shared crate is not worth it now: the welcome side is `no_std` i586 and the builder is std on Lintel, so they would share only the schema's types. Revisit if the builder renders a page preview (then a git-pinned `porchlight-model` crate, std only, from this repo).
- **Quill.** QAGRR keeps its Run key; the `quill-style` pattern turns the welcome app off by default. A Quill remix that wants it ships its own `welcome/pages.toml` ("Meet Quill", the demo letter, Ghostwriter). The browser tip card's shape (title and body) is a subset of a page, so the same text could feed both, but nothing is shared until Quill asks.

**"Evolution of the patching tools", concretely.** `rl` patched the disc and ran a console script at the first logon; the fork moves the patches into the source; the Remix Builder makes deltas without patchers; the welcome app is the part the user sees inside the guest, and it reads what the builder wrote. A later version (not now) can take over `AGSETUP.CMD`'s console window on the rl disc (the old PLAN section 7 option 2: progress of first-logon actions and a restart button).

**Not now:** a first-logon action runner, a theme or scheme picker (Display Properties does it), any network access or update check, a page editor GUI, a host-side page renderer for the builder, Win9x support, other languages than en-CA.

## 7. Art

- **Hero banner.** 1200 × 320, SMIL only, `data-loop` 8, `.motion`/`.static` pairs, light and dark, checked by `check-banner.sh` and `banner-fit`. Scene: a desk-lamp-lit window opening onto the Dusk horizon, with a small window frame unfolding page by page. Own palette, "lamplight": ink `#0b1a26`, deep teal `#12333f`, lamp amber `#ffc46b`, ember `#e8743b`, cream `#fff3de` (Afterglow's cream, so it reads as family). Frames go to `~/Documents/Liminal HQ/Afterglow/Repo hero banners/afterglow-porchlight/`.
- **In-app, existing at the art pin** (`afterglow-themes` `desktop/` at `09de123a`): the Dusk wallpaper render (crops for the side band), the theme preview (`desktop/appearance`), Start previews (`desktop/icons/panels/start-preview.svg`), and the icon set's `display`, `desktop`, `mouse`, `sound`, `fonts`, `regional`, `keyboard`, `startmenu`, `controlpanel` icons for the action rows; the five scheme wallpapers for a "colours" strip.
- **To draw:** the app icon (16, 32, 48 px, a sun over an open door), the 160 × 440 side band for each page (eight, from the wallpaper plus a page glyph), and a 48 px header mark. App-only art lives in the welcome repo's `art/` with its renderer (as `afterglow-savers/art/`); reused Afterglow renders are copied at a pinned afterglow-themes commit with a provenance file. Art the owner should see goes in `~/Documents/Liminal HQ/Afterglow/Welcome app/`.

## 8. Work packages, tests, CI and risks

**Packages** (builder-hours are estimates):

| Package | Finish line | Owns | Hours |
|---|---|---|---|
| WP-WLC-0 Repo | Local repo from labs-template per the checklist below; `WLC-` registry; CI with the template jobs | everything initial | 2 |
| WP-WLC-1 Runtime | `platforms/win32` workspace: target, rt, `sys.rs` (W imports), `build.rs` resource writer (icon, version), `imports.allow`, PE and Pentium scans, reproducible build script `scripts/build-exe.sh OUT` | `platforms/win32/` | 6 |
| WP-WLC-2 Content model | `crates/porchlight-model` (`no_std`): TOML subset parser, page types, `when`, `describe()`; `schema/pages.schema.json`; `crates/porchlight-pages` host tool (`check`, `--json`); fuzz against `toml` | `crates/`, `schema/` | 7 |
| WP-WLC-3 Window and pages | the paged window, layout, fonts, DPI, keyboard, high contrast, `/dump`, `/shot`, `/play` | `platforms/win32/src/ui*` | 9 |
| WP-WLC-4 Images | QOI decoder, BMP file load, build-time PNG → QOI embedding, alt text fallback | `crates/porchlight-image`, `build.rs` | 4 |
| WP-WLC-5 Actions and autostart | `CreateProcessW` actions, `Run` value toggle, machine switch, MiniNT and safe-mode checks, single instance | `platforms/win32/src/{actions,startup}.rs` | 4 |
| WP-WLC-6 AGR pages and art | eight en-CA pages, icons, side bands, app icon; owner looks at contact sheets | `pages/afterglow/`, `art/` | 7 |
| WP-WLC-7 Tests and CI | host tests, `describe()` goldens, size budget, repro, Wine smoke frames as artefacts | `.github/`, `tests/`, `scripts/` | 5 |
| WP-WLC-8 Hero | the lamplight banner | `assets/hero.svg` | 2 |
| WP-SHELL-WELCOME (fork) | section 5: module, `welcome.toml`, check, CMake switch, reg and shortcuts INFs, syssetup optional INF, CI input, SPEC, decisions, disc readme, QEMU frames | fork files listed in section 5 | 7 |
| WP-RL-WELCOME (reactos-liminal) | `[builds.welcome]`, `welcome-run.reg`, the `[welcome]` table in `recipe.py`, shortcut in Programs | `recipe.py`, `recipes/afterglow.toml`, `guest/reg/` | 4 |
| WP-RMX-WLC (Remix Builder) | vendored schema with drift check, `welcome` keys in `remix-model`, pattern defaults, the S4 row | `remix/` | 3 |

Order: WLC-0 → (WLC-1, WLC-2, WLC-8 in parallel) → WLC-3 and WLC-4 → WLC-5 → WLC-6 and WLC-7 → push (owner) → WP-SHELL-WELCOME and WP-RL-WELCOME → WP-RMX-WLC after WP-RMX-1. About 60 hours in all.

**Tests and CI (welcome repo).** `cargo test` on the host for the parser, `when`, layout maths and the QOI decoder; `porchlight-pages check` on every pages file; `describe()` text goldens per page (update with `WLC_UPDATE_GOLDEN=1`); `en-XA` overflow test; the i586 build with size budgets, import allowlist, PE and Pentium scans; a three-folder repro check; Wine on Xvfb runs `/shot` and uploads frames (artefacts, not gates). Plus the template's markdown, headers and banner jobs.

**Verification (fork).** `qemu-shots.py` on the fork's live disc: open Run (`--keys` with `meta+r`), type `AGPORCH`, frame each page, then Tab to each Open button and frame the applet that opens, checking its title and tab. An installed-system run (first logon shows the app, unticking survives a logoff, a new user gets it) needs an install harness the fork does not have yet; reactos-liminal's `rl` test boot or VirtualBox covers it. Evidence goes to `~/Documents/Liminal HQ/Afterglow/Welcome app/` with what each frame shows and does not verify.

**Risks.**

- `main.cpl,@0,1` through `Control_RunDLL` may not pick the Pointers page; fallback `control.exe mouse` (Buttons page) and say "Pointers tab".
- `Options_RunDLL 1` needs Explorer as the shell; harmless no-op otherwise.
- HKCU `Run` from `registry.inf` lands in `.DEFAULT` and the live disc; the MiniNT check must hold or the live disc shows the app at every boot.
- The `no_std` TOML subset may reject valid TOML a remixer writes; the checker's message must say which line and why.
- The fork pin needs a public repository; until the owner pushes, the fork package cannot start.
- The rl disc applies `welcome-run.reg` at the first logon only for the first user; other users rely on the Default User copy, which the rl path does not write (to be checked).

## OWNER DECISIONS

Defaults taken; each is a one-line swap.

1. Name | `afterglow-porchlight`, "Afterglow Porchlight", Start menu "Welcome to Afterglow" | `init-project.sh` arguments, `pages.en.toml` `[welcome] title`
2. Prefix | `WLC-` in the new repo; fork rows in a `SHELL-` block | Workflow chapter 02 table, the repo's `docs/ids`
3. Binary | `AGPORCH.EXE` in `system32` | `build.rs` output name, the module `CMakeLists.txt`
4. Autostart | HKCU `Run` from the default hive, every logon until unticked | `agwelcome_reg.inf`; swap to HKCU `RunOnce` for "first logon only"
5. Live disc | no autostart (MiniNT check), no live shortcut | `startup.rs`; `add_livecd_shortcut` in the module
6. Imports | Unicode `W`, NT only, no Win9x | `imports.allow`, `sys.rs`
7. Pages format | TOML subset parsed at run time | `porchlight-model`; INI via `GetPrivateProfileStringW` is the swap
8. Images | QOI embedded, BMP for a remix's files | `porchlight-image`, `build.rs`
9. Fork switch default | `AFTERGLOW_WELCOME=autostart` | the module's `CACHE STRING`
10. Fork delivery | built file pinned by commit (savers pattern), not source | `assets/afterglow/welcome.toml`
11. Check script | `check-savers.py --manifest`, rename later | `scripts/check-savers.py`
12. Shared code with the builder | vendored schema file only, no crate | `remix/schema/porchlight-pages.schema.json`
13. Pattern defaults | `afterglow`, `dark` on; `minimal`, `retro`, `kiosk`, `quill-style` off | `remix/patterns/*.toml` `[welcome]`
14. Animation | one 1.5 s glow on page 1 | `ui.rs` constant
15. Languages | en-CA only in v1, fr-CA next | `pages/afterglow/`
16. Art home | app art in the welcome repo `art/`, reused Afterglow renders pinned | `art/PROVENANCE.md`
17. Hero palette | "lamplight" (ink, teal, amber, ember, cream) | `assets/hero.svg` `<style>`
18. Earlier calls superseded | the fork PLAN's OWNER DECISION 8 (`tools/agwelcome` in reactos-liminal) is replaced by the new repo; its decision 7 (no theme picker in v1) stands | this file

## Builder checklist: create the local repo (do not push)

Run only after the owner picks the name (OWNER DECISION 1). Replace `afterglow-porchlight` if another name is chosen.

1. `mkdir ~/source/liminal-hq-labs/afterglow-porchlight` and `git -C ~/source/liminal-hq-labs/afterglow-porchlight init -b main`.
2. `git -C ~/source/liminal-hq-labs/labs-template archive HEAD | tar -x -C ~/source/liminal-hq-labs/afterglow-porchlight`, then commit the import with explicit paths (`chore: import labs-template`), naming the template commit in the body.
3. `git checkout -b chore/init-project`; `scripts/init-project.sh --title "Afterglow Porchlight" afterglow-porchlight "A small welcome program for Afterglow for ReactOS: what changed and where the settings are"`; review the diff; delete `scripts/init-project.sh`.
4. Decisions: rename template rows `D1`–`D3` to `WLC-1`–`WLC-3`; add the prefix table (`WLC` only) and the numbering section copied from the fork's `docs/decisions.md`; copy the fork's `scripts/check-ids.py`, `scripts/next-id.sh` and their tests, drop the closed `AF-` rule, set the prefix list to `WLC`; reserve `WLC-4` onwards in blocks per package (`scripts/next-id.sh WLC 6 runtime` and so on) and write `docs/ids/*.toml`.
5. Rust: keep `rustfmt.toml`, add `rust-toolchain.toml` (1.98.0, `rust-src`, `llvm-tools`), a root workspace (`crates/porchlight-model`, `crates/porchlight-image`, `crates/porchlight-pages`) and `platforms/win32/` as its own workspace with the savers' target JSON and `.cargo/config.toml`, each copied file with a provenance line naming the savers commit.
6. `SPEC.md`: purpose, the pages schema, command-line switches (`/startup`, `/shot`, `/dump`, `/play`, `/noanim`), registry keys, budgets. `AGENTS.md` and `CLAUDE.md`: Canadian English, Conventional Commits with scopes `win32`, `model`, `pages`, `art`, `ci`; the local checks list.
7. Hero: keep the template flask as the placeholder with the new title; WP-WLC-8 replaces it.
8. CI: uncomment the Rust jobs in `.github/workflows/ci.yml`; add `win32-i586`, `repro` and `pages` jobs as stubs that pass until their packages land.
9. Run `bash scripts/check-headers.sh`, `bash scripts/check-banner.sh --shots /tmp/wlc-shots`, markdownlint, shellcheck and actionlint; commit with explicit paths; merge `chore/init-project` into `main` with `--no-ff`; delete the branch.
10. Stop. GitHub creation, labels, topics and settings (`docs/new-project.md` steps 1 and 3–6) wait for the owner's go; then add `WLC` to Workflow chapter 02's prefix table and the repo to chapter 09.
