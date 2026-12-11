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
use miautar::{Options, Style};

let avatar = miautar::svg("bot@example.com");
let sticker = miautar::render("bot@example.com", &Options::new().style(Style::Sticker));
```

**TypeScript**

```ts
import { svg } from "miautar"

const avatar = svg("bot@example.com")
const sticker = svg("bot@example.com", { style: "sticker" })
```

**Effect**

```ts
import * as Miautar from "miautar/effect"

const avatar = Miautar.svg("bot@example.com")
const sticker = Miautar.svg("bot@example.com", { style: "sticker" })
```

## Live

<p align="center"><img src="assets/live.webp" width="384" alt="Three cats blinking, listening, thinking, talking and reacting"></p>

```ts
import { live } from "miautar/live"

const cat = live(document.querySelector("#avatar"), "bot@example.com")

cat.set("thinking")
cat.voice(audio)
```

The cat blinks, looks around, follows the pointer and reacts when clicked. Set its mood to `idle`, `listening`, `thinking`, `talking`, `happy`, `surprised`, `sad`, `angry` or `sleeping`, and `voice` moves its mouth with any audio element, media stream or Web Audio node. It works in every style, pauses offscreen and holds still for reduced motion.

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
| `mixed` | mix every fur, pattern, eye and mouth instead of the signature cat |
| `hue`, `traits` | lock the color, or pin traits such as `head: "round"`, `fur: "ginger"` or `eyes: ["iris", "round"]` |

Every name draws the signature cat by default: dark fur with no markings, glowing oval eyes, and a hue and head of its own. The head is one of nine shapes (`classic`, `round`, `square`, `wedge`, `loaf`, `egg`, `diamond`, `octagon`, `trapezoid`) with pointy or soft ears. Patterns (`tabby`, `tiger`, `spots`, `tuxedo`, `blaze`, `patch`, `points`) are opt-in: pass `mixed`, or pin one such as `pattern: "tabby"`. They are built from the head, so every shape can wear every pattern. Pinning a trait changes only that trait.

Names are normalized first, so `Ada@Example.com` and `ada@example.com` are the same cat. Rust can also render PNG with the `png` feature, and the `cli` feature adds a `miautar` command.

## Guarantees

- **Stable.** A name renders the same bytes on every platform and in both languages, locked by reference renders in the test suite.
- **Readable.** Eyes always clear 4.5:1 contrast against the fur, at every hue.
- **Contained.** No trait combination puts an eye outside the head or anything outside the frame.

## License

MIT
