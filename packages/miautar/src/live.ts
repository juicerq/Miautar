import { MiautarError, type Options, run } from "./core.js"
import { type Look, type Mood, Motion, moods, type Pose, type Voice } from "./live/motion.js"
import { type View, view } from "./live/view.js"

export { moods, type Mood }

export interface LiveOptions extends Omit<Options, "expression" | "animate"> {
  readonly mood?: Mood
  readonly follow?: boolean
  readonly boop?: boolean
  readonly ambientFps?: number
}

export type VoiceSource = HTMLMediaElement | MediaStream | AudioNode

export interface Live {
  readonly svg: SVGSVGElement
  readonly mood: Mood
  readonly set: (mood: Mood) => void
  readonly boop: () => void
  readonly look: (x: number, y: number) => void
  readonly release: () => void
  readonly speak: (level: number, tone?: number) => void
  readonly voice: (source: VoiceSource) => () => void
  readonly destroy: () => void
}

interface Listener {
  readonly analyser: AnalyserNode
  readonly samples: Float32Array<ArrayBuffer>
  readonly spectrum: Uint8Array<ArrayBuffer>
  readonly rate: number
}

interface Instance {
  readonly svg: SVGSVGElement
  readonly motion: Motion
  readonly view: View
  readonly follow: boolean
  readonly gap: number
  readonly phase: number
  slot: number
  visible: boolean
  until: number
  engaged: number
  held: Pose | null
  rect: DOMRect | null
  manual: { x: number; y: number } | null
  spoken: { level: number; tone: number; at: number } | null
  listener: Listener | null
}

const TRACK = 1400
const SETTLE = 2500
const TAIL = 1500
const GOLDEN = (Math.sqrt(5) - 1) / 2

const active = new Set<Instance>()
const pointer = { x: 0, y: 0, at: -Infinity }
let frame = 0
let last = 0
let stale = true
let attached = false
let media: MediaQueryList | null = null
let born = 0

const reducing = () => media?.matches ?? false

const needs = (instance: Instance, now: number) => {
  if (!instance.visible) return false
  if (!reducing() || instance.listener || now < instance.until) return true
  return instance.follow && now - pointer.at < TRACK + SETTLE
}

const interactive = (instance: Instance, now: number) =>
  instance.listener !== null ||
  instance.manual !== null ||
  now < instance.engaged ||
  (instance.follow && now - pointer.at < TRACK + TAIL)

const pending = (now: number) => {
  for (const instance of active) if (needs(instance, now)) return true
  return false
}

const wake = () => {
  if (frame || !attached) return
  const now = performance.now()
  if (!pending(now)) return
  last = now
  frame = requestAnimationFrame(loop)
}

const engage = (instance: Instance) => {
  instance.engaged = performance.now() + TAIL
  touch(instance)
}

const touch = (instance: Instance) => {
  instance.until = performance.now() + SETTLE
  wake()
}

const markStale = () => {
  stale = true
}

const onPointer = (event: PointerEvent) => {
  pointer.x = event.clientX
  pointer.y = event.clientY
  pointer.at = performance.now()
  wake()
}

const onReduced = () => {
  const reduced = reducing()
  for (const instance of active) {
    instance.motion.reduce(reduced)
    instance.until = performance.now() + SETTLE
  }
  wake()
}

const attach = () => {
  if (attached) return
  attached = true
  media ??= typeof matchMedia === "function" ? matchMedia("(prefers-reduced-motion: reduce)") : null
  media?.addEventListener("change", onReduced)
  addEventListener("pointermove", onPointer, { passive: true })
  addEventListener("scroll", markStale, { passive: true, capture: true })
  addEventListener("resize", markStale, { passive: true })
}

const detach = () => {
  if (!attached) return
  attached = false
  cancelAnimationFrame(frame)
  frame = 0
  media?.removeEventListener("change", onReduced)
  removeEventListener("pointermove", onPointer)
  removeEventListener("scroll", markStale, { capture: true })
  removeEventListener("resize", markStale)
}

const hear = (listener: Listener): Voice => {
  const { analyser, samples, spectrum, rate } = listener
  analyser.getFloatTimeDomainData(samples)
  analyser.getByteFrequencyData(spectrum)
  let energy = 0
  for (const sample of samples) energy += sample * sample
  const rms = Math.sqrt(energy / samples.length)
  const binHz = rate / 2 / spectrum.length
  let weighted = 0
  let total = 0
  for (let i = 1; i < spectrum.length && i * binHz < 4000; i++) {
    const v = spectrum[i] ?? 0
    weighted += v * i * binHz
    total += v
  }
  const centroid = total > 0 ? weighted / total : 0
  return {
    level: Math.max(0, Math.min(1, (rms - 0.015) * 7)),
    tone: Math.max(0, Math.min(1, (centroid - 500) / 1800)),
  }
}

const slotOf = (instance: Pick<Instance, "gap" | "phase">, now: number) => Math.floor((now - instance.phase) / instance.gap)

const due = (instance: Instance, now: number) => {
  const slot = slotOf(instance, now)
  if (slot === instance.slot) return false
  instance.slot = slot
  return true
}

const flush = (instance: Instance, pose: Pose) => {
  instance.held = null
  instance.view.apply(pose)
}

