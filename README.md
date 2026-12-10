<p align="center">
  <img src="assets/icon.svg" width="112" height="112" alt="Miautar">
</p>

<h1 align="center">Miautar</h1>

<p align="center">
  Deterministic cat avatars from any name.<br>
  One Rust core for Rust and TypeScript.
</p>

<p align="center">
  <img src="assets/banner.svg" alt="Seven cats generated from seven names">
</p>

The same name always draws the same cat: no storage, no uploads, no network. Give every user, bot or agent a face of its own.

## Install

```sh
cargo add miautar
```

```sh
npm install miautar
```

## Usage

**Rust**

```rust
use miautar::{Expression, Miautar, Options, Style};

let svg = Miautar::new("bot@example.com")
    .render(&Options::new().style(Style::Sticker).expression(Expression::Wink));
```

**TypeScript**

```ts
import { load } from "miautar"

const miautar = await load()
const svg = miautar.svg("bot@example.com", { style: "sticker", expression: "wink" })
```

**Effect**

```ts
import { Effect } from "effect"
import { Miautar } from "miautar/effect"

const svg = Miautar.svg("bot@example.com", { style: "sticker", expression: "wink" }).pipe(
  Effect.provide(Miautar.layer),
)
```

## Styles

<p align="center"><img src="assets/styles.svg" alt="Seven cats in each style: glow, sticker, ink, clay and pixel"></p>

## Expressions

<p align="center"><img src="assets/expressions.svg" alt="Twelve expressions"></p>

## Options

| Option | Values |
| --- | --- |
| `style` | `glow` · `sticker` · `ink` · `clay` · `pixel` |
| `expression` | `idle` · `happy` · `sad` · `angry` · `surprised` · `wink` · `sleepy` · `love` · `smug` · `shy` · `blep` · `dizzy` |
| `background` | `square` · `rounded` · `circle` · `none`, or any `backgroundColor` |
| `size` | width and height in pixels |
| `title` | accessible name |
| `animate` | a gentle blink that respects reduced motion |
| `hue`, `traits` | lock the color, or pin traits such as `fur: "ginger"` or `eyes: ["iris", "round"]` |

Names are normalized first, so `Ada@Example.com` and `ada@example.com` are the same cat. Rust can also render PNG with the `png` feature, and the `cli` feature adds a `miautar` command.

## Guarantees

- **Stable.** A name renders the same bytes on every platform and in both languages, locked by reference renders in the test suite.
- **Readable.** Eyes always clear 4.5:1 contrast against the fur, at every hue.
- **Contained.** No trait combination puts an eye outside the head or anything outside the frame.

## License

MIT
