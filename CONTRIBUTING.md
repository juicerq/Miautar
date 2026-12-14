# Contributing

## Layout

```
src/                the Rust core
bindings/wasm/      the WebAssembly bridge: a small C ABI, no wasm-bindgen
packages/miautar/   the npm package: plain API, Effect API, live runtime, generated vocabulary
vectors/gen3.json   digests of the reference renders both languages must reproduce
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

The live tests and `asset:live` run headless Chrome: `google-chrome-stable`, or the binary in `CHROME`.

The npm build needs the `wasm32-unknown-unknown` Rust target and `wasm-opt` from binaryen. It compiles the bridge, optimizes it, embeds it as base64, and regenerates the TypeScript vocabulary from the core, so the types never drift from Rust.

## Determinism

A name must render the same bytes forever within a generation.

- Shape, color, side, tilt and rhythm are read from per-key hashes, so adding a key never moves the others. The order of `Shape` and `Hue` and the keys in `src/miautar.rs` decide which name gets which face: changing any of them belongs to the next generation. The numbers in those keys carry no meaning: they were searched so that the first group of names to use the library gets one distinct shape and color each, and any other number would work.
- Trigonometry, powers and roots go through `src/math.rs`, which uses basic IEEE arithmetic only, so output never depends on a platform's math library.
- The Rust crate normalizes names to NFC through its `nfc` feature. The WebAssembly build turns it off and lets JavaScript's `String.prototype.normalize` do the same work, which saves 125 KB.

Change the vector file only when a change is meant to redraw existing avatars:

```sh
MIAUTAR_BLESS=1 cargo test --test vectors
```

## Clay

`src/shape.rs` draws each outline. `src/relief.rs` inflates it: it solves a height field over the outline on a 128 by 128 grid, lights it, and keeps one byte of tone per cell. That plane depends only on the shape, so it is solved once and kept. `src/hue.rs` turns tones into a 256 color palette, and `src/image.rs` writes both as an indexed PNG, where a color or the faded look of `sad` is only another palette. The SVG clips that small image with the vector outline, which keeps the edge sharp at any size.

`src/stance.rs` says how the body stands in each expression and fits it inside the frame after the tilt. Static renders and live avatars read the same stances.

## Live avatars

`Miautar::rig` returns the custom properties of one avatar on the first line and its layers after it. `packages/miautar/src/live/style.ts` holds the choreography: every loop animates only `transform` and `opacity` of whole `<svg>` or `<div>` layers, because the browser repaints on every frame when something inside an SVG moves. `live.ts` mounts the rig in a shadow root and changes one attribute per mood.

The browser never plays those CSS animations. `live.ts` lifts `data-still` for a moment, reads what the stylesheet asks for, and plays the same keyframes with `element.animate`, for two reasons:

- Chrome wakes the page at the end of every turn of a CSS animation once anything in the document listens for `animationiteration`, and the controls of a `<video>` do. Animations from the API send no such event.
- Chrome plays an animation on the main thread for good when it starts offscreen, so an avatar only plays while an `IntersectionObserver` sees it.

`asset:live` renders the README animation from the same code with headless Chrome and ImageMagick.

## Tuning

Judge changes on many avatars at once. The gallery example writes contact sheets of every shape in every color and of every expression at three sizes in both themes, plus a crowd of names. Pass names after the directory to choose who appears.