function loop(now: number) {
  const dt = Math.min(0.05, Math.max(0, (now - last) / 1000))
  last = now
  const tracking = now - pointer.at < 1400
  for (const instance of active) {
    if (!needs(instance, now)) {
      if (instance.held && instance.visible && (instance.gap === 0 || due(instance, now))) flush(instance, instance.held)
      continue
    }
    let look: Look | null = null
    if (instance.manual) {
      look = { x: instance.manual.x, y: instance.manual.y, near: false }
    } else if (instance.follow && tracking) {
      if (stale || !instance.rect) instance.rect = instance.svg.getBoundingClientRect()
      const r = instance.rect
      const dx = pointer.x - (r.left + r.width / 2)
      const dy = pointer.y - (r.top + r.height / 2)
      const distance = Math.hypot(dx, dy) || 1
      const reach = Math.min(1, distance / (r.width * 1.2))
      look = {
        x: (dx / distance) * reach,
        y: (dy / distance) * reach,
        near: Math.abs(dx) < r.width / 2 && Math.abs(dy) < r.height / 2,
      }
    }
    let voice: Voice | null = null
    if (instance.listener) voice = hear(instance.listener)
    else if (instance.spoken && now - instance.spoken.at < 250) voice = instance.spoken
    const pose = instance.motion.tick(dt, look, voice)
    if (instance.gap > 0 && !interactive(instance, now) && !due(instance, now)) {
      instance.held = pose
      continue
    }
    flush(instance, pose)
  }
  if (!pending(now)) {
    for (const instance of active) if (instance.held && instance.visible) flush(instance, instance.held)
  }
  if (tracking) stale = false
  frame = pending(now) ? requestAnimationFrame(loop) : 0
}

const sources = new WeakMap<HTMLMediaElement, MediaElementAudioSourceNode>()

export const live = (target: Element, name: string, options: LiveOptions = {}): Live => {
  const { mood, follow, boop, ambientFps, ...render } = options
  target.innerHTML = run("svg", name, render, [["rig", "true"]])
  const svg = target.querySelector("svg")
  if (!svg) throw new MiautarError("the core returned no svg")
  attach()
  const motion = new Motion(Math.random, reducing())
  if (mood) motion.set(mood)
  const gap = ambientFps === undefined ? 1000 / 30 : ambientFps > 0 && Number.isFinite(ambientFps) ? 1000 / ambientFps : 0
  const phase = ((born++ * GOLDEN) % 1) * gap
  const instance: Instance = {
    svg,
    motion,
    view: view(svg),
    follow: follow ?? true,
    gap,
    phase,
    slot: gap > 0 ? slotOf({ gap, phase }, performance.now()) : 0,
    visible: true,
    until: 0,
    engaged: 0,
    held: null,
    rect: null,
    manual: null,
    spoken: null,
    listener: null,
  }
  const observer =
    typeof IntersectionObserver === "function"
      ? new IntersectionObserver((entries) => {
          for (const entry of entries) instance.visible = entry.isIntersecting
          instance.rect = null
          if (instance.visible) touch(instance)
        })
      : null
  observer?.observe(svg)
  const onClick = () => {
    motion.boop()
    engage(instance)
  }
  if (boop ?? true) {
    svg.addEventListener("click", onClick)
    svg.style.cursor = "pointer"
  }
  let unlisten: (() => void) | null = null
  active.add(instance)
  touch(instance)

  const voice = (source: VoiceSource) => {
    unlisten?.()
    let context: BaseAudioContext
    let node: AudioNode
    let owned: AudioContext | null = null
    if (source instanceof AudioNode) {
      context = source.context
      node = source
    } else if (source instanceof MediaStream) {
      owned = new AudioContext()
      context = owned
      node = owned.createMediaStreamSource(source)
    } else {
      let element = sources.get(source)
      if (!element) {
        const shared = new AudioContext()
        element = shared.createMediaElementSource(source)
        element.connect(shared.destination)
        sources.set(source, element)
      }
      context = element.context
      node = element
    }
    if (context instanceof AudioContext && context.state === "suspended") void context.resume()
    const analyser = context.createAnalyser()
    analyser.fftSize = 1024
    analyser.smoothingTimeConstant = 0.5
    node.connect(analyser)
    instance.listener = {
      analyser,
      samples: new Float32Array(analyser.fftSize),
      spectrum: new Uint8Array(analyser.frequencyBinCount),
      rate: context.sampleRate,
    }
    const release = () => {
      node.disconnect(analyser)
      instance.listener = null
      void owned?.close()
      unlisten = null
      engage(instance)
    }
    unlisten = release
    engage(instance)
    return release
  }

  return {
    svg,
    get mood() {
      return motion.mood
    },
    set: (next) => {
      motion.set(next)
      touch(instance)
    },
    boop: onClick,
    look: (x, y) => {
      instance.manual = { x, y }
      engage(instance)
    },
    release: () => {
      instance.manual = null
      engage(instance)
    },
    speak: (level, tone = 0.5) => {
      instance.spoken = { level, tone, at: performance.now() }
      engage(instance)
    },
    voice,
    destroy: () => {
      unlisten?.()
      observer?.disconnect()
      svg.removeEventListener("click", onClick)
      active.delete(instance)
      if (active.size === 0) detach()
    },
  }
}
