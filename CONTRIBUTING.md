# Contributing

## Layout

```
src/                the Rust core
bindings/wasm/      the WebAssembly bridge: a small C ABI, no wasm-bindgen
packages/miautar/   the npm package: plain API, Effect API, generated vocabulary
vectors/gen1.json   reference renders both languages must reproduce
tests/golden/       the frozen generation 1 corpus
examples/           the gallery and the README assets
```

## Commands

```sh
cargo test --all-features
cd packages/miautar && bun install && bun run test
cargo run --release --features png --example gallery -- /var/tmp/miautar-gallery
cargo run --release --features png --example readme
```

The npm build needs the `wasm32-unknown-unknown` Rust target and `wasm-opt` from binaryen. It compiles the bridge, optimizes it, embeds it as base64, and regenerates the TypeScript vocabulary from the core, so the types never drift from Rust.

## Determinism

A name must render the same bytes forever within a generation.

- Traits are read from per-key hashes, so adding a trait key never moves the others. A new trait that draws something must default to drawing nothing, or it belongs to the next generation.
- Trigonometry, powers and roots go through `src/math.rs`, which uses basic IEEE arithmetic only, so output never depends on a platform's math library.
- The Rust crate normalizes names to NFC through its `nfc` feature. The WebAssembly build turns it off and lets JavaScript's `String.prototype.normalize` do the same work, which saves 125 KB.

Change the golden and vector files only when a change is meant to redraw existing cats:

```sh
MIAUTAR_BLESS=1 cargo test --test golden --test vectors
```

## Tuning

Judge ranges on many cats at once. The gallery example writes contact sheets of every style, expression and background, plus a crowd of names.
