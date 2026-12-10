# Contributing

## Layout

```
src/                the Rust core
bindings/wasm/      the WebAssembly bridge: a small C ABI, no wasm-bindgen
packages/miautar/   the npm package: plain API, Effect API, live runtime, generated vocabulary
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
cd packages/miautar && TMPDIR=/var/tmp bun run asset:live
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

## Live avatars

`Options::rig(true)` renders the cat at rest with every moving part tagged by `data-part`: the ears with their pivots, the skull, the face, each eye with its lids, the nose and a live mouth. Pixel rigs carry one sprite per pose instead. The rig must look like the static avatar at rest, which `tests/rig.rs` checks pixel by pixel.

`packages/miautar/src/live/motion.ts` is the motion model: springs, moods, blinks, saccades and voice, with no DOM, so it is tested on its own. `view.ts` writes a pose into a rig, and `live.ts` mounts cats and drives them from one shared animation frame loop. `asset:live` renders the README animation from the same code with headless Chrome and ImageMagick.

## Tuning

Judge ranges on many cats at once. The gallery example writes contact sheets of every style, expression and background, plus a crowd of names.
