import { execFileSync } from "node:child_process"
import { mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs"
import { tmpdir } from "node:os"
import { dirname, join } from "node:path"
import { fileURLToPath } from "node:url"

const here = dirname(fileURLToPath(import.meta.url))
const output = join(here, "..", "..", "..", "assets", "live.webp")
const chrome = process.env.CHROME ?? "google-chrome-stable"
const work = mkdtempSync(join(tmpdir(), "miautar-live-"))

const fps = 20
const frames = 136
const columns = 8
const cell = { width: 512, height: 132 }

const page = `
import { live } from "${join(here, "..", "src", "live.ts")}"

const cast = [["ada", "idle"], ["bento", "thinking"], ["mochi", "listening"], ["otto", "sad"]]

for (let index = 0; index < ${frames}; index++) {
  const frame = document.createElement("div")
  frame.className = "frame"
  document.getElementById("grid").append(frame)
  for (const [name, mood] of cast) {
    const slot = document.createElement("div")
    frame.append(slot)
    const { element, destroy } = live(slot, name, { mood, size: 116, background: "rounded" })
    element.style.contentVisibility = "visible"
    destroy()
    delete element.dataset.still
    for (const animation of element.shadowRoot.getAnimations()) {
      animation.pause()
      animation.currentTime = (index / ${fps}) * 1000
    }
  }
}
`

writeFileSync(join(work, "page.ts"), page)
execFileSync("bun", ["build", join(work, "page.ts"), "--format", "esm", "--minify", "--outfile", join(work, "page.js")])
const script = readFileSync(join(work, "page.js"), "utf8")
const rows = Math.ceil(frames / columns)
writeFileSync(
  join(work, "sheet.html"),
  `<html><head><style>html,body{margin:0;background:transparent}#grid{display:grid;grid-template-columns:repeat(${columns},${cell.width}px)}.frame{display:flex;gap:12px;padding:8px;height:${cell.height - 16}px}</style></head><body><div id="grid"></div><script type="module">${script}</script></body></html>`,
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
