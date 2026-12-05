# Progress

A phase log, newest first. Each entry says what is done and what is next, so a fresh agent can resume from this file.

## 2026-12-04 — published, with the house files, banner and CI gate

### Done

- **Published** as the public repository `liminal-hq-labs/afterglow-porchlight` with the Labs settings: merge commits only, branches deleted on merge, a ruleset on `main` requiring `CI result`, secret scanning with push protection, Dependabot off, the Labs label set and topics (WLC-55).
- **Hero banner** redrawn as the icon's hanging lantern at dusk in its own violet and gold palette, checked by `scripts/check-banner.sh` (WLC-56).
- **CI** gained the `Shell scripts` and `Workflows` jobs and the `CI result` gate, `scripts/ci-gate.py` with its tests (WLC-57).
- **Notices:** the README lists the credits for ReactOS, the reused Liminal HQ code and the bundled art (WLC-58).

### Not verified

- Anything on ReactOS itself: the program has run only under Wine.
- The fork has not pinned `AGPORCH.EXE` yet, so the autostart, the Start menu entry and the `AFTERGLOW_PORCHLIGHT` switch are specified and not built.
- No social preview image: GitHub has no API to set one.

### Next

- The fork's package that pins a built `AGPORCH.EXE` from this repository, as it does for `AGLOGON.SCR`.
- A run on the live disc and an installed system in QEMU, with frames of each page.
- A first release, when the owner asks for one.

## 2026-12-04 — from the first window to the choosers

### Done

Built and merged locally, in order (decision ids in parentheses):

- **Model and checker:** the page model, the pages schema and `porchlight-pages` (WLC-13 to WLC-18).
- **Program:** the no-C-runtime `AGPORCH.EXE`, a window that reads the embedded tour, then the paged window, the action buttons and the start-up box (WLC-19 to WLC-29).
- **Content:** language files and the chooser, the left band drawn in code, the lantern icon in four options with option 1 chosen (WLC-30 to WLC-36).
- **Settings:** the `porchlight-settings` backend, the file and registry layers, the folder in Program Files (WLC-37 to WLC-45).
- **Accessibility:** high-contrast drawing and the written tab order (WLC-46, WLC-47).
- **Choosers:** the palette and pointer choosers, the messages table and the in-window list of changes (WLC-48 to WLC-54).

### Not verified

Nothing has run on ReactOS; the Wine scripts drive the window, the buttons, the registry and the start-up switches in throwaway prefixes.

### Next

Publishing, then the fork's package.
