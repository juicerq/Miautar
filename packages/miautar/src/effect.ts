import { Context, Effect, Layer, Schema } from "effect"

import {
  type Identity,
  type Renderer,
  MiautarError,
  type Options,
  type TraitOverrides,
  type Traits,
  backgrounds,
  expressions,
  load,
  styles,
  traitKeys,
} from "./index.js"

export type { Identity, Options, TraitKey, TraitOverrides, Traits } from "./index.js"
export { backgrounds, expressions, generation, styles, traitKeys, traitNames, version } from "./index.js"

export class LoadError extends Schema.TaggedError<LoadError>()("LoadError", {
  message: Schema.String,
}) {}

export class RenderError extends Schema.TaggedError<RenderError>()("RenderError", {
  name: Schema.String,
  message: Schema.String,
}) {}

export const Style = Schema.Literals(styles)
export const Background = Schema.Literals(backgrounds)
export const Expression = Schema.Literals(expressions)
export type Style = typeof Style.Type
export type Background = typeof Background.Type
export type Expression = typeof Expression.Type

const TraitInput = Schema.Union([Schema.Finite, Schema.String, Schema.Boolean])

export const TraitOverridesSchema = Schema.Struct(
  Object.fromEntries(traitKeys.map((key) => [key, Schema.optionalKey(Schema.Union([TraitInput, Schema.Array(TraitInput)]))])),
) as unknown as Schema.Decoder<TraitOverrides>

export const OptionsSchema = Schema.Struct({
  style: Schema.optionalKey(Style),
  background: Schema.optionalKey(Background),
  backgroundColor: Schema.optionalKey(Schema.String.check(Schema.isPattern(/^#?([0-9a-fA-F]{3}|[0-9a-fA-F]{6})$/))),
  expression: Schema.optionalKey(Expression),
  size: Schema.optionalKey(Schema.Int.check(Schema.isBetween({ minimum: 1, maximum: 65_535 }))),
  title: Schema.optionalKey(Schema.String),
  animate: Schema.optionalKey(Schema.Boolean),
  contrast: Schema.optionalKey(Schema.Boolean),
  idPrefix: Schema.optionalKey(Schema.String),
  normalize: Schema.optionalKey(Schema.Boolean),
  hue: Schema.optionalKey(Schema.Finite),
  traits: Schema.optionalKey(TraitOverridesSchema),
})

export const decodeOptions = (input: unknown): Effect.Effect<Options, RenderError> =>
  Schema.decodeUnknownEffect(OptionsSchema)(input).pipe(
    Effect.mapError((error) => new RenderError({ name: "", message: error.message })),
  )

export class Miautar extends Context.Service<
  Miautar,
  {
    readonly svg: (name: string, options?: Options) => Effect.Effect<string, RenderError>
    readonly dataUri: (name: string, options?: Options) => Effect.Effect<string, RenderError>
    readonly traits: (name: string, identity?: Identity) => Effect.Effect<Traits, RenderError>
  }
>()("miautar/Miautar") {
  static readonly layer: Layer.Layer<Miautar, LoadError> = Layer.effect(
    Miautar,
    Effect.tryPromise({
      try: load,
      catch: (cause) => new LoadError({ message: cause instanceof Error ? cause.message : String(cause) }),
    }).pipe(Effect.map(fromRenderer)),
  )

  static readonly svg = (name: string, options?: Options) => Miautar.use((m) => m.svg(name, options))
  static readonly dataUri = (name: string, options?: Options) => Miautar.use((m) => m.dataUri(name, options))
  static readonly traits = (name: string, identity?: Identity) => Miautar.use((m) => m.traits(name, identity))
}

function fromRenderer(renderer: Renderer): Miautar["Service"] {
  const attempt =
    <A extends ReadonlyArray<unknown>, B>(f: (name: string, ...rest: A) => B) =>
    (name: string, ...rest: A): Effect.Effect<B, RenderError> =>
      Effect.try({
        try: () => f(name, ...rest),
        catch: (cause) =>
          new RenderError({ name, message: cause instanceof MiautarError ? cause.message : String(cause) }),
      })
  return {
    svg: attempt((name, options?: Options) => renderer.svg(name, options)),
    dataUri: attempt((name, options?: Options) => renderer.dataUri(name, options)),
    traits: attempt((name, identity?: Identity) => renderer.traits(name, identity)),
  }
}
