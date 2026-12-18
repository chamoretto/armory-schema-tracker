Description:

Related issue:

## Self-review

- [ ] `cargo fmt --all --check`
- [ ] `cargo clippy --all-targets --all-features -- -D warnings`
- [ ] `cargo test --all-targets`
- [ ] web change: `./web/build.ps1` (or `./web/build.sh`) succeeds and the page was smoke-tested in a browser
- [ ] data change: counts, ordering, spawns, model tests, README and data/README are in sync
- [ ] user-visible UI change: README screenshots regenerated when captures changed
- [ ] no personal details, usernames, secrets, machine names or absolute local paths
- [ ] new or updated dependency uses an exact `=x.y.z` pin and builds for desktop and wasm32
- [ ] AI assistance used: yes / no (explained in the description)
