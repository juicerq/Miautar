import { readFileSync } from "node:fs"
import { join } from "node:path"

import { describe, expect, it } from "vitest"

import { run } from "../src/core.js"
import { type Options, type TraitOverrides, dataUri, svg, traits } from "../src/index.js"

interface Case {
  readonly name: string
  readonly config: { readonly normalize: boolean; readonly mixed: boolean; readonly hue: number | null; readonly traits: Record<string, Array<number>> }
  readonly options: {
    readonly style: string
    readonly background: string
    readonly backgroundColor: string | null
    readonly expression: string
    readonly size: number | null
    readonly title: string | null
    readonly animate: boolean
    readonly contrast: boolean
    readonly idPrefix: string | null
    readonly rig: boolean
  }
  readonly traits: Record<string, unknown>
  readonly svg: string
  readonly dataUri: string | null
}

const vectors: { generation: number; cases: Array<Case> } = JSON.parse(
  readFileSync(join(import.meta.dirname, "..", "..", "..", "vectors", "gen1.json"), "utf8"),
)

const toOptions = (c: Case): Options => ({
  normalize: c.config.normalize,
  mixed: c.config.mixed,
  ...(c.config.hue === null ? {} : { hue: c.config.hue }),
  traits: c.config.traits as TraitOverrides,
  style: c.options.style as Options["style"] & string,
  background: c.options.background as Options["background"] & string,
  expression: c.options.expression as Options["expression"] & string,
  animate: c.options.animate,
  contrast: c.options.contrast,
  ...(c.options.backgroundColor === null ? {} : { backgroundColor: c.options.backgroundColor }),
  ...(c.options.size === null ? {} : { size: c.options.size }),
  ...(c.options.title === null ? {} : { title: c.options.title }),
  ...(c.options.idPrefix === null ? {} : { idPrefix: c.options.idPrefix }),
})

describe("parity with the native Rust renderer", () => {
  it("covers the whole corpus", () => {
    expect(vectors.generation).toBe(1)
    expect(vectors.cases.length).toBeGreaterThan(300)
  })

  it.each(vectors.cases.map((c, index) => [index, c] as const))("case %i renders byte for byte", (_, c) => {
    const options = toOptions(c)
    const rendered = c.options.rig ? run("svg", c.name, options, [["rig", "true"]]) : svg(c.name, options)
    expect(rendered).toBe(c.svg)
    if (c.dataUri !== null) expect(dataUri(c.name, options)).toBe(c.dataUri)
    expect(traits(c.name, options)).toEqual(c.traits)
  })
})
