# autoplot

Librería de Typst que estudia y representa funciones de forma automática. Se publica como `@mates/autoplot` en typx.

- `src/`, `tests/`: el plugin WebAssembly, en Rust
- `paquete/`: el paquete de Typst (`lib.typ`, `typst.toml`, el `autoplot.wasm` compilado, ejemplos). Su [README](paquete/README.md) explica cómo se usa

## Compilar

```sh
cargo test --release
cargo build --release --target wasm32-unknown-unknown
cp target/wasm32-unknown-unknown/release/autoplot.wasm paquete/
```

## Versiones

Las publicadas en typx no se modifican: para cambiar algo se sube `version` en `paquete/typst.toml` y los `@mates/autoplot:x.y.z` del paquete.
