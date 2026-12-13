# miautar

Deterministic clay avatars from any name, for users, bots and agents. The same name always draws the same face.

This package is the Miautar Rust core compiled to WebAssembly, so it renders exactly the same bytes as the Rust crate. It has no dependencies; the Effect API is an optional entry point.

```sh
npm install miautar
```

## Usage

```ts
import { dataUri, svg, traits } from "miautar"

const avatar = svg("bot@example.com", { expression: "happy", size: 64 })
const src = dataUri("bot@example.com")
const { shape, hue } = traits("bot@example.com")
```

Every call is synchronous. The embedded WebAssembly is compiled on the first call and reused after that. The clay of each shape is computed the first time it appears and kept. Invalid options throw a `MiautarError`.

## Effect

```ts
import { Effect } from "effect"
import * as Miautar from "miautar/effect"

const program = Effect.gen(function* () {
  const avatar = yield* Miautar.svg("bot@example.com", { expression: "thinking" })
  const { shape } = yield* Miautar.traits("bot@example.com")
  return { avatar, shape }
})
```

- `svg`, `dataUri` and `traits` return Effects that need no layer and fail with a typed `RenderError` instead of throwing.
- `OptionsSchema` and `decodeOptions(input)` validate untrusted input, such as a JSON body, into `Options`.

## Live

```ts
import { live } from "miautar/live"

const avatar = live(document.querySelector("#avatar"), "bot@example.com", { size: 64, mood: "idle" })

avatar.set("thinking")
avatar.set("idle")
avatar.destroy()
```

| Member | Does |
| --- | --- |
| `set(mood)` | `idle`, `thinking`, `listening`, `happy`, `sad`; from `thinking` to `idle` it smiles for 1.6 s first |
| `mood` | the last mood you set |
| `look(x, y)` / `release()` | points the gaze, from -1 to 1, or hands it back to the pointer |
| `boop()` | the hop a click plays |
| `element` | the mounted element |
| `destroy()` | freezes the avatar and stops listening |

`live` accepts the render options plus `mood`, `follow: false` to ignore the pointer and `boop: false` to ignore clicks. It replaces the content of the target. The avatar lives in a shadow root, so page styles and ids never touch it.

The loops are CSS animations of `transform` and `opacity` on whole layers, which the browser runs on its compositor. JavaScript runs only when the mood changes, someone clicks, or the pointer moves on a page with avatars that follow it. Avatars pause offscreen and hold still under `prefers-reduced-motion`. In Effect, `Miautar.live(element, name)` is a scoped resource that destroys the avatar when the scope closes.

## Options

| Option | Values |
| --- | --- |
| `background` | `square` (default), `none`, `rounded`, `circle` |
| `backgroundColor` | `#rgb` or `#rrggbb`; with `background: "none"`, the color behind the avatar, which sets the strength of its shadow |
| `expression` | `idle`, `thinking`, `listening`, `happy`, `sad` |
| `size` | emits `width` and `height`, and below 40 draws a larger, flatter face |
| `title` | accessible name; without it the avatar is `aria-hidden` |
| `animate` | embeds a CSS blink that respects `prefers-reduced-motion` |
| `idPrefix` | stable element ids |
| `normalize` | `false` hashes the name as given |
| `shape` | locks one of the twelve `shapes` |
| `hue` | locks one of the ten `hues` |

`shapes`, `hues`, `backgrounds` and `expressions` list every value, generated from the Rust core at build time.

## Size

The core is about 141 KB of WebAssembly (60 KB gzipped), embedded in the package as base64 so it works in Node, Bun, Deno, browsers and edge runtimes without bundler configuration. An SVG weighs 6 to 12 KB, because it carries the shaded clay as a small PNG. Under a content security policy, allow `'wasm-unsafe-eval'` in `script-src` and `data:` in `img-src`. React Native's Hermes has no WebAssembly and is not supported.

## Coming from 0.2

0.3 draws clay instead of cats, so every name gets a new face. `svg`, `dataUri`, `traits`, `live` and the Effect API keep their names. The `style`, `mixed`, `contrast` and `traits` options, the other seven expressions, and the moods `talking`, `surprised`, `angry` and `sleeping` are gone, along with `voice`, `speak` and `ambientFps`. `hue` takes a color name instead of degrees, `traits(name)` returns `shape` and `hue`, and `Live.svg` became `Live.element`.
