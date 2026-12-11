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

## Live

```ts
import { live } from "miautar/live"

const cat = live(document.querySelector("#avatar"), "bot@example.com", { style: "glow", mood: "idle" })

cat.set("listening")
const stop = cat.voice(audioElement)
cat.boop()
cat.destroy()
```

| Member | Does |
| --- | --- |
| `set(mood)` | `idle`, `listening`, `thinking`, `talking`, `happy`, `surprised`, `sad`, `angry`, `sleeping` |
| `voice(source)` | moves the mouth with an `HTMLMediaElement`, `MediaStream` or `AudioNode`; returns a function that stops listening |
| `speak(level, tone?)` | drives the mouth yourself, `level` and `tone` from 0 to 1 |
| `look(x, y)` / `release()` | points the gaze, from -1 to 1, or hands it back to the pointer |
| `boop()` | the reaction a click plays |
| `destroy()` | stops the animation |

`live` accepts every render option plus `mood`, `follow: false` to ignore the pointer and `boop: false` to ignore clicks. All cats on a page share one animation frame loop, pause when scrolled offscreen and hold still under `prefers-reduced-motion`. In Effect, `Miautar.live(element, name)` is a scoped resource that destroys the cat when the scope closes.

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
| `traits` | pins or narrows traits: `{ head: "round", fur: "ginger", eyes: ["iris", "round"], whiskers: true, "eye.size": 0.9 }` |

`traitKeys` and `traitNames` list every trait and its named values, generated from the Rust core at build time.

## Size

The core is about 152 KB of WebAssembly (64 KB gzipped), embedded in the package as base64 so it works in Node, Bun, Deno, browsers and edge runtimes without bundler configuration. React Native's Hermes has no WebAssembly and is not supported.
