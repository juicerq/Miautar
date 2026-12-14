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

let sight: IntersectionObserver | undefined

const watch = () => {
  sight ??= new IntersectionObserver((entries) => {
    for (const { target, isIntersecting } of entries) target.toggleAttribute("data-away", !isIntersecting)
  })
  return sight
}

let shared: CSSStyleSheet | undefined

const sheet = () => {
  if (!shared) {
    shared = new CSSStyleSheet()
    shared.replaceSync(style)
  }
  return shared
}

const still = () => matchMedia("(prefers-reduced-motion: reduce)").matches

export const live = (target: Element, name: string, options: LiveOptions = {}): Live => {
  const { mood: first = "idle", follow: follows = true, boop: reacts = true, ...render } = options
  const rig = run("rig", name, { ...render, expression: first })
  const end = rig.indexOf("\n")

  const element = document.createElement("div")
  element.style.cssText = rig.slice(0, end)
  if (options.size !== undefined) element.style.width = `${options.size}px`
  if (options.title === undefined) {
    element.ariaHidden = "true"
  } else {
    element.role = "img"
    element.ariaLabel = options.title
  }
  element.dataset.mood = first
  element.dataset.away = ""

  const root = element.attachShadow({ mode: "open" })
  root.adoptedStyleSheets = [sheet()]
  root.innerHTML = rig.slice(end + 1)
  const part = (name: string) => root.querySelector(`.${name}`) as HTMLElement
  const body = part("hop")
  const gaze = part("gaze")
  const loops = [part("lift"), part("face")]

  let mood = first
  let smile: ReturnType<typeof setTimeout> | undefined
  let held = false

  const blend = (change: () => void) => {
    if (still()) return change()
    const pose = (node: HTMLElement) => new DOMMatrix(getComputedStyle(node).transform)
    const before = loops.map((node) => [node, pose(node)] as const)
    change()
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
    if (still()) return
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
      if (!held && !still()) look(x, y)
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
  watch().observe(element)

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
      sight?.unobserve(element)
      element.removeEventListener("click", hop)
      element.dataset.still = ""
    },
  }
}
