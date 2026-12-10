import { execFileSync } from "node:child_process"
import { mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs"
import { tmpdir } from "node:os"
import { dirname, join } from "node:path"
import { fileURLToPath } from "node:url"

const here = dirname(fileURLToPath(import.meta.url))
const output = join(here, "..", "..", "..", "assets", "live.webp")
const chrome = process.env.CHROME ?? "google-chrome-stable"
const work = mkdtempSync(join(tmpdir(), "miautar-live-"))

const fps = 15
const frames = 120
const columns = 8
const cell = { width: 384, height: 132 }

const page = `
import { run } from "${join(here, "..", "src", "core.ts")}"
import { Motion } from "${join(here, "..", "src", "live", "motion.ts")}"
import { view } from "${join(here, "..", "src", "live", "view.ts")}"

const seeded = (seed) => {
  let a = seed
  return () => {
    a = (a + 0x6d2b79f5) | 0
    let t = Math.imul(a ^ (a >>> 15), 1 | a)
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296
  }
}

const cats = [
  { name: "miautar", options: { hue: 292 }, script: [[0, "idle"], [1.6, "listening"], [3.2, "thinking"], [4.8, "talking"], [6.6, "boop"]] },
  { name: "bento", options: { style: "clay" }, script: [[0, "idle"], [1.2, "happy"], [2.8, "idle"], [4.2, "surprised"], [5.4, "sleeping"]] },
  { name: "nina", options: { mixed: true }, script: [[0, "talking"], [2.4, "idle"], [3.4, "angry"], [4.8, "sad"], [6.4, "happy"]] },
]

const grid = document.getElementById("grid")
for (let f = 0; f < ${frames}; f++) {
  const frame = document.createElement("div")
  frame.className = "frame"
  grid.appendChild(frame)
  cats.forEach((cat, c) => {
    const slot = document.createElement("div")
    slot.innerHTML = run("svg", cat.name, { background: "rounded", ...cat.options }, [["rig", "true"]])
    frame.appendChild(slot)
    const motion = new Motion(seeded(20 + c))
    const events = cat.script.map(([at, what]) => [Math.round(at * 60), what])
    const steps = Math.round((f / ${fps}) * 60)
    let pose = motion.tick(0, null, null)
    for (let i = 0; i <= steps; i++) {
      for (const [at, what] of events) if (at === i) what === "boop" ? motion.boop() : motion.set(what)
      pose = motion.tick(1 / 60, null, null)
    }
    view(slot.querySelector("svg")).apply(pose)
  })
}
`

writeFileSync(join(work, "page.ts"), page)
execFileSync("bun", ["build", join(work, "page.ts"), "--format", "esm", "--minify", "--outfile", join(work, "page.js")])
const script = readFileSync(join(work, "page.js"), "utf8")
const rows = Math.ceil(frames / columns)
writeFileSync(
  join(work, "sheet.html"),
  `<html><head><style>html,body{margin:0;background:transparent}#grid{display:grid;grid-template-columns:repeat(${columns},${cell.width}px)}.frame{display:flex;gap:12px;padding:6px;width:${cell.width - 12}px;height:${cell.height - 12}px}.frame svg{width:116px;height:116px;display:block;overflow:visible}</style></head><body><div id="grid"></div><script type="module">${script}</script></body></html>`,
)

execFileSync(chrome, [
  "--headless=new",
  "--disable-gpu",
  "--hide-scrollbars",
  "--default-background-color=00000000",
  "--virtual-time-budget=20000",
  `--window-size=${columns * cell.width},${rows * cell.height}`,
  `--screenshot=${join(work, "sheet.png")}`,
  `file://${join(work, "sheet.html")}`,
])
execFileSync("magick", [join(work, "sheet.png"), "-crop", `${cell.width}x${cell.height}`, "+repage", join(work, "frame_%03d.png")])
const pictures = readdirSync(work)
  .filter((file) => file.startsWith("frame_"))
  .sort()
  .slice(0, frames)
  .map((file) => join(work, file))
execFileSync("magick", ["-delay", String(Math.round(100 / fps)), "-loop", "0", ...pictures, "-quality", "68", "-define", "webp:method=6", output])
rmSync(work, { recursive: true, force: true })
console.log(`wrote ${output}`)
