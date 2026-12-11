import type { Mood, Pose } from "./motion.js"

const NS = "http://www.w3.org/2000/svg"
const clamp = (value: number, min: number, max: number) => Math.max(min, Math.min(max, value))
const f = (value: number) => String(Math.round(value * 100) / 100)

export interface View {
  readonly apply: (pose: Pose) => void
}

interface Eye {
  readonly side: number
  readonly x: number
  readonly y: number
  readonly rx: number
  readonly ry: number
  readonly look: Element
  readonly pupil: Element | null
  readonly lids: ReadonlyArray<Element>
  readonly lows: ReadonlyArray<Element>
  readonly lash: Element | null
}

interface Ear {
  readonly el: Element
  readonly side: number
  readonly x: number
  readonly y: number
  readonly ix: number
  readonly iy: number
}

const num = (el: Element, key: string) => Number(el.getAttribute(`data-${key}`) ?? 0)

const writer = () => {
  const written = new WeakMap<Element, Record<string, string>>()
  return (el: Element | null, name: string, value: string) => {
    if (!el) return
    let slots = written.get(el)
    if (!slots) {
      slots = {}
      written.set(el, slots)
    }
    if (slots[name] === value) return
    slots[name] = value
    el.setAttribute(name, value)
  }
}

export const view = (svg: SVGSVGElement): View => (svg.querySelector('[data-part="sprite"]') ? sprites(svg) : vector(svg))

