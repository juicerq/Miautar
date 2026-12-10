import { describe, expect, it } from "@effect/vitest"
import { Effect, Exit } from "effect"

import { Miautar, RenderError, decodeOptions } from "../src/effect.js"

describe("Effect API", () => {
  it.effect("renders through the service", () =>
    Effect.gen(function* () {
      const svg = yield* Miautar.svg("luna", { style: "clay", expression: "love" })
      expect(svg.startsWith("<svg")).toBe(true)
      const traits = yield* Miautar.traits("luna", { traits: { fur: "cream" } })
      expect(traits.fur).toBe("cream")
    }).pipe(Effect.provide(Miautar.layer)),
  )

  it.effect("fails with a typed error instead of throwing", () =>
    Effect.gen(function* () {
      const exit = yield* Effect.exit(Miautar.svg("luna", { backgroundColor: "nope" }))
      expect(Exit.isFailure(exit)).toBe(true)
      const error = yield* Effect.flip(Miautar.svg("luna", { backgroundColor: "nope" }))
      expect(error).toBeInstanceOf(RenderError)
      expect(error.name).toBe("luna")
    }).pipe(Effect.provide(Miautar.layer)),
  )

  it.effect("decodes untrusted options with the schema", () =>
    Effect.gen(function* () {
      const options = yield* decodeOptions({ style: "pixel", size: 64, traits: { fur: ["snow", "ginger"] } })
      expect(options.style).toBe("pixel")
      const error = yield* Effect.flip(decodeOptions({ style: "neon" }))
      expect(error._tag).toBe("RenderError")
      const sized = yield* Effect.flip(decodeOptions({ size: 0 }))
      expect(sized._tag).toBe("RenderError")
    }),
  )
})
