import { readFileSync } from "node:fs"
import { join } from "node:path"

import { describe, expect, it } from "vitest"

import { run } from "../src/core.js"
import { type Options, dataUri, generation, svg, traits } from "../src/index.js"

interface Case {
  readonly name: string
  readonly options: Options
  readonly shape: string
  readonly hue: string
  readonly svg: string
  readonly dataUri: string
  readonly rig: string
}

const vectors: { readonly generation: number; readonly cases: ReadonlyArray<Case> } = JSON.parse(
  readFileSync(join(import.meta.dirname, "..", "..", "..", "vectors", "gen3.json"), "utf8"),
)

const digest = (text: string) => {
  let hash = 0xcbf29ce484222325n
  for (const byte of new TextEncoder().encode(text)) hash = BigInt.asUintN(64, (hash ^ BigInt(byte)) * 0x100000001b3n)
  return hash.toString(16).padStart(16, "0")
}

describe("parity with the native Rust renderer", () => {
  it("covers the whole corpus", () => {
    expect(vectors.generation).toBe(generation)
    expect(vectors.cases.length).toBeGreaterThan(100)
  })

  it.each(vectors.cases.map((c, index) => [index, c] as const))("case %i renders byte for byte", (_, { name, options, ...expected }) => {
    expect({
      ...traits(name, options),
      svg: digest(svg(name, options)),
      dataUri: digest(dataUri(name, options)),
      rig: digest(run("rig", name, options)),
    }).toEqual(expected)
  })
})
