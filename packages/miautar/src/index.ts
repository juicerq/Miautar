import { type Engine, type Field, decodeBase64, decodeNumber, encodeNumber, instantiate } from "./engine.js"
import * as vocabulary from "./generated/vocabulary.js"
import { wasm } from "./generated/wasm.js"

export const { version, generation, styles, backgrounds, expressions } = vocabulary

export type Style = (typeof styles)[number]
export type Background = (typeof backgrounds)[number]
export type Expression = (typeof expressions)[number]

type Vocabulary = typeof vocabulary.traits

export type TraitKey = keyof Vocabulary
export const traitKeys = Object.keys(vocabulary.traits) as ReadonlyArray<TraitKey>
export const traitNames = vocabulary.traits

export type TraitValue<K extends TraitKey> = Vocabulary[K] extends readonly ["yes", "no"]
  ? boolean | number
  : Vocabulary[K] extends readonly []
    ? number
    : Vocabulary[K][number] | number

export type TraitOverrides = {
  readonly [K in TraitKey]?: TraitValue<K> | ReadonlyArray<TraitValue<K>>
}

export type Fur = Vocabulary["fur"][number]
export type Pattern = Vocabulary["pattern"][number]
export type Ears = Vocabulary["ears"][number]
export type EyeStyle = Vocabulary["eyes"][number]
export type IrisColor = Vocabulary["iris"][number]
export type Nose = Vocabulary["nose"][number]
export type Mouth = Vocabulary["mouth"][number]

export interface Identity {
  readonly normalize?: boolean
  readonly hue?: number
  readonly traits?: TraitOverrides
}

export interface Options extends Identity {
  readonly style?: Style
  readonly background?: Background
  readonly backgroundColor?: string
  readonly expression?: Expression
  readonly size?: number
  readonly title?: string
  readonly animate?: boolean
  readonly contrast?: boolean
  readonly idPrefix?: string
}

export interface Traits {
  readonly hue: number
  readonly fur: Fur
  readonly pattern: Pattern
  readonly ears: Ears
  readonly eyes: EyeStyle
  readonly iris: readonly [IrisColor, IrisColor]
  readonly nose: Nose
  readonly mouth: Mouth
  readonly whiskers: boolean
  readonly blush: boolean
}

export interface Renderer {
  readonly svg: (name: string, options?: Options) => string
  readonly dataUri: (name: string, options?: Options) => string
  readonly traits: (name: string, identity?: Identity) => Traits
}

export class MiautarError extends Error {
  override readonly name = "MiautarError"
}

const token = (value: string | number | boolean): string => {
  if (typeof value === "boolean") return value ? "yes" : "no"
  if (typeof value === "number") return encodeNumber(value)
  return value
}

const request = (command: string, name: string, options: Options): Array<Field> => {
  const normalize = options.normalize ?? true
  const fields: Array<Field> = [
    ["command", command],
    ["name", normalize ? name.normalize("NFC") : name],
  ]
  if (!normalize) fields.push(["normalize", "false"])
  if (options.hue !== undefined) fields.push(["hue", encodeNumber(options.hue)])
  for (const [key, value] of Object.entries(options.traits ?? {})) {
    if (value === undefined) continue
    const values = Array.isArray(value) ? value : [value]
    fields.push([`trait.${key}`, values.map(token).join(",")])
  }
  if (options.style !== undefined) fields.push(["style", options.style])
  if (options.background !== undefined) fields.push(["background", options.background])
  if (options.backgroundColor !== undefined) fields.push(["backgroundColor", options.backgroundColor])
  if (options.expression !== undefined) fields.push(["expression", options.expression])
  if (options.size !== undefined) fields.push(["size", String(options.size)])
  if (options.title !== undefined) fields.push(["title", options.title])
  if (options.animate !== undefined) fields.push(["animate", String(options.animate)])
  if (options.contrast !== undefined) fields.push(["contrast", String(options.contrast)])
  if (options.idPrefix !== undefined) fields.push(["idPrefix", options.idPrefix])
  return fields
}

const parseTraits = (text: string): Traits => {
  const entries = new Map(
    text.split("\n").map((line) => {
      const at = line.indexOf("=")
      return [line.slice(0, at), line.slice(at + 1)] as const
    }),
  )
  const get = (key: string) => entries.get(key) ?? ""
  const [left, right] = get("iris").split(",")
  return {
    hue: decodeNumber(get("hue")),
    fur: get("fur") as Fur,
    pattern: get("pattern") as Pattern,
    ears: get("ears") as Ears,
    eyes: get("eyes") as EyeStyle,
    iris: [left as IrisColor, right as IrisColor],
    nose: get("nose") as Nose,
    mouth: get("mouth") as Mouth,
    whiskers: get("whiskers") === "true",
    blush: get("blush") === "true",
  }
}

export const fromEngine = (engine: Engine): Renderer => {
  const run = (command: string, name: string, options: Options) => {
    const reply = engine.call(request(command, name, options))
    if (!reply.ok) throw new MiautarError(reply.message)
    return reply.value
  }
  return {
    svg: (name, options = {}) => run("svg", name, options),
    dataUri: (name, options = {}) => run("dataUri", name, options),
    traits: (name, identity = {}) => parseTraits(run("describe", name, identity)),
  }
}

let loading: Promise<Renderer> | undefined

export const load = (): Promise<Renderer> => {
  loading ??= instantiate(decodeBase64(wasm)).then(fromEngine)
  return loading
}
