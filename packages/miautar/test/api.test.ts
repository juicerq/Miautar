import { describe, expect, it } from "vitest"

import { MiautarError, expressions, load, styles, traitKeys, traitNames } from "../src/index.js"

describe("plain API", async () => {
  const miautar = await load()

  it("loads the core once", async () => {
    expect(await load()).toBe(miautar)
  })

  it("renders the same name to the same bytes", () => {
    expect(miautar.svg("alain@example.com")).toBe(miautar.svg("alain@example.com"))
    expect(miautar.svg("alain")).not.toBe(miautar.svg("alaim"))
  })

  it("treats names a human considers equal as equal", () => {
    expect(miautar.svg("  Alain@Example.com ")).toBe(miautar.svg("alain@example.com"))
    expect(miautar.svg("café")).toBe(miautar.svg("café"))
    expect(miautar.svg("ABC", { normalize: false })).not.toBe(miautar.svg("abc", { normalize: false }))
  })

  it("accepts trait names, booleans and positions", () => {
    const traits = miautar.traits("luna", { traits: { fur: "ginger", whiskers: true, "eye.size": 0.9, eyes: ["iris", "round"] } })
    expect(traits.fur).toBe("ginger")
    expect(traits.whiskers).toBe(true)
    expect(["iris", "round"]).toContain(traits.eyes)
  })

  it("keeps unpinned traits as the name chose them", () => {
    const free = miautar.traits("toby")
    const pinned = miautar.traits("toby", { traits: { fur: "snow" } })
    expect(pinned.fur).toBe("snow")
    expect({ ...pinned, fur: free.fur }).toEqual(free)
  })

  it("renders every style and expression", () => {
    for (const style of styles) {
      for (const expression of expressions) {
        const svg = miautar.svg("nina", { style, expression })
        expect(svg.startsWith("<svg") && svg.endsWith("</svg>")).toBe(true)
      }
    }
  })

  it("rejects what the core does not understand", () => {
    expect(() => miautar.svg("x", { style: "neon" as never })).toThrow(MiautarError)
    expect(() => miautar.svg("x", { backgroundColor: "blue" })).toThrow(/invalid color/)
    expect(() => miautar.svg("x", { traits: { fur: "banana" as never } })).toThrow(/banana/)
    expect(() => miautar.svg("x", { traits: { nope: 1 } as never })).toThrow(/unknown trait/)
    expect(() => miautar.svg("x", { size: 12.5 })).toThrow(/size/)
  })

  it("survives hostile numbers", () => {
    expect(() => miautar.svg("x", { hue: Number.NaN })).toThrow(/finite/)
    const svg = miautar.svg("x", { traits: { "eye.size": 7, "ear.height": -3 } })
    expect(svg).not.toMatch(/NaN|Infinity/)
  })

  it("publishes the vocabulary the core was built with", () => {
    expect(traitKeys).toContain("fur")
    expect(traitNames.fur).toContain("midnight")
  })
})
