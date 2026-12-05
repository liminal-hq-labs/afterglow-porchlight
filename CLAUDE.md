# CLAUDE.md

A summary of [AGENTS.md](AGENTS.md), which is canonical. Keep the two in sync.

## What this is

Afterglow Porchlight is a Liminal HQ Labs experiment: a small welcome program for Afterglow for ReactOS: what changed and where the settings are. Experimental, so anything may change. Behaviour lives in `SPEC.md`, decisions in `docs/decisions.md` (`WLC-n`; reserve blocks with `scripts/next-id.sh PREFIX COUNT OWNER`).

## Rules to remember

- **Canadian English.** Real em dashes. Sentence case. No hard-wrapped markdown prose. Ship the result, not the journey: no "this PR" or reviewer names in code or docs.
- **Conventional Commits.** Body in markdown with bold labels and no headings, hard-wrapped, written to a file and committed with `git commit -F`. End with a `Co-Authored-By` trailer.
- **Git.** Topic branches, merge commits only, branches deleted on merge. Never push, tag, publish or dispatch workflows unless asked. Never `git add -A` or `git commit -a`. `PLAN.md` stays out of git.
- **Formatting.** Tabs everywhere except YAML. Rust uses rustfmt with hard tabs (`rustfmt.toml`).
- **Headers.** SPDX header on every source, script, YAML, TOML and SVG file: summary line, blank, "(c) Copyright 2026 Liminal HQ, Scott Morris", `SPDX-License-Identifier: Apache-2.0 OR MIT`.
- **CI.** One job per check; `CI result` is the one required check and needs every gating job (`scripts/ci-gate.py`). Runs on pull requests to `main`, pushes to `main` and manual dispatch; no schedule. Shared images come from `liminal-hq/.github`. Dependabot is off unless the project opts in.
- **Architecture.** Pages are data, never Rust. NT-only, Unicode-only Win32, no C runtime, no network, no writable data in the program. The Remix Builder gets the schema file, not a crate.
- **Disk.** Set `CARGO_TARGET_DIR` to a folder on a big disk; never your own Wine prefix.
- **Docs.** Update `SPEC.md` and `docs/decisions.md` in the same change as the behaviour.

## Commands

```sh
bash scripts/check-headers.sh
bash scripts/check-banner.sh     # add --shots /tmp/shots for review frames
python3 scripts/check-ids.py && python3 -m unittest discover -s scripts/tests
cargo fmt --all -- --check && cargo clippy --workspace --all-targets --locked -- -D warnings && cargo test --workspace --locked
python3 art/render_icons.py --check   # the icon (needs rsvg-convert and Pillow)
bash platforms/win32/build.sh && bash platforms/win32/check.sh   # the ReactOS program
bash scripts/test-wine.sh        # drives it under Wine: buttons, registry, start-up switches
docker run --rm -v "$PWD:/workdir" davidanson/markdownlint-cli2:v0.17.2 "**/*.md"
```
