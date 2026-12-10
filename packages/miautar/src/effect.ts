import { Effect, Schema, type Scope } from "effect"

import {
  type Identity,
  MiautarError,
  type Options,
  type TraitOverrides,
  type Traits,
  backgrounds,
  dataUri as plainDataUri,
  expressions,
  styles,
  svg as plainSvg,
  traitKeys,
  traits as plainTraits,
} from "./index.js"
import { type Live, type LiveOptions, live as mount } from "./live.js"

export type { Live, LiveOptions, Mood } from "./live.js"

export type { Identity, Options, TraitKey, TraitOverrides, Traits } from "./index.js"
export { backgrounds, expressions, generation, styles, traitKeys, traitNames, version } from "./index.js"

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
  mixed: Schema.optionalKey(Schema.Boolean),
  hue: Schema.optionalKey(Schema.Finite),
  traits: Schema.optionalKey(TraitOverridesSchema),
})

export const decodeOptions = (input: unknown): Effect.Effect<Options, RenderError> =>
  Schema.decodeUnknownEffect(OptionsSchema)(input).pipe(
    Effect.mapError((error) => new RenderError({ name: "", message: error.message })),
  )

const attempt =
  <A extends ReadonlyArray<unknown>, B>(f: (name: string, ...rest: A) => B) =>
  (name: string, ...rest: A): Effect.Effect<B, RenderError> =>
    Effect.try({
      try: () => f(name, ...rest),
      catch: (cause) => new RenderError({ name, message: cause instanceof MiautarError ? cause.message : String(cause) }),
    })

export const svg: (name: string, options?: Options) => Effect.Effect<string, RenderError> = attempt(plainSvg)

export const dataUri: (name: string, options?: Options) => Effect.Effect<string, RenderError> = attempt(plainDataUri)

export const traits: (name: string, identity?: Identity) => Effect.Effect<Traits, RenderError> = attempt(plainTraits)

export const live = (target: Element, name: string, options?: LiveOptions): Effect.Effect<Live, RenderError, Scope.Scope> =>
  Effect.acquireRelease(
    Effect.try({
      try: () => mount(target, name, options),
      catch: (cause) => new RenderError({ name, message: cause instanceof MiautarError ? cause.message : String(cause) }),
    }),
    (cat) => Effect.sync(() => cat.destroy()),
  )
