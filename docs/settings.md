# Settings

How Porchlight keeps what a person chooses, and why. The decisions are WLC-37 to WLC-42 in [decisions.md](decisions.md); the code is the `porchlight-settings` crate.

## What the survey found

- **Tauri** resolves an app's config folder as the operating system's config base plus the bundle identifier: on Linux `$XDG_CONFIG_HOME` when it is an absolute path, else `~/.config`; on Windows `%APPDATA%` (Roaming AppData); on macOS `~/Library/Application Support`. Its official store plugin keeps a JSON file with `get`, `set`, `defaults` and a change event, but it writes the file in place and has no version.
- **The Liminal HQ apps** each keep a settings file in that folder: Planboard writes `settings.json` atomically (a temporary file, then a rename); Folio's is the best pattern, a `{version, body}` document with a previous copy and a set-aside of a bad or newer file; Liminal Installer's Studio has a version field. The tauri-plugins-workspace has no config plugin or path helper. On the no-C-runtime Win32 side, `afterglow-savers` keeps its settings in `HKCU\Software\Liminal HQ\Afterglow Screensavers\<name>`.
- **ReactOS 0.4.16** has the registry (`HKCU`, `HKLM`) and `SHGetFolderPathW` with `CSIDL_APPDATA`, but not `SHGetKnownFolderPath` (which the `dirs` crate uses), and no `%APPDATA%` variable that was found. The Windows profile's `Application Data` folder exists. How the live disc lays out a profile was not checked.

The source for each claim is in the survey notes kept with the project's evidence; the paths there are the Tauri crates in `~/.cargo/registry` and the Liminal repositories.

## The design

- **Keys.** `Key` lists every setting: `language` (the tag of the chosen language file, empty to follow the system), `last_page`, `show_at_startup`, `autostart_machine` (a machine policy, true unless an administrator or a remix turns every automatic start off) and `version`. A key that is not on the list is not a setting. No secrets, no telemetry.
- **One trait.** `Backend` reads and writes one key. Typed access, defaults, scopes and change events are in `Settings`, over any backend. The program uses `Settings` only.
- **Backends.**
  - `RegistryBackend` for ReactOS and Windows, over a small `Registry` trait (a fake in memory on the host, the real one in the program). It keeps the value names the program has always used, so nothing installed breaks: `HKCU\Software\Liminal HQ\Afterglow Porchlight` `Language` and `LastPage`, the per-user `Run` value `AfterglowPorchlight` for `show_at_startup` (present means true), `HKLM\Software\Liminal HQ\Afterglow Porchlight` `Autostart` for `autostart_machine` (0 means false), and the new `SettingsVersion`.
  - `StoreBackend`, a TOML file over a two-method file trait (`TextFiles`), which the ReactOS program and the host share. The host's `FileBackend` (the `std` feature) is it over `std::fs`: `settings.toml` in the standard config folder, `$XDG_CONFIG_HOME/porchlight` or `~/.config/porchlight` on Linux, `%APPDATA%\Liminal HQ\Afterglow Porchlight` on Windows, `~/Library/Application Support/Liminal HQ/Afterglow Porchlight` on macOS. The ReactOS program uses it over `CreateFileW` at `%APPDATA%\Liminal HQ\Afterglow Porchlight\settings.toml`, taking `%USERPROFILE%\Application Data` where `%APPDATA%` is not set (the live disc does not set it, and `SHGetKnownFolderPath` is missing).
  - `RoutedBackend`, the person's side on ReactOS: the autostart goes to the `Run` value, everything else to the file, and where the file cannot be written (the live disc's profile is on the read-only disc) to the registry values the program used before the file existed, which are also still read.
  - `MemoryBackend`, which tests use and which reads a remix's `settings.toml` as a read-only layer.
- **Layers.** A person's own value beats a machine layer's default, which beats the built-in default; for a machine key only the machine layers count (the later one added wins, so the registry's `Autostart` beats a remix's file) and a person's value never overrides. On ReactOS the layers are: built-in defaults, a remix's `settings.toml` in the program's folder under Program Files (WLC-43), the machine's registry, and the person's own values (their file, else their registry).
- **The file.** `version = 1` and then `key = value` lines, in the page model's TOML subset. Unknown keys are kept in order and written back; comments are not kept. A file written before versions (no `version` line) is migrated on reading (`lastpage` becomes `last_page`, `startup` becomes `show_at_startup`, `lang` becomes `language`); a file with a newer version is read for the keys this program knows and never rewritten. A write goes to `settings.toml.tmp`, is flushed and renamed over the file, and the file it replaced is kept once as `settings.toml.previous`.
- **Change events.** `Settings::on_change` calls a listener after each successful set or reset made through it.

## The command line

`porchlight-pages settings (list | get KEY | set KEY VALUE | reset KEY | path) [--file FILE]` works on the file backend, on `FILE` or the standard path, so a remix's settings or a CI run can be tested without a ReactOS. `autostart_machine` is refused there: it is a machine key, set in the registry or a remix's `settings.toml`.

```sh
porchlight-pages settings set language fr-CA --file /tmp/settings.toml
porchlight-pages settings list --file /tmp/settings.toml
```

## What is not done

- An installed system's `%APPDATA%` and `%ProgramFiles%` were not checked; the program does not rely on either being set.
- There is no UI for the settings except the tour's own controls (the language list, the box, the page it reopens on).
