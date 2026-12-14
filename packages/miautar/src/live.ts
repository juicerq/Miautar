import { type Expression, type Options, expressions, run } from "./core.js"
import { style } from "./live/style.js"

export const moods = expressions
export type Mood = Expression

export interface LiveOptions extends Omit<Options, "expression" | "animate" | "idPrefix"> {
  readonly mood?: Mood
  readonly follow?: boolean
  readonly boop?: boolean
}

export interface Live {
  readonly element: HTMLElement
  readonly mood: Mood
  readonly set: (mood: Mood) => void
  readonly boop: () => void
  readonly look: (x: number, y: number) => void
  readonly release: () => void
  readonly destroy: () => void
}

interface Follower {
  readonly element: HTMLElement
  readonly look: (x: number, y: number) => void
  readonly rest: () => void
}

const SMILE = 1600
const ATTENTION = 1400

const followers = new Set<Follower>()
let attention: ReturnType<typeof setTimeout> | undefined

const onPointer = (event: PointerEvent) => {
  const seen = [...followers].map((follower) => [follower, follower.element.getBoundingClientRect()] as const)
  for (const [follower, box] of seen) {
    const x = event.clientX - (box.left + box.width / 2)
    const y = event.clientY - (box.top + box.height / 2)
    const distance = Math.max(Math.hypot(x, y), box.width * 1.2)
    follower.look(x / distance, y / distance)
  }
  clearTimeout(attention)
  attention = setTimeout(() => {
    for (const follower of followers) follower.rest()
  }, ATTENTION)
}

const follow = (follower: Follower) => {
  if (followers.size === 0) addEventListener("pointermove", onPointer, { passive: true })
  followers.add(follower)
}

const unfollow = (follower: Follower) => {
  followers.delete(follower)
  if (followers.size > 0) return
  removeEventListener("pointermove", onPointer)
  clearTimeout(attention)
}

interface Stage {
  readonly element: HTMLElement
  readonly root: ShadowRoot
  visible: boolean
  loops: readonly Animation[]
}

const score = ({ root }: Stage) =>
  root
    .getAnimations()
    .filter((animation) => animation instanceof CSSAnimation)
    .map(({ effect }) => effect as KeyframeEffect)
    .map((effect) => ({ target: effect.target as Element, keyframes: effect.getKeyframes() as Keyframe[], timing: effect.getTiming() }))

const play = (stages: readonly Stage[]) => {
  for (const stage of stages) {
    for (const loop of stage.loops) loop.cancel()
    stage.loops = []
  }
  const seen = stages.filter((stage) => stage.visible)
  for (const { element } of seen) delete element.dataset.still
  const scores = seen.map((stage) => [stage, score(stage)] as const)
  for (const { element } of seen) element.dataset.still = ""
  for (const [stage, loops] of scores) {
    stage.loops = loops.map(({ target, keyframes, timing }) => target.animate(keyframes, timing))
  }
}

const watched = new Map<Element, Stage>()
let observer: IntersectionObserver | undefined

const watch = (stage: Stage) => {
  observer ??= new IntersectionObserver((entries) => {
    const changed = new Set<Stage>()
    for (const { target, isIntersecting } of entries) {
      const stage = watched.get(target)
      if (!stage) continue
      stage.visible = isIntersecting
      changed.add(stage)
    }
    play([...changed])
  })
  watched.set(stage.element, stage)
  observer.observe(stage.element)
}

const unwatch = ({ element }: Stage) => {
  watched.delete(element)
  observer?.unobserve(element)
}

interface Rig {
  readonly properties: string
  readonly layers: DocumentFragment
}

const RIGS = 128
const rigs = new Map<string, Rig>()

const rigOf = (name: string, options: Options): Rig => {
  const key = JSON.stringify([name, options])
  const known = rigs.get(key)
  if (known) return known
  const markup = run("rig", name, options)
  const end = markup.indexOf("\n")
  const template = document.createElement("template")
  template.innerHTML = markup.slice(end + 1)
  const rig = { properties: markup.slice(0, end), layers: template.content }
  if (rigs.size === RIGS) rigs.clear()
  rigs.set(key, rig)
  return rig
}

let shared: CSSStyleSheet | undefined

