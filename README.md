# Afterglow Porchlight

<p align="center"><img src="assets/hero.svg" alt="Afterglow Porchlight — the Afterglow welcome tour: a lantern hanging at dusk. An unofficial companion to Afterglow for ReactOS, not endorsed by the ReactOS project" width="100%"></p>

<p align="center">
  <a href="https://github.com/liminal-hq-labs/afterglow-porchlight/actions/workflows/ci.yml"><img src="https://github.com/liminal-hq-labs/afterglow-porchlight/actions/workflows/ci.yml/badge.svg" alt="CI status"></a>
  <img src="https://img.shields.io/badge/status-experimental-a3e635" alt="Status: experimental">
  <img src="https://img.shields.io/badge/licence-Apache--2.0%20OR%20MIT-3fb950" alt="Licence: Apache-2.0 OR MIT">
</p>

A small welcome program for Afterglow for ReactOS: what changed and where the settings are.

Porchlight opens a short, paged "Welcome to Afterglow" tour at the first logon and from the Start menu. Each page says what changed and has buttons that open the ReactOS setting it describes. The pages are plain text in a TOML file, so a remix of the disc can change the words, or turn the tour off, without touching the program.

> **Status:** experimental. The paged window, the buttons that open settings, the language list, the settings file, the colour and pointer choosers and the list of changes work under Wine; nothing has been run on ReactOS itself yet, and there are no releases. Unofficial: Afterglow for ReactOS is a remaster by Liminal HQ Labs and is not endorsed by the ReactOS project.

## What it's for

- Someone installs Afterglow for ReactOS and wants to know what changed and where to find the colours, sounds and pointers.
- A remixer builds their own disc and wants its own welcome pages, in their own words, with buttons for their own programs.
- An administrator wants no tour at all, or wants it to start only from the Start menu.

## Install and run

There is nothing to install yet. From a checkout, with the Rust toolchain in `rust-toolchain.toml`:

```sh
# check a pages file, or print each page as plain text
cargo run -p porchlight-pages -- check pages/afterglow/pages.en.toml
cargo run -p porchlight-pages -- describe pages/afterglow/pages.en.toml

# build AGPORCH.EXE for ReactOS, check it, and run it under Wine
bash platforms/win32/build.sh
bash platforms/win32/check.sh
bash scripts/smoke-wine.sh
```

Set `CARGO_TARGET_DIR` to keep build output outside the checkout.

## Documentation

- [SPEC.md](SPEC.md) — behaviour and interfaces
- [docs/decisions.md](docs/decisions.md) — decisions and why (`WLC-n`)
- [docs/plan.md](docs/plan.md) — the plan, work packages and risks
- [schema/pages.schema.json](schema/pages.schema.json) — the pages file contract
- [AGENTS.md](AGENTS.md) — contributor and agent rules

## Contributing

Issues and pull requests are welcome. The house rules are in [AGENTS.md](AGENTS.md); run the checks it lists before opening a pull request.

## Part of Liminal HQ Labs

Afterglow Porchlight is a [Liminal HQ Labs](https://github.com/liminal-hq-labs) experiment. Experiments from Liminal HQ — early, rough and open. If it proves itself, it [graduates](https://github.com/liminal-hq-labs/.github/blob/main/docs/labs-charter.md#graduation) to [Liminal HQ](https://github.com/liminal-hq).

## Credits and notices

- **Afterglow for ReactOS** is an unofficial remaster of [ReactOS](https://reactos.org). Porchlight is written for it, is not part of ReactOS, holds no ReactOS code and uses no ReactOS logo. ReactOS is a trademark of its owners; this project is not endorsed by the ReactOS project.
- **Code reused from Liminal HQ projects** (`afterglow-savers`, `afterfetch`, Quill and the Liminal Installer, all `Apache-2.0 OR MIT`) is listed in [platforms/win32/PROVENANCE.md](platforms/win32/PROVENANCE.md).
- **Art:** the lantern icon (`art/`), the hero banner and the left band's landscape are drawn for this project. The ten palette previews in `pages/afterglow/images/` are rendered from the Afterglow themes repository, and the three pointer previews are drawn from the Afterglow pointer files of Afterglow for ReactOS (see [pages/afterglow/images/README.md](pages/afterglow/images/README.md)). All of it is under the licence below.
- **No bundled fonts and no third-party binaries.** The program uses the fonts the system has, and the Rust crates in `Cargo.lock` keep their own licences.

## Licence

Licensed under either of the [Apache License, Version 2.0](LICENSE-APACHE) or the [MIT licence](LICENSE-MIT), at your option.
