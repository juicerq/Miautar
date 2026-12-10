# miautar

Deterministic cat avatars from any name, for users, bots and agents. The same name always draws the same cat.

This package is the Miautar Rust core compiled to WebAssembly, so it renders exactly the same bytes as the Rust crate. It has no dependencies; the Effect API is an optional entry point.

```sh
npm install miautar
```

## Usage

```ts
import { dataUri, svg, traits } from "miautar"

const avatar = svg("bot@example.com", { style: "sticker", expression: "wink", size: 64 })
const src = dataUri("bot@example.com")
const cat = traits("bot@example.com")
```

Every call is synchronous. The embedded WebAssembly is compiled on the first call and reused after that. Invalid options throw a `MiautarError`.

## Effect

```ts
import { Effect } from "effect"
import * as Miautar from "miautar/effect"

const program = Effect.gen(function* () {
  const avatar = yield* Miautar.svg("bot@example.com", { style: "clay", expression: "love" })
  const cat = yield* Miautar.traits("bot@example.com")
  return { avatar, cat }
})
```

- `svg`, `dataUri` and `traits` return Effects that need no layer and fail with a typed `RenderError` instead of throwing.
- `OptionsSchema` and `decodeOptions(input)` validate untrusted input, such as a JSON body, into `Options`.

## Options

| Option | Values |
| --- | --- |
| `style` | `glow` (default), `sticker`, `ink`, `clay`, `pixel` |
| `background` | `square` (default), `none`, `rounded`, `circle` |
| `backgroundColor` | `#rgb` or `#rrggbb` |
| `expression` | `idle`, `happy`, `sad`, `angry`, `surprised`, `wink`, `sleepy`, `love`, `smug`, `shy`, `blep`, `dizzy` |
| `size` | emits `width` and `height` |
| `title` | accessible name; without it the SVG is `aria-hidden` |
| `animate` | embeds a CSS blink that respects `prefers-reduced-motion` |
| `contrast` | `false` skips the contrast floors |
| `idPrefix` | stable element ids |
| `normalize` | `false` hashes the name as given |
| `mixed` | `true` mixes every fur, pattern, eye and mouth instead of the signature cat |
| `hue` | locks the color in degrees |
| `traits` | pins or narrows traits: `{ fur: "ginger", eyes: ["iris", "round"], whiskers: true, "eye.size": 0.9 }` |

`traitKeys` and `traitNames` list every trait and its named values, generated from the Rust core at build time.

## Size

The core is about 127 KB of WebAssembly (55 KB gzipped), embedded in the package as base64 so it works in Node, Bun, Deno, browsers and edge runtimes without bundler configuration. React Native's Hermes has no WebAssembly and is not supported.
