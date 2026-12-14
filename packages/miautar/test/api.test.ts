import { describe, expect, it } from "vitest"

import { MiautarError, backgrounds, expressions, hues, shapes, svg, traits } from "../src/index.js"

describe("plain API", () => {
  it("gives a name the same face every time", () => {
    expect(svg("ada@example.com")).toBe(svg("ada@example.com"))
    expect(svg("ada")).not.toBe(svg("adb"))
  })

  it("treats names a person considers equal as equal", () => {
    expect(svg("  Ada@Example.com ")).toBe(svg("ada@example.com"))
    expect(svg("café")).toBe(svg("café"))
    expect(svg("ABC", { normalize: false })).not.toBe(svg("abc", { normalize: false }))
  })

  it("locks the shape or the color and leaves the other to the name", () => {
    const free = traits("ada")
    expect(traits("ada", { shape: "star" })).toEqual({ ...free, shape: "star" })
    expect(traits("ada", { hue: "pink" })).toEqual({ ...free, hue: "pink" })
  })

  it("renders every value it lists", () => {
    for (const shape of shapes) expect(traits("ada", { shape }).shape).toBe(shape)
    for (const hue of hues) expect(traits("ada", { hue }).hue).toBe(hue)
    for (const background of backgrounds) {
      for (const expression of expressions) expect(svg("ada", { background, expression })).toMatch(/^<svg.*<\/svg>$/)
    }
  })

  it("rejects what the core does not understand", () => {
    expect(() => svg("ada", { hue: "neon" as never })).toThrow(MiautarError)
    expect(() => svg("ada", { backgroundColor: "blue" })).toThrow(/invalid color/)
    expect(() => svg("ada", { size: 12.5 })).toThrow(/size/)
    expect(() => svg("ada", { style: "clay" } as never)).toThrow(/unknown field `style`/)
  })
})
