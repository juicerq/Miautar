import { type Engine, type Field, decodeBase64, instantiate } from "./engine.js"
import * as vocabulary from "./generated/vocabulary.js"
import { wasm } from "./generated/wasm.js"

export const { version, generation, shapes, hues, backgrounds, expressions } = vocabulary

export type Shape = (typeof shapes)[number]
export type Hue = (typeof hues)[number]
export type Background = (typeof backgrounds)[number]
export type Expression = (typeof expressions)[number]

export interface Identity {
  readonly normalize?: boolean
  readonly shape?: Shape
  readonly hue?: Hue
}

export interface Options extends Identity {
  readonly background?: Background
  readonly backgroundColor?: string
  readonly expression?: Expression
  readonly size?: number
  readonly title?: string
  readonly animate?: boolean
  readonly idPrefix?: string
}

export interface Traits {
  readonly shape: Shape
  readonly hue: Hue
}

export class MiautarError extends Error {
  override readonly name = "MiautarError"
}

const FIELDS = ["shape", "hue", "background", "backgroundColor", "expression", "size", "title", "animate", "idPrefix"] as const

const request = (command: string, name: string, options: Options): Array<Field> => {
  const normalize = options.normalize ?? true
  const fields: Array<Field> = [
    ["command", command],
    ["name", normalize ? name.normalize("NFC") : name],
    ["normalize", String(normalize)],
  ]
  for (const key of FIELDS) {
    const value = options[key]
    if (value !== undefined) fields.push([key, String(value)])
  }
  return fields
}

let engine: Engine | undefined

export const run = (command: string, name: string, options: Options): string => {
  engine ??= instantiate(decodeBase64(wasm))
  const reply = engine.call(request(command, name, options))
  if (!reply.ok) throw new MiautarError(reply.message)
  return reply.value
}

export const svg = (name: string, options: Options = {}): string => run("svg", name, options)

export const dataUri = (name: string, options: Options = {}): string => run("dataUri", name, options)

export const traits = (name: string, identity: Identity = {}): Traits =>
  Object.fromEntries(
    run("describe", name, identity)
      .split("\n")
      .map((line) => line.split("=")),
  )
