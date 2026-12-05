<!-- Title: capitalized, imperative, about 70 characters, no Conventional Commit prefix, outcome-focused. -->

## Summary

- **What changed:** …

## Test plan

- [ ] `bash scripts/check-headers.sh`
- [ ] `python3 scripts/check-ids.py` and `python3 -m unittest discover -s scripts/tests`
- [ ] `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings` and `cargo test --workspace --locked`
- [ ] `bash platforms/win32/build.sh` and `bash platforms/win32/check.sh` (the program stays within 163,840 bytes)
- [ ] Not verified: …
