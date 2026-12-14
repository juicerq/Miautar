import { execFileSync } from "node:child_process"
import { mkdtempSync, rmSync, writeFileSync } from "node:fs"
import { tmpdir } from "node:os"
import { join } from "node:path"

import { describe, expect, it } from "vitest"

const src = join(import.meta.dirname, "..", "src")

const browse = (script: string): unknown => {
  const work = mkdtempSync(join(tmpdir(), "miautar-test-"))
  try {
    writeFileSync(
      join(work, "page.ts"),
      `import { live } from ${JSON.stringify(join(src, "live.ts"))}
import { shapes } from ${JSON.stringify(join(src, "core.ts"))}
const wait = (ms) => new Promise((done) => setTimeout(done, ms))
const slot = (style) => {
  const element = document.createElement("div")
  element.style.cssText = style
  document.body.append(element)
  return element
}
const result = await (async () => {${script}})()
document.body.textContent = JSON.stringify(result)
document.body.prepend("RESULT")
document.body.append("END")`,
    )
    execFileSync("bun", ["build", join(work, "page.ts"), "--format", "esm", "--outfile", join(work, "page.js")], { stdio: "ignore" })
    writeFileSync(join(work, "page.html"), `<body><script type="module" src="page.js"></script>`)
    const dom = execFileSync(
      process.env.CHROME ?? "google-chrome-stable",
      [
        "--headless=new",
        "--disable-gpu",
        "--mute-audio",
        "--allow-file-access-from-files",
        `--user-data-dir=${join(work, "profile")}`,
        "--virtual-time-budget=60000",
        "--dump-dom",
        `file://${join(work, "page.html")}`,
      ],
      { encoding: "utf8", stdio: ["ignore", "pipe", "ignore"] },
    )
    const found = /RESULT(.*)END/s.exec(dom)?.[1]
    if (found === undefined) throw new Error(`the page did not finish: ${dom.slice(0, 500)}`)
    return JSON.parse(found)
  } finally {
    rmSync(work, { recursive: true, force: true })
  }
}

describe("live avatars", { timeout: 60_000 }, () => {
  it("smiles only when a job ends, and rests after it", () => {
    const seen = browse(`
      const avatar = live(slot("width:80px"), "ada", { mood: "thinking" })
      const face = () => avatar.mood + " " + avatar.element.dataset.mood
      const seen = []
      avatar.set("idle"); seen.push(face())
      await wait(2000); seen.push(face())
      avatar.set("listening"); avatar.set("idle"); seen.push(face())
      avatar.set("thinking"); avatar.set("idle"); avatar.set("sad"); seen.push(face())
      await wait(2000); seen.push(face())
      return seen
    `)
    expect(seen).toEqual(["idle happy", "idle idle", "idle idle", "sad sad", "sad sad"])
  })

  it("takes the width of any target when no size is given", () => {
    const widths = browse(`
      return [
        ["width:90px", {}],
        ["display:flex;width:64px;align-items:center;justify-content:center", {}],
        ["display:grid;width:200px;place-items:center", {}],
        ["display:flex;width:200px", { size: 40 }],
      ].map(([style, options]) => {
        const { width, height } = live(slot(style), "ada", options).element.getBoundingClientRect()
        return [width, height]
      })
    `)
    expect(widths).toEqual([
      [90, 90],
      [64, 64],
      [200, 200],
      [40, 40],
    ])
  })

  it("names itself only when titled and refuses moods it does not have", () => {
    const seen = browse(`
      const plain = live(slot("width:80px"), "ada").element
      const titled = live(slot("width:80px"), "ada", { title: "Ada" }).element
      let message = ""
      try { live(slot("width:80px"), "ada", { mood: "talking" }) } catch (error) { message = error.name }
      return [plain.ariaHidden, titled.role, titled.ariaLabel, message]
    `)
    expect(seen).toEqual(["true", "img", "Ada", "MiautarError"])
  })

  it("moves only while it is on screen, without CSS animations that wake the page on every turn", () => {
    const seen = browse(`
      const near = live(slot("width:80px"), "ada")
      slot("height:20000px")
      const far = live(slot("width:80px"), "bento", { mood: "thinking" })
      const count = ({ element }) => {
        const running = element.shadowRoot.getAnimations()
        return [running.length, running.filter((animation) => animation instanceof CSSAnimation).length]
      }
      await wait(500)
      return [count(near), count(far)]
    `)
    expect(seen).toEqual([
      [3, 0],
      [0, 0],
    ])
  })

  it("keeps every shape inside the frame while it moves", () => {
    const room = browse(`
      const room = {}
      const figures = [28, 80].flatMap((size) => shapes.map((shape) => {
        const avatar = live(slot("width:" + size + "px;float:left"), shape, { shape, size, mood: "thinking" })
        avatar.element.style.contentVisibility = "visible"
        const root = avatar.element.shadowRoot
        const numbers = root.querySelector("clipPath path").getAttribute("d").slice(1, -1).split(" ").map(Number)
        const outline = []
        for (let i = 0; i < numbers.length; i += 2) outline.push(new DOMPoint(((numbers[i] + 50) * size) / 100, ((numbers[i + 1] + 50) * size) / 100))
        const layers = ["hop", "lift", "stance"].map((name) => root.querySelector("." + name))
        return { avatar, size, outline, layers }
      }))
      const watch = async (moment, ms) => {
        for (let t = 0; t < ms; t += 25) {
          for (const { size, outline, layers } of figures) {
            const pose = layers.reduce((matrix, layer) => {
              const { transform, transformOrigin } = getComputedStyle(layer)
              const [x, y] = transformOrigin.split(" ").map(parseFloat)
              return matrix.multiply(new DOMMatrix().translate(x, y).multiply(new DOMMatrix(transform)).translate(-x, -y))
            }, new DOMMatrix())
            for (const point of outline) {
              const { x, y } = pose.transformPoint(point)
              room[moment] = Math.min(room[moment] ?? size, x, y, size - x, size - y)
            }
          }
          await wait(25)
        }
      }
      await watch("thinking", 2000)
      for (const { avatar } of figures) avatar.set("idle")
      await watch("smile", 2000)
      for (let i = 0; i < 5; i++) {
        for (const { avatar } of figures) avatar.boop()
        await watch("boop", 750)
      }
      for (const { avatar } of figures) avatar.set("listening")
      await watch("listening", 1800)
      for (const { avatar } of figures) avatar.set("sad")
      await watch("sad", 800)
      return room
    `) as Record<string, number>
    expect(Object.keys(room)).toEqual(["thinking", "smile", "boop", "listening", "sad"])
    for (const [moment, pixels] of Object.entries(room)) expect(pixels, moment).toBeGreaterThan(0)
  })
})