const sheet = () => {
  if (!shared) {
    shared = new CSSStyleSheet()
    shared.replaceSync(style)
  }
  return shared
}

export const live = (target: Element, name: string, options: LiveOptions = {}): Live => {
  const { mood: first = "idle", follow: follows = true, boop: reacts = true, ...render } = options
  const { properties, layers } = rigOf(name, { ...render, expression: first })

  const element = document.createElement("div")
  element.style.cssText = properties
  if (options.size !== undefined) element.style.width = `${options.size}px`
  if (options.title === undefined) {
    element.ariaHidden = "true"
  } else {
    element.role = "img"
    element.ariaLabel = options.title
  }
  element.dataset.mood = first
  element.dataset.still = ""

  const root = element.attachShadow({ mode: "open" })
  root.adoptedStyleSheets = [sheet()]
  root.append(document.importNode(layers, true))
  const part = (name: string) => root.querySelector(`.${name}`) as HTMLElement
  const body = part("hop")
  const gaze = part("gaze")
  const calm = matchMedia("(prefers-reduced-motion: reduce)")
  const posed = [part("lift"), part("face")]
  const stage: Stage = { element, root, visible: false, loops: [] }
  const replay = () => play([stage])

  let mood = first
  let smile: ReturnType<typeof setTimeout> | undefined
  let held = false

  const blend = (change: () => void) => {
    if (calm.matches) return change()
    const pose = (node: HTMLElement) => new DOMMatrix(getComputedStyle(node).transform)
    const before = posed.map((node) => [node, pose(node)] as const)
    change()
    replay()
    for (const [node, from] of before) {
      const gap = from.multiply(pose(node).inverse())
      node.parentElement?.animate([{ transform: String(gap) }, { transform: "none" }], {
        duration: 320,
        easing: "ease-out",
        composite: "add",
      })
    }
  }

  const hop = () => {
    if (calm.matches) return
    body.animate(
      [
        { transform: "none" },
        { transform: "scale(1.05, 0.92)", offset: 0.22 },
        { transform: "translateY(-4%) scale(0.98, 1)", offset: 0.52 },
        { transform: "scale(1.03, 0.97)", offset: 0.8 },
        { transform: "none" },
      ],
      { duration: 700, easing: "cubic-bezier(0.3, 0, 0.3, 1)", composite: "add" },
    )
  }

  const show = (next: Mood) => {
    if (element.dataset.mood === next) return
    blend(() => {
      element.dataset.mood = next
    })
    if (next === "happy") hop()
  }

  const look = (x: number, y: number) => {
    if (!("gazing" in element.dataset)) {
      blend(() => {
        element.dataset.gazing = ""
      })
    }
    gaze.style.transform = `translate(${(x * 7).toFixed(1)}%, ${(y * 5).toFixed(1)}%)`
  }

  const rest = () => {
    if (!("gazing" in element.dataset)) return
    blend(() => {
      delete element.dataset.gazing
    })
    gaze.style.transform = ""
  }

  const follower: Follower = {
    element,
    look: (x, y) => {
      if (!held && !calm.matches) look(x, y)
    },
    rest: () => {
      if (!held) rest()
    },
  }
  if (follows) follow(follower)
  if (reacts) {
    element.addEventListener("click", hop)
    element.style.cursor = "pointer"
  }

  target.replaceChildren(element)
  watch(stage)
  calm.addEventListener("change", replay)

  return {
    element,
    get mood() {
      return mood
    },
    set: (next) => {
      if (next === mood) return
      const finished = mood === "thinking" && next === "idle"
      mood = next
      clearTimeout(smile)
      show(finished ? "happy" : next)
      if (finished) smile = setTimeout(() => show("idle"), SMILE)
    },
    boop: hop,
    look: (x, y) => {
      held = true
      look(Math.max(-1, Math.min(1, x)), Math.max(-1, Math.min(1, y)))
    },
    release: () => {
      held = false
      rest()
    },
    destroy: () => {
      clearTimeout(smile)
      unfollow(follower)
      unwatch(stage)
      calm.removeEventListener("change", replay)
      for (const loop of stage.loops) loop.pause()
      element.removeEventListener("click", hop)
    },
  }
}
