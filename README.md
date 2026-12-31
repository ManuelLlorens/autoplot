# autoplot

Typst package that graphs and studies functions automatically. MIT licence.

- `src/`, `tests/`: the WebAssembly plugin, in Rust
- `paquete/`: the Typst package, exactly as it goes to Typst Universe (`packages/preview/autoplot/<version>/`). See its [README](paquete/README.md)
- `examples/`: a longer demo

## Build

```sh
cargo test --release
cargo build --release --target wasm32-unknown-unknown
cp target/wasm32-unknown-unknown/release/autoplot.wasm paquete/
```

## Versions

Published versions are never changed: raise `version` in `paquete/typst.toml` and in every `autoplot:x.y.z`.
