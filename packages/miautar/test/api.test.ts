import { describe, expect, it } from "vitest"

import { MiautarError, expressions, styles, svg, traitKeys, traitNames, traits } from "../src/index.js"

describe("plain API", () => {
  it("renders the same name to the same bytes", () => {
    expect(svg("alain@example.com")).toBe(svg("alain@example.com"))
    expect(svg("alain")).not.toBe(svg("alaim"))
  })

  it("treats names a human considers equal as equal", () => {
    expect(svg("  Alain@Example.com ")).toBe(svg("alain@example.com"))
    expect(svg("café")).toBe(svg("café"))
    expect(svg("ABC", { normalize: false })).not.toBe(svg("abc", { normalize: false }))
  })

  it("accepts trait names, booleans and positions", () => {
    const cat = traits("luna", { traits: { fur: "ginger", whiskers: true, "eye.size": 0.9, eyes: ["iris", "round"] } })
    expect(cat.fur).toBe("ginger")
    expect(cat.whiskers).toBe(true)
    expect(["iris", "round"]).toContain(cat.eyes)
  })

  it("keeps unpinned traits as the name chose them", () => {
    const free = traits("toby")
    const pinned = traits("toby", { traits: { fur: "snow" } })
    expect(pinned.fur).toBe("snow")
    expect({ ...pinned, fur: free.fur }).toEqual(free)
  })

  it("renders every style and expression", () => {
    for (const style of styles) {
      for (const expression of expressions) {
        const avatar = svg("nina", { style, expression })
        expect(avatar.startsWith("<svg") && avatar.endsWith("</svg>")).toBe(true)
      }
    }
  })

  it("rejects what the core does not understand", () => {
    expect(() => svg("x", { style: "neon" as never })).toThrow(MiautarError)
    expect(() => svg("x", { backgroundColor: "blue" })).toThrow(/invalid color/)
    expect(() => svg("x", { traits: { fur: "banana" as never } })).toThrow(/banana/)
    expect(() => svg("x", { traits: { nope: 1 } as never })).toThrow(/unknown trait/)
    expect(() => svg("x", { size: 12.5 })).toThrow(/size/)
  })

  it("survives hostile numbers", () => {
    expect(() => svg("x", { hue: Number.NaN })).toThrow(/finite/)
    const avatar = svg("x", { traits: { "eye.size": 7, "ear.height": -3 } })
    expect(avatar).not.toMatch(/NaN|Infinity/)
  })

  it("publishes the vocabulary the core was built with", () => {
    expect(traitKeys).toContain("fur")
    expect(traitNames.fur).toContain("midnight")
  })
})
