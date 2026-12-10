import { execFileSync } from "node:child_process"
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs"
import { dirname, join } from "node:path"
import { gzipSync } from "node:zlib"
import { fileURLToPath } from "node:url"

import { instantiate } from "../src/engine.js"

const here = dirname(fileURLToPath(import.meta.url))
const root = join(here, "..", "..", "..")
const generated = join(here, "..", "src", "generated")
const built = join(root, "target", "wasm32-unknown-unknown", "wasm", "miautar_wasm.wasm")
const optimized = join(root, "target", "wasm32-unknown-unknown", "wasm", "miautar_wasm.opt.wasm")

execFileSync("cargo", ["build", "--profile", "wasm", "--target", "wasm32-unknown-unknown", "-p", "miautar-wasm"], {
  cwd: root,
  stdio: "inherit",
})

const features = [
  "--enable-bulk-memory",
  "--enable-nontrapping-float-to-int",
  "--enable-sign-ext",
  "--enable-mutable-globals",
  "--enable-multivalue",
  "--enable-reference-types",
]
execFileSync("wasm-opt", ["-Oz", ...features, "--strip-debug", "--strip-producers", built, "-o", optimized], {
  stdio: "inherit",
})

const bytes = new Uint8Array(readFileSync(optimized))
const module = new WebAssembly.Module(bytes)
const imports = WebAssembly.Module.imports(module)
if (imports.length > 0) {
  throw new Error(`the core must not import anything, found: ${imports.map((i) => `${i.module}.${i.name}`).join(", ")}`)
}

const engine = await instantiate(bytes)
const reply = engine.call([["command", "vocabulary"]])
if (!reply.ok) throw new Error(reply.message)
const entries = new Map(
  reply.value
    .trim()
    .split("\n")
    .map((line) => {
      const at = line.indexOf("=")
      return [line.slice(0, at), line.slice(at + 1)] as const
    }),
)
const list = (key: string) => {
  const value = entries.get(key)
  if (value === undefined) throw new Error(`vocabulary is missing ${key}`)
  return value === "" ? [] : value.split(",")
}
const literal = (values: ReadonlyArray<string>) => `[${values.map((v) => JSON.stringify(v)).join(", ")}]`
const traitKeys = [...entries.keys()].filter((key) => key.startsWith("trait.")).map((key) => key.slice(6))

const vocabulary = [
  `export const version = ${JSON.stringify(entries.get("version"))}`,
  `export const generation = ${Number(entries.get("generation"))}`,
  `export const styles = ${literal(list("style"))} as const`,
  `export const backgrounds = ${literal(list("background"))} as const`,
  `export const expressions = ${literal(list("expression"))} as const`,
  `export const traits = {`,
  ...traitKeys.map((key) => `  ${JSON.stringify(key)}: ${literal(list(`trait.${key}`))},`),
  `} as const`,
  "",
].join("\n")

if (!existsSync(generated)) mkdirSync(generated, { recursive: true })
writeFileSync(join(generated, "vocabulary.ts"), vocabulary)
writeFileSync(join(generated, "wasm.ts"), `export const wasm: string = ${JSON.stringify(Buffer.from(bytes).toString("base64"))}\n`)

const gzipped = gzipSync(bytes, { level: 9 }).length
console.log(`miautar core: ${bytes.length} bytes, ${gzipped} gzipped, ${imports.length} imports`)
