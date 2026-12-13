import { Effect, Schema, type Scope } from "effect"

import {
  type Identity,
  MiautarError,
  type Options,
  type Traits,
  backgrounds,
  dataUri as plainDataUri,
  expressions,
  hues,
  shapes,
  svg as plainSvg,
  traits as plainTraits,
} from "./index.js"
import { type Live, type LiveOptions, live as mount } from "./live.js"

export type { Live, LiveOptions, Mood } from "./live.js"

export type { Identity, Options, Traits } from "./index.js"
export { backgrounds, expressions, generation, hues, shapes, version } from "./index.js"

export class RenderError extends Schema.TaggedError<RenderError>()("RenderError", {
  name: Schema.String,
  message: Schema.String,
}) {}

export const Shape = Schema.Literals(shapes)
export const Hue = Schema.Literals(hues)
export const Background = Schema.Literals(backgrounds)
export const Expression = Schema.Literals(expressions)
export type Shape = typeof Shape.Type
export type Hue = typeof Hue.Type
export type Background = typeof Background.Type
export type Expression = typeof Expression.Type

export const OptionsSchema = Schema.Struct({
  shape: Schema.optionalKey(Shape),
  hue: Schema.optionalKey(Hue),
  background: Schema.optionalKey(Background),
  backgroundColor: Schema.optionalKey(Schema.String.check(Schema.isPattern(/^#?([0-9a-fA-F]{3}|[0-9a-fA-F]{6})$/))),
  expression: Schema.optionalKey(Expression),
  size: Schema.optionalKey(Schema.Int.check(Schema.isBetween({ minimum: 1, maximum: 65_535 }))),
  title: Schema.optionalKey(Schema.String),
  animate: Schema.optionalKey(Schema.Boolean),
  idPrefix: Schema.optionalKey(Schema.String),
  normalize: Schema.optionalKey(Schema.Boolean),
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
    (avatar) => Effect.sync(() => avatar.destroy()),
  )
