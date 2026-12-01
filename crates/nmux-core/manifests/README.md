# Agent detection manifests

These `.toml` files are copied unchanged from
[Herdr](https://github.com/herdrdev/herdr) (`src/detect/manifests`), which is
licensed under the Apache License 2.0. The licence text is in `LICENSE` in this
folder. `../src/manifest.rs` is a reduced port of Herdr's engine that reads them.

To update, copy the newer files over these and run `cargo test -p nmux-core`.
