import { MiautarError, type Options, run } from "./core.js"
import { type Look, type Mood, Motion, moods, type Voice } from "./live/motion.js"
import { type View, view } from "./live/view.js"

export { moods, type Mood }

export interface LiveOptions extends Omit<Options, "expression" | "animate"> {
  readonly mood?: Mood
  readonly follow?: boolean
  readonly boop?: boolean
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
  visible: boolean
  rect: DOMRect | null
  manual: { x: number; y: number } | null
  spoken: { level: number; tone: number; at: number } | null
  listener: Listener | null
}

const active = new Set<Instance>()
const pointer = { x: 0, y: 0, at: -Infinity }
let frame = 0
let last = 0
let stale = true

const markStale = () => {
  stale = true
}

const onPointer = (event: PointerEvent) => {
  pointer.x = event.clientX
  pointer.y = event.clientY
  pointer.at = performance.now()
}

const start = () => {
  if (frame) return
  addEventListener("pointermove", onPointer, { passive: true })
  addEventListener("scroll", markStale, { passive: true, capture: true })
  addEventListener("resize", markStale, { passive: true })
  last = performance.now()
  frame = requestAnimationFrame(loop)
}

const stop = () => {
  cancelAnimationFrame(frame)
  frame = 0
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

function loop(now: number) {
  const dt = Math.min(0.05, Math.max(0, (now - last) / 1000))
  last = now
  const tracking = now - pointer.at < 1400
  for (const instance of active) {
    if (!instance.visible) continue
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
    instance.view.apply(instance.motion.tick(dt, look, voice))
  }
  stale = false
  frame = requestAnimationFrame(loop)
}

const sources = new WeakMap<HTMLMediaElement, MediaElementAudioSourceNode>()

export const live = (target: Element, name: string, options: LiveOptions = {}): Live => {
  const { mood, follow, boop, ...render } = options
  target.innerHTML = run("svg", name, render, [["rig", "true"]])
  const svg = target.querySelector("svg")
  if (!svg) throw new MiautarError("the core returned no svg")
  const reduced = typeof matchMedia === "function" && matchMedia("(prefers-reduced-motion: reduce)").matches
  const motion = new Motion(Math.random, reduced)
  if (mood) motion.set(mood)
  const instance: Instance = {
    svg,
    motion,
    view: view(svg),
    follow: follow ?? true,
    visible: true,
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
        })
      : null
  observer?.observe(svg)
  const onClick = () => motion.boop()
  if (boop ?? true) {
    svg.addEventListener("click", onClick)
    svg.style.cursor = "pointer"
  }
  let detach: (() => void) | null = null
  active.add(instance)
  start()

  const voice = (source: VoiceSource) => {
    detach?.()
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
      detach = null
    }
    detach = release
    return release
  }

  return {
    svg,
    get mood() {
      return motion.mood
    },
    set: (next) => motion.set(next),
    boop: () => motion.boop(),
    look: (x, y) => {
      instance.manual = { x, y }
    },
    release: () => {
      instance.manual = null
    },
    speak: (level, tone = 0.5) => {
      instance.spoken = { level, tone, at: performance.now() }
    },
    voice,
    destroy: () => {
      detach?.()
      observer?.disconnect()
      svg.removeEventListener("click", onClick)
      active.delete(instance)
      if (active.size === 0) stop()
    },
  }
}
