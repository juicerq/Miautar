# miautar

Deterministic cat avatars from any name, for users, bots and agents. The same name always draws the same cat.

This package is the Miautar Rust core compiled to WebAssembly, so it renders exactly the same bytes as the Rust crate. It has no dependencies; the Effect API is an optional entry point.

```sh
npm install miautar
```

## Plain API

```ts
import { load } from "miautar"

const miautar = await load()

const svg = miautar.svg("bot@example.com", { style: "sticker", expression: "wink", size: 64 })
const src = miautar.dataUri("bot@example.com")
const traits = miautar.traits("bot@example.com")
```

`load()` instantiates the embedded WebAssembly once and returns the same renderer on every call; rendering after that is synchronous. Invalid options throw a `MiautarError`.

## Effect API

```ts
import { Effect } from "effect"
import { Miautar } from "miautar/effect"

const program = Effect.gen(function* () {
  const svg = yield* Miautar.svg("bot@example.com", { style: "clay", expression: "love" })
  const traits = yield* Miautar.traits("bot@example.com")
  return { svg, traits }
})

Effect.runPromise(program.pipe(Effect.provide(Miautar.layer)))
```

- `Miautar.layer` loads the core once and fails with `LoadError` if WebAssembly is unavailable.
- Every method fails with a typed `RenderError` instead of throwing.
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
| `hue` | locks the color in degrees |
| `traits` | pins or narrows traits: `{ fur: "ginger", eyes: ["iris", "round"], whiskers: true, "eye.size": 0.9 }` |

`traitKeys` and `traitNames` list every trait and its named values, generated from the Rust core at build time.

## Size

The core is about 127 KB of WebAssembly (55 KB gzipped), embedded in the package as base64 so it works in Node, Bun, Deno, browsers and edge runtimes without bundler configuration. React Native's Hermes has no WebAssembly and is not supported.
