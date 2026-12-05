# AGENTS.md

## Table of contents

- [Project status](#project-status)
- [Spelling and writing](#spelling-and-writing)
- [Markdown formatting](#markdown-formatting)
- [Authoring voice](#authoring-voice)
- [Commit messages](#commit-messages)
- [Pull requests](#pull-requests)
- [Git workflow](#git-workflow)
- [Local tooling](#local-tooling)
- [Licence headers](#licence-headers)
- [Architecture rules](#architecture-rules)
- [Testing](#testing)
- [Documentation](#documentation)
- [Repository layout](#repository-layout)

## Project status

Afterglow Porchlight is a [Liminal HQ Labs](https://github.com/liminal-hq-labs) experiment: a small welcome program for Afterglow for ReactOS: what changed and where the settings are. It is **experimental**, so interfaces, file formats and behaviour may change between any two commits. `SPEC.md` is the source of truth for behaviour, and `docs/decisions.md` records why (`WLC-n`). The [Labs charter](https://github.com/liminal-hq-labs/.github/blob/main/docs/labs-charter.md) covers what that status means and how a project graduates.

## Spelling and writing

**REQUIREMENT:** Use **Canadian English** in UI strings, comments, commit messages, pull request text and documentation: `colour`, `centre`, `behaviour`, `cancelled`, `licence` (noun) and `license` (verb), and `-ize` endings such as `customize`. Keep American spellings where an API, crate, CSS property or protocol requires them (`color`, `background-color`).

- Use a real em dash (`—`) in prose, never `--`. A command-line flag such as `--check` is not prose.
- Sentence case in the UI and in headings. Title Case for window titles.
- Write tight. No padding, no restating the heading.

## Markdown formatting

**REQUIREMENT:** Do not hard-wrap markdown prose. Write each paragraph or bullet as one line and let the renderer reflow it. This applies to `README.md`, `SPEC.md`, `docs/` and pull request descriptions. Commit message bodies are the one exception: hard-wrap them at roughly 72 characters. Code comments wrap normally.

## Authoring voice

**REQUIREMENT:** Ship the result, not how it was arrived at. Write comments, identifiers, docs and pull request text as the author of the artifact, for the person who meets it later.

- No "this PR", reviewer names or commit hashes in comments or docs. State the fact or the reasoning directly.
- When a comment has been edited more than once, rewrite it as one clean explanation.
- Commit messages and a pull request's `## Test plan` are the exceptions: they are the right place to record why a change happened and how it was checked.

## Commit messages

**Format:** Conventional Commits (`feat`, `fix`, `docs`, `test`, `ci`, `build`, `chore`, `refactor`, `perf`, `style`), with a scope that names the area: `model`, `pages`, `win32`, `art`, `ids`, `ci`, `docs`.

- The body explains what and why, not how. Use markdown with **bold labels** and no headings. Hard-wrap.
- Backtick every code-level reference (identifiers, paths, config keys, flags, crate names). User-facing strings use quotes.
- End with a `Co-Authored-By:` trailer for the model that wrote the change.
- Write the message to a file with a single-quoted heredoc and commit with `git commit -F <file>`, so backticks and `$()` are not expanded. Check the result with `git log -1 --pretty=fuller`.

## Pull requests

- **Title:** capitalized, imperative, about 70 characters, no Conventional Commit prefix, outcome-focused.
- **Body:** `## Summary` with flat bullets that open with a **bold lead-in**, then `## Test plan` with `- [x]` or `- [ ]` items naming the commands run. Finish with what was not verified.
- **Labels:** one of `enhancement`, `bug`, `documentation`, `testing`, `ci`, `build`, `chore`, plus scope labels where useful.
- Fix a bug with a test that fails before the fix, and state exactly what was and was not run.

## Git workflow

- `main` is the default branch. Work on topic branches (`feat/`, `fix/issue-<n>-…`, `docs/`, `chore/`, `ci/`, `build/`). Never commit to `main`.
- **Merge commits only.** No squash and no rebase merges. Branches are deleted on merge.
- **Never** push, tag, publish or dispatch workflows unless asked.
- **Never** run `git add -A` or `git commit -a`, because checkouts may be shared. Stage explicit paths.
- Prefer the `gh` CLI for GitHub work.
- Planning files such as `PLAN.md` stay out of git.

## Local tooling

- **Editor settings:** `.editorconfig` is authoritative: tabs everywhere except YAML, which uses spaces.
- **Rust**, if the project uses it, is formatted with rustfmt using hard tabs (`rustfmt.toml`). Strictness comes from CI: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings` and the test suite.
- **Shared CI images** come from [`liminal-hq/.github`](https://github.com/liminal-hq/.github) (`ci-rust`, `ci-web`, `tauri-ci-desktop` and others). Pick the leanest tier that fits and pin it by digest. A project image belongs here only when no shared tier covers it.
- **`CI result`** is the one check the ruleset on `main` requires. It needs every gating job in `.github/workflows/ci.yml`, and `scripts/ci-gate.py` fails it on anything but success; a new job joins its `needs` list (a test checks). The Wine job reports without gating.
- **Dependabot** is off. Add `.github/dependabot.yml` only when the project opts in (see `docs/new-project.md`).

- **Toolchain:** Rust 1.98.0, pinned in `rust-toolchain.toml` with `rust-src` for the Win32 build. The host crates are one workspace; `platforms/win32` is its own, with the custom `i586-win32` target and `-Zbuild-std` (`RUSTC_BOOTSTRAP=1` lets the pinned stable toolchain take the unstable flags, as in `afterglow-savers`).
- **Build output:** set `CARGO_TARGET_DIR` to a folder on a big disk when the home disk is short on room. The checks work from any folder.
- **Win32 program:** `bash platforms/win32/build.sh` builds `platforms/win32/dist/AGPORCH.EXE`, `bash platforms/win32/check.sh` checks its structure, imports, Pentium code and size, `bash scripts/repro-win32.sh` builds it in three folders and compares the bytes, `bash scripts/smoke-wine.sh` runs `/selftest` under Wine, `bash scripts/test-wine.sh` drives the buttons, the registry and the start-up switches under Wine and `bash scripts/shots-wine.sh OUT_DIR` takes a frame of every page (all in throwaway prefixes, never your own; `xdotool` is not needed).

## Licence headers

Every source, script, YAML, TOML and SVG file starts with a one-line summary, a blank comment line and the copyright block:

```rust
// One-line summary of the file.
//
// (c) Copyright 2026 Liminal HQ, Scott Morris
// SPDX-License-Identifier: Apache-2.0 OR MIT
```

Use `#` comments for shell, YAML, TOML and Dockerfiles, and an XML comment for SVG and `.ui` files. Markdown, JSON and lockfiles don't need one. `scripts/check-headers.sh` enforces it. The project is licensed `Apache-2.0 OR MIT`.

## Architecture rules

- **Pages are data.** Words, pages and buttons live in a pages file, never in Rust. The schema (`schema/pages.schema.json`) and `porchlight-model` change together, and a test keeps them equal.
- **Windows NT only, Unicode only.** Win32 calls are `…W` entry points imported by name and listed in `platforms/win32/imports.allow`; no Windows 9x, no C runtime, no network.
- **No writable data in the program.** `/MERGE:.data=.rdata` makes statics read-only, so state lives on the heap and in window data.
- **Settings go through `porchlight-settings`.** The program never reads or writes the registry for a setting itself (WLC-37); a new setting is a new `Key` with its type, scope and default, a registry name and a test.
- **Shared with other tools as data only.** The Remix Builder and Lintel get the schema file, not a crate (WLC-10).

- **SPEC first.** A change to behaviour, interfaces, settings or defaults updates `SPEC.md` in the same change.

## Testing

- `bash scripts/check-headers.sh` — SPDX headers
- `bash scripts/check-banner.sh` — hero banner rules and text fit (needs `xmllint`, `rsvg-convert`, `python3` and Chromium; `--shots DIR` writes frames to look at)
- `python3 scripts/check-ids.py` and `python3 -m unittest discover -s scripts/tests` — decision ids, the `CI result` gate and their tests
- `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings` and `cargo test --workspace --locked` — the host crates (a test needs network once, to fetch the `toml` and `serde_json` crates)
- `python3 art/render_icons.py --check` — the icon masters, `agporch.ico` and `art/SUMS` (needs `rsvg-convert` and Pillow; `python3 art/render_icons.py` writes them again, and `--options DIR` writes the three options' icons)
- `bash platforms/win32/build.sh clippy`, `bash platforms/win32/build.sh`, `bash platforms/win32/check.sh`, `bash scripts/repro-win32.sh`, `bash scripts/smoke-wine.sh` and `bash scripts/test-wine.sh` — the ReactOS program
- `docker run --rm -v "$PWD:/workdir" davidanson/markdownlint-cli2:v0.17.2 "**/*.md"` — markdown
- `docker run --rm -v "$PWD:/mnt" -w /mnt koalaman/shellcheck:v0.10.0 --severity=warning scripts/*.sh platforms/win32/*.sh platforms/win32/tools/*.sh` — shell scripts
- `docker run --rm -v "$PWD:/repo" -w /repo rhysd/actionlint` — workflows

State exactly what was and was not run when reporting results.

## Documentation

- Update `SPEC.md` when behaviour changes, and add or amend a `docs/decisions.md` entry when a decision is made. A change that alters behaviour without touching the doc that describes it is incomplete.
- `README.md` is for people who want to use or understand the project: short, scannable, no padding. Keep architecture and history out of it, and keep the `> **Status:**` line honest.
- `CLAUDE.md` is a summary of this file. Keep them in sync.

## Repository layout

```text
README.md SPEC.md AGENTS.md CLAUDE.md LICENSE-APACHE LICENSE-MIT
.editorconfig .gitattributes .markdownlint.jsonc .gitignore rustfmt.toml rust-toolchain.toml Cargo.toml
assets/        hero banner
crates/        porchlight-model (no_std page model), porchlight-settings (the settings backend) and porchlight-pages (the host checker)
pages/         the tours: afterglow/pages.en.toml
schema/        pages.schema.json, the pages file contract
art/           the icon: masters and renderer (`gen_icons.py`, `render_icons.py`), the golden `SUMS`, `contact_sheet.py` for review
platforms/     win32: the ReactOS program, its own workspace, target, linker settings, build and check scripts
docs/          decisions, ids (the decision-id registry), progress (the phase log), plan, settings and project notes
scripts/       header check, banner check, decision-id check and next-id.sh, the `CI result` gate (`ci-gate.py`), repro and Wine smoke scripts
.github/       CI workflow, issue and pull request templates, release notes configuration
```
