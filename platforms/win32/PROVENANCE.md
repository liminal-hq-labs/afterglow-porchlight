# Provenance

The Win32 program reuses the proven no-C-runtime pieces of `afterglow-savers` (`liminal-hq-labs/afterglow-savers`, `platforms/win32`, at commit `bd92731`), which in turn follow `afterfetch`'s Win32 platform and Quill's `rt.rs` through the Liminal Installer's Win32 runtime. All of these projects are Apache-2.0 OR MIT.

| Here | There | Change |
| --- | --- | --- |
| `src/rt_x86.rs` | `src/rt_x86.rs` | None: the 64-bit division helpers and the 32-bit stack probe |
| `src/rt.rs` | `src/rt.rs` | The 64-bit heap alignment removed (the program is Pentium only); the decision id is this project's |
| `i586-win32.json` | `i586-win32.json` | None: x87 hardware floats on, MMX and SSE off |
| `.cargo/config.toml` | `.cargo/config.toml` | Subsystem version 5.0 (Windows NT 5.0 and later, WLC-6) instead of 4.0, and the x86-64 target dropped |
| `rustfmt.toml` | `rustfmt.toml` | None |
| `tools/objdump.sh`, `tools/scan-pentium.sh` | the same | None |
| `tools/check-pe.sh` | `tools/check-pe.sh` | One architecture, subsystem 5.0, no resource checks yet |
| `tools/check-imports.sh`, `imports.allow` | the same | The rule about `W` entry points is turned round: Unicode is the rule and ANSI is the failure (WLC-6) |
| `build.sh`, `check.sh`, `../../scripts/repro-win32.sh` | the same | One program, one architecture, one size budget |
| `build.rs` | `build.rs` | One program, an icon group (id 1) and version information, no string table; the version text is this project's |
