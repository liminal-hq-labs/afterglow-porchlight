# Afterglow Porchlight

<p align="center"><img src="assets/hero.svg" alt="Afterglow Porchlight — A small welcome program for Afterglow for ReactOS: what changed and where the settings are" width="100%"></p>

<p align="center">
  <a href="https://github.com/liminal-hq-labs/afterglow-porchlight/actions/workflows/ci.yml"><img src="https://github.com/liminal-hq-labs/afterglow-porchlight/actions/workflows/ci.yml/badge.svg" alt="CI status"></a>
  <img src="https://img.shields.io/badge/status-experimental-a3e635" alt="Status: experimental">
  <img src="https://img.shields.io/badge/licence-Apache--2.0%20OR%20MIT-3fb950" alt="Licence: Apache-2.0 OR MIT">
</p>

A small welcome program for Afterglow for ReactOS: what changed and where the settings are.

Porchlight opens a short, paged "Welcome to Afterglow" tour at the first logon and from the Start menu. Each page says what changed and has buttons that open the ReactOS setting it describes. The pages are plain text in a TOML file, so a remix of the disc can change the words, or turn the tour off, without touching the program.

> **Status:** experimental, local only for now. The page model, the pages schema, the `porchlight-pages` checker and a first-light `AGPORCH.EXE` window that reads the embedded tour work. The paged window, the buttons, the images and the autostart do not exist yet, and nothing has run on ReactOS itself, only under Wine. There are no releases.

## What it's for

- Someone installs Afterglow for ReactOS and wants to know what changed and where to find the colours, sounds and pointers.
- A remixer builds their own disc and wants its own welcome pages, in their own words, with buttons for their own programs.
- An administrator wants no tour at all, or wants it to start only from the Start menu.

## Install and run

There is nothing to install yet. From a checkout, with the Rust toolchain in `rust-toolchain.toml`:

```sh
# check a pages file, or print each page as plain text
cargo run -p porchlight-pages -- check pages/afterglow/pages.en-CA.toml
cargo run -p porchlight-pages -- describe pages/afterglow/pages.en-CA.toml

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

## Licence

Licensed under either of the [Apache License, Version 2.0](LICENSE-APACHE) or the [MIT licence](LICENSE-MIT), at your option.