const vector = (svg: SVGSVGElement): View => {
  const all = (part: string) => [...svg.querySelectorAll(`[data-part="${part}"]`)]
  const one = (part: string) => svg.querySelector(`[data-part="${part}"]`)
  const body = one("body")
  const head = one("head")
  const face = one("face")
  const shadow = one("shadow")
  const nose = one("nose")
  const mouth = one("mouth")
  const talk = one("talk")
  const line = one("mouth-line")
  const tongue = one("tongue")
  const blush = one("blush")
  const overlay = one("overlay")
  const shapes = all("mouth-shape")
  const zzColor = overlay?.getAttribute("data-zz") ?? "#fff"
  const shadowTransform = shadow?.getAttribute("transform") ?? ""
  const shadowOpacity = Number(shadow?.getAttribute("opacity") ?? 0.4)
  const ears: Array<Ear> = all("ear").map((el) => ({
    el,
    side: num(el, "side"),
    x: num(el, "x"),
    y: num(el, "y"),
    ix: num(el, "ix"),
    iy: num(el, "iy"),
  }))
  const eyes: Array<Eye> = all("eye").map((el) => ({
    side: num(el, "side"),
    x: num(el, "x"),
    y: num(el, "y"),
    rx: num(el, "rx"),
    ry: num(el, "ry"),
    look: el.querySelector('[data-part="look"]') ?? el,
    pupil: el.querySelector('[data-part="pupil"]'),
    lids: [...el.querySelectorAll('[data-part="lid"]')],
    lows: [...el.querySelectorAll('[data-part="lid-low"]')],
    lash: el.querySelector('[data-part="lash"]'),
  }))
  const whiskers = all("whiskers").map((el) => ({ el, side: num(el, "side") }))
  let bubble: Element | null = null
  let dots: Array<Element> = []
  let zz: Array<{ el: Element; born: number; drift: number }> = []
  let nextZ = 0

  const ensureBubble = () => {
    if (bubble || !overlay) return bubble
    const g = document.createElementNS(NS, "g")
    g.innerHTML =
      '<rect x="66" y="9" width="24" height="12" rx="6" fill="#fff" opacity=".95"/><circle cx="65" cy="25" r="2.2" fill="#fff" opacity=".95"/><circle cx="62" cy="29" r="1.3" fill="#fff" opacity=".95"/>' +
      [72, 78, 84].map((x) => `<circle data-dot="" cx="${x}" cy="15" r="1.7" fill="#4b4b5a"/>`).join("")
    overlay.appendChild(g)
    bubble = g
    dots = [...g.querySelectorAll("[data-dot]")]
    return g
  }

  const set = writer()

  return {
    apply(pose) {
      const t = pose.time
      const sy = 1 + pose.squash + pose.breath * 0.012
      const sx = 1 - pose.squash * 0.55 - pose.breath * 0.004
      set(body, "transform", `translate(0 ${f(pose.hop)}) translate(50 92) scale(${sx.toFixed(4)} ${sy.toFixed(4)}) translate(-50 -92)`)
      set(shadow, "transform", `translate(0 ${f(-pose.hop)}) ${shadowTransform}`)
      set(shadow, "opacity", f(shadowOpacity * clamp(1 + pose.hop / 14, 0.4, 1)))
      set(head, "transform", `translate(${f(pose.yaw * 1.6)} ${f(pose.pitch * 1.3)}) rotate(${f(pose.roll)} 50 74)`)
      set(face, "transform", `translate(${f(pose.yaw * 2.6)} ${f(pose.pitch * 2)})`)

      for (const ear of ears) {
        const amount = pose.ears[ear.side] ?? 0
        const out = ear.side === 0 ? -1 : 1
        const bend =
          amount >= 0
            ? `rotate(${f(out * amount)} ${ear.x} ${ear.y})`
            : `translate(${ear.ix} ${ear.iy}) skewX(${f(-out * amount)}) scale(1 ${f(1 - amount * 0.006)}) translate(${-ear.ix} ${-ear.iy})`
        set(ear.el, "transform", `translate(${f(-pose.yaw * 0.8)} ${f(-pose.pitch * 0.9)}) ${bend}`)
      }

      const [gx, gy] = pose.gaze
      for (const eye of eyes) {
        const { x, y, rx, ry } = eye
        const shift = eye.pupil ? [gx * 0.9, gy * 0.7] : [gx * rx * 0.3, gy * ry * 0.2]
        set(
          eye.look,
          "transform",
          `translate(${f(shift[0] ?? 0)} ${f(shift[1] ?? 0)}) translate(${x} ${y}) scale(${f(pose.eye)}) translate(${-x} ${-y})`,
        )
        set(
          eye.pupil,
          "transform",
          `translate(${f(gx * rx * 0.38)} ${f(gy * ry * 0.3)}) translate(${x} ${y}) scale(${f(1 + pose.dilate * 0.55)} ${f(1 + pose.dilate * 0.15)}) translate(${-x} ${-y})`,
        )
        const inward = eye.side === 0 ? 1 : -1
        const upper = pose.lid
        const low = pose.low * (1 - upper * 0.6)
        const w = rx + 2.5
        const center = y - ry - 0.6 + 2 * (ry + 0.6) * upper
        const bow = ry * 0.75 * (1 - upper) * (1 - Math.min(1, Math.abs(pose.slope)) * 0.6)
        const tilt = pose.slope * ry * 1.1 * (1 - upper * 0.7)
        const yIn = center - bow + tilt
        const yOut = center - bow - tilt
        const yl = inward === 1 ? yOut : yIn
        const yr = inward === 1 ? yIn : yOut
        const ctrl = 2 * center - (yl + yr) / 2
        const top = y - ry - 6
        const lid =
          upper < 0.001 && Math.abs(tilt) < 0.05
            ? ""
            : `M${f(x - w)} ${f(top)}L${f(x + w)} ${f(top)}L${f(x + w)} ${f(yr)}Q${f(x)} ${f(ctrl)} ${f(x - w)} ${f(yl)}Z`
        for (const el of eye.lids) set(el, "d", lid)
        const lowCenter = y + ry + 0.6 - 2 * (ry + 0.6) * low
        const lowCorner = lowCenter + ry * 0.55
        const bottom = y + ry + 6
        const lowPath =
          low < 0.01
            ? ""
            : `M${f(x - w)} ${f(bottom)}L${f(x + w)} ${f(bottom)}L${f(x + w)} ${f(lowCorner)}Q${f(x)} ${f(2 * lowCenter - lowCorner)} ${f(x - w)} ${f(lowCorner)}Z`
        for (const el of eye.lows) set(el, "d", lowPath)
        if (eye.lash) {
          const closed = clamp((upper - 0.78) / 0.18, 0, 1)
          const ly = y + ry * 0.25
          const curve = (pose.sleeping ? ry * 0.28 : ry * 0.38) * pose.arc
          const lift = pose.arc < 0 ? ry * 0.35 * -pose.arc : 0
          set(
            eye.lash,
            "d",
            `M${f(x - rx * 1.05)} ${f(ly - 0.4 + lift)}Q${f(x)} ${f(ly + curve * 2 + lift)} ${f(x + rx * 1.05)} ${f(ly - 0.4 + lift)}`,
          )
          set(eye.lash, "opacity", f(closed))
        }
      }

      for (const w of whiskers) {
        const sign = w.side === 0 ? 1 : -1
        set(
          w.el,
          "transform",
          `rotate(${f(sign * (pose.whisk * 0.12 + pose.open * 5 + pose.smile * 2))} ${w.side === 0 ? 29 : 71} 67)`,
        )
      }
      const sn = pose.sniff * 0.06
      set(nose, "transform", `translate(0 ${f(-sn * 6)}) translate(50 65.6) scale(${f(1 + sn)} ${f(1 - sn * 0.5)}) translate(-50 -65.6)`)
      set(blush, "opacity", f(clamp(0.35 + pose.blush, 0, 1)))

      const { open, wide, smile } = pose
      const show = clamp((open - 0.03) / 0.07, 0, 1)
      const mood = (1 - show) * clamp((Math.abs(smile) - 0.12) / 0.2, 0, 1)
      set(talk, "opacity", f(show))
      set(mouth, "opacity", f((1 - show) * (1 - mood)))
      set(line, "opacity", f(mood))
      if (mood > 0) {
        const half = 3 + Math.abs(smile) * 1.2
        const ends = 68.9 - smile * 1.1
        set(line, "d", `M${f(50 - half)} ${f(ends)}Q50 ${f(68.9 + smile * 2.6)} ${f(50 + half)} ${f(ends)}`)
      }
      if (show > 0) {
        const half = 2.2 + wide * 3 + Math.max(0, smile) * 0.8
        const cy = 68.4 - smile * 0.9 + open * 0.4
        const by = 68.8 + open * 6.2 + Math.max(0, smile) * 0.6
        const round = half * 0.75
        const d = `M${f(50 - half)} ${f(cy)}Q50 ${f(68.1 - smile * 0.3)} ${f(50 + half)} ${f(cy)}C${f(50 + half + 0.3)} ${f(by - 1.5)} ${f(50 + round)} ${f(by)} 50 ${f(by)}C${f(50 - round)} ${f(by)} ${f(50 - half - 0.3)} ${f(by - 1.5)} ${f(50 - half)} ${f(cy)}Z`
        for (const shape of shapes) set(shape, "d", d)
        set(tongue, "cy", f(by - 0.4))
        set(tongue, "rx", f(half * 0.75))
      }

      const thought = pose.thinking ? ensureBubble() : bubble
      if (thought) {
        set(thought, "opacity", pose.thinking ? "1" : "0")
        if (pose.thinking) dots.forEach((dot, i) => set(dot, "cy", f(15 - Math.max(0, Math.sin(t * 7 - i * 0.9)) * 1.6)))
      }
      if (pose.sleeping && overlay && t >= nextZ) {
        const z = document.createElementNS(NS, "text")
        z.textContent = "z"
        z.setAttribute("font-family", "ui-rounded, system-ui, sans-serif")
        z.setAttribute("font-weight", "800")
        z.setAttribute("fill", zzColor)
        z.setAttribute("stroke", "rgba(0,0,0,.25)")
        z.setAttribute("stroke-width", ".6")
        z.setAttribute("paint-order", "stroke")
        overlay.appendChild(z)
        zz.push({ el: z, born: t, drift: (t * 7.3) % 4 - 2 })
        nextZ = t + 1.1
      }
      zz = zz.filter((z) => {
        const age = t - z.born
        if (age > 2.6 || age < 0) {
          z.el.remove()
          return false
        }
        const k = age / 2.6
        set(z.el, "x", f(64 + k * 12 + Math.sin(age * 3) * 1.5 + z.drift))
        set(z.el, "y", f(30 - k * 22))
        set(z.el, "font-size", f(6 + k * 6))
        set(z.el, "opacity", f(Math.min(1, age * 4) * (1 - k)))
        return true
      })
    },
  }
}

const poses: Record<Mood, string> = {
  idle: "idle",
  listening: "listening",
  thinking: "thinking",
  talking: "idle",
  happy: "happy",
  surprised: "surprised",
  sad: "sad",
  angry: "angry",
  sleeping: "sleeping",
}

const sprites = (svg: SVGSVGElement): View => {
  const body = svg.querySelector('[data-part="body"]')
  const frames = new Map([...svg.querySelectorAll('[data-part="sprite"]')].map((el) => [el.getAttribute("data-pose") ?? "", el]))
  let shown = "idle"
  const set = writer()
  return {
    apply(pose) {
      let name = poses[pose.mood]
      if (pose.reaction === "joy") name = "happy"
      if (pose.speaking && pose.open > 0.3) name = "talk"
      if (pose.reaction === "squeeze" || (pose.lid > 0.6 && name === "idle")) name = "blink"
      if (!frames.has(name)) name = "idle"
      if (name !== shown) {
        frames.get(shown)?.setAttribute("display", "none")
        frames.get(name)?.removeAttribute("display")
        shown = name
      }
      set(body, "transform", `translate(0 ${Math.round(pose.hop / 3.2)})`)
    },
  }
}
