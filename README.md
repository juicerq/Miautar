<p align="center">
  <img src="assets/icon.svg" width="112" height="112" alt="Miautar">
</p>

<h1 align="center">Miautar</h1>

<p align="center">
  Deterministic clay avatars from any name.<br>
  One Rust core for Rust and TypeScript.
</p>

<p align="center">
  <img src="assets/banner.svg" alt="Seven clay avatars generated from seven names">
</p>

The same name always draws the same face: no storage, no uploads, no network. Give every user, bot or agent a face of its own.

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
use miautar::{Expression, Options};

let avatar = miautar::svg("bot@example.com");
let thinking = miautar::render("bot@example.com", &Options::new().expression(Expression::Thinking));
```

**TypeScript**

```ts
import { svg } from "miautar"

const avatar = svg("bot@example.com")
const thinking = svg("bot@example.com", { expression: "thinking" })
```

**Effect**

```ts
import * as Miautar from "miautar/effect"

const avatar = Miautar.svg("bot@example.com")
const thinking = Miautar.svg("bot@example.com", { expression: "thinking" })
```

## Live

<p align="center"><img src="assets/live.webp" width="512" alt="Four avatars: resting, thinking, calling for attention and down"></p>

```ts
import { live } from "miautar/live"

const avatar = live(document.querySelector("#avatar"), "bot@example.com")

avatar.set("thinking")
avatar.set("idle")
```

The avatar breathes, blinks, looks around, follows the pointer and hops when clicked. Going from `thinking` back to `idle` is a job done, so it smiles for a moment first. Every loop runs on the browser's compositor: once drawn, an avatar asks nothing of your page between mood changes, pauses offscreen and holds still for reduced motion.

## Expressions

<p align="center"><img src="assets/expressions.svg" alt="The five expressions: idle, thinking, listening, happy and sad"></p>

## Shapes

<p align="center"><img src="assets/shapes.svg" alt="The twelve shapes, across the ten colors"></p>

## Options

| Option | Values |
| --- | --- |
| `expression` | `idle` · `thinking` · `listening` · `happy` · `sad` |
| `background` | `square` · `rounded` · `circle` · `none` |
| `backgroundColor` | any `#rgb` or `#rrggbb`; with `none`, tells the avatar what it sits on so its shadow fits |
| `size` | width and height in pixels; below 40 the face is drawn larger and flatter to stay readable |
| `title` | accessible name |
| `animate` | a gentle blink that respects reduced motion |
| `shape`, `hue` | lock the shape or the color instead of reading it from the name |

Names are normalized first, so `Ada@Example.com` and `ada@example.com` are the same avatar. Rust can also render PNG with the `png` feature, and the `cli` feature adds a `miautar` command.

## Guarantees

- **Stable.** A name renders the same bytes on every platform and in both languages, locked by reference renders in the test suite.
- **Contained.** Every shape, mood and movement stays inside the frame.

## License

MIT
