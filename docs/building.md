# Building

Use the Rust 1.100.0 toolchain and WASIp3 target pinned in `rust-toolchain.toml`.

```sh
cargo fetch --locked
cargo fmt --check
cargo clippy --locked --offline --all-targets -- -D warnings
cargo test --locked --offline
cargo build --locked --offline --release --target wasm32-wasip3
```

Install `target/wasm32-wasip3/release/pumpkin_tab.wasm` on Pumpkin 0.3.0.
The manifest pins the plugin API 0.2 SDK to that server release.
