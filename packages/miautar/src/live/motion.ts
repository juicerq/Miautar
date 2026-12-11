export const moods = ["idle", "listening", "thinking", "talking", "happy", "surprised", "sad", "angry", "sleeping"] as const

export type Mood = (typeof moods)[number]

interface Shape {
  readonly lid?: number
  readonly low?: number
  readonly slope?: number
  readonly arc?: number
  readonly ear?: number | readonly [number, number]
  readonly eye?: number
  readonly dilate?: number
  readonly smile?: number
  readonly open?: number
  readonly wide?: number
  readonly blush?: number
  readonly roll?: number
  readonly pitch?: number
  readonly home?: readonly [number, number]
  readonly wander?: number
  readonly breathe?: number
  readonly nod?: boolean
  readonly think?: boolean
  readonly talk?: boolean
  readonly bounce?: boolean
  readonly sleep?: boolean
}

const shapes: Record<Mood, Shape> = {
  idle: {},
  listening: { roll: 7, ear: -8, eye: 1.07, dilate: 0.25, home: [0, 0.08], wander: 0.15, nod: true },
  thinking: { roll: -6, lid: 0.22, ear: [4, -8], home: [0.7, -0.85], wander: 0.25, smile: -0.25, think: true },
  talking: { ear: -4, wander: 0.35, talk: true },
  happy: { lid: 1, arc: -1, ear: -6, smile: 1, open: 0.32, wide: 0.6, blush: 1, dilate: 0.3, bounce: true },
  surprised: { eye: 1.24, ear: -12, open: 0.5, wide: 0, dilate: -0.5, home: [0, -0.1], wander: 0.05 },
  sad: { lid: 0.3, slope: -0.75, ear: 28, pitch: 0.6, home: [0, 0.7], wander: 0.2, smile: -1, eye: 1.04 },
  angry: { lid: 0.26, slope: 0.85, low: 0.18, ear: 34, smile: -0.8, dilate: -0.4, home: [0, 0.05], wander: 0.1, pitch: -0.3 },
  sleeping: { lid: 1, ear: 12, pitch: 0.6, roll: 5, wander: 0, breathe: 2.2, sleep: true },
}

const squeeze: Shape = { lid: 1, arc: 0.2, low: 0.4, ear: 24, smile: 0.4, open: 0 }

const visemes = [
  { open: 0.85, wide: 0.45, weight: 3 },
  { open: 0.45, wide: 0.95, weight: 2 },
  { open: 0.65, wide: 0.05, weight: 2 },
  { open: 0.3, wide: 0.15, weight: 1 },
  { open: 0.05, wide: 0.5, weight: 1 },
] as const

const clamp = (value: number, min: number, max: number) => Math.max(min, Math.min(max, value))

class Spring {
  value: number
  target: number
  velocity = 0

  constructor(
    value: number,
    readonly stiffness: number,
    readonly damping: number,
  ) {
    this.value = value
    this.target = value
  }

  step(dt: number) {
    const force = this.stiffness * (this.target - this.value) - this.damping * this.velocity
    this.velocity += force * dt
    this.value += this.velocity * dt
  }
}

export interface Look {
  readonly x: number
  readonly y: number
  readonly near: boolean
}

export interface Voice {
  readonly level: number
  readonly tone: number
}

export type Reaction = "squeeze" | "joy" | null

export interface Pose {
  readonly time: number
  readonly mood: Mood
  readonly reaction: Reaction
  readonly gaze: readonly [number, number]
  readonly yaw: number
  readonly pitch: number
  readonly roll: number
  readonly ears: readonly [number, number]
  readonly lid: number
  readonly low: number
  readonly slope: number
  readonly arc: number
  readonly eye: number
  readonly dilate: number
  readonly squash: number
  readonly hop: number
  readonly breath: number
  readonly open: number
  readonly wide: number
  readonly smile: number
  readonly sniff: number
  readonly whisk: number
  readonly blush: number
  readonly speaking: boolean
  readonly thinking: boolean
  readonly sleeping: boolean
}

type Key =
  | "gx" | "gy" | "yaw" | "pitch" | "roll" | "ear0" | "ear1" | "lid" | "low" | "slope" | "arc" | "eye" | "dilate"
  | "squash" | "hop" | "open" | "wide" | "smile" | "sniff" | "whisk" | "blush"

export class Motion {
  private readonly springs: Record<Key, Spring> = {
    gx: new Spring(0, 700, 48),
    gy: new Spring(0, 700, 48),
    yaw: new Spring(0, 55, 12),
    pitch: new Spring(0, 55, 12),
    roll: new Spring(0, 45, 10),
    ear0: new Spring(0, 240, 9),
    ear1: new Spring(0, 240, 9),
    lid: new Spring(0, 520, 44),
    low: new Spring(0, 420, 40),
    slope: new Spring(0, 120, 20),
    arc: new Spring(1, 300, 30),
    eye: new Spring(1, 260, 16),
    dilate: new Spring(0, 120, 18),
    squash: new Spring(0, 320, 13),
    hop: new Spring(0, 220, 16),
    open: new Spring(0, 900, 52),
    wide: new Spring(0.5, 600, 44),
    smile: new Spring(0, 200, 26),
    sniff: new Spring(0, 700, 22),
    whisk: new Spring(0, 260, 10),
    blush: new Spring(0, 40, 12),
  }
  private current: Mood = "idle"
  private time = 0
  private blinkAt = -1
  private reactedAt = -10
  private phrase = 0
  private loud = false
  private queue: Array<{ at: number; run: () => void }> = []
  private readonly list: ReadonlyArray<Spring> = Object.values(this.springs)
  private stirred = 0
  private quiet = false
  private readonly next = { saccade: 0.4, blink: 1, twitch: 3, sniff: 6, nod: 2, syllable: 0, think: 1.5 }

  constructor(
    private readonly random: () => number = Math.random,
    private reduced = false,
  ) {
    this.next.blink = this.between(1, 3)
    this.next.twitch = this.between(2, 6)
    this.next.sniff = this.between(5, 10)
  }

  reduce(reduced: boolean) {
    this.reduced = reduced
  }

  get calm(): boolean {
    return this.quiet
  }

  private stir(seconds: number) {
    this.stirred = Math.max(this.stirred, this.time + seconds)
  }

  get mood(): Mood {
    return this.current
  }

  set(mood: Mood) {
    if (mood === this.current) return
    const was = this.current
    this.current = mood
    this.stir(1.5)
    this.next.saccade = this.time
    const s = this.springs
    if (mood === "surprised" && !this.reduced) {
      s.squash.velocity -= 1.6
      this.later(0.09, () => {
        s.squash.velocity += 3.2
        s.hop.velocity -= 45
      })
    }
    if (mood === "happy" && !this.reduced) s.hop.velocity -= 70
    if (was === "sleeping") this.blink()
  }

  blink() {
    this.blinkAt = this.time
    this.stir(0.25)
  }

  boop() {
    const s = this.springs
    this.reactedAt = this.time
    this.stir(2)
    if (this.reduced) return
    s.squash.velocity -= 2.4
    s.pitch.velocity -= 6
    s.ear0.velocity += 160
    s.ear1.velocity += 160
    s.sniff.velocity += 30
  }

  tick(dt: number, look: Look | null, voice: Voice | null): Pose {
    this.time += dt
    const t = this.time
    const s = this.springs
    const shape = shapes[this.current]
    const since = t - this.reactedAt
    const reaction: Reaction = since < 0.22 ? "squeeze" : since < 1.6 ? "joy" : null
    const base: Shape =
      reaction === null ? shape : { ...shape, ...(reaction === "joy" ? shapes.happy : squeeze) }

    if (this.queue.length > 0) {
      const due = this.queue.filter((entry) => entry.at <= t)
      if (due.length > 0) {
        this.queue = this.queue.filter((entry) => entry.at > t)
        for (const item of due) item.run()
      }
    }

    const pair = base.ear
    const earLeft = typeof pair === "number" ? pair : pair === undefined ? 0 : pair[0]
    const earRight = typeof pair === "number" ? pair : pair === undefined ? 0 : pair[1]
    s.ear0.target = earLeft - s.roll.velocity * 0.9
    s.ear1.target = earRight + s.roll.velocity * 0.9
    s.lid.target = base.lid ?? 0
    s.low.target = base.low ?? 0
    s.slope.target = base.slope ?? 0
    s.arc.target = base.arc ?? 1
    s.eye.target = base.eye ?? 1
    s.smile.target = base.smile ?? 0
    s.blush.target = base.blush ?? 0

    if (look && !base.sleep) {
      s.gx.target = clamp(look.x, -1, 1)
      s.gy.target = clamp(look.y, -1, 1) * 0.8
      s.dilate.target = (base.dilate ?? 0) + (look.near ? 0.45 : 0.1)
      if (look.near && !reaction) {
        s.low.target = Math.max(s.low.target, 0.18)
        s.smile.target = Math.max(s.smile.target, 0.4)
      }
    } else if (t >= this.next.saccade && !this.reduced) {
      const [hx, hy] = base.home ?? [0, 0]
      const spread = base.wander ?? 0.8
      const far = this.random() < 0.35
      const x = clamp(hx + (far ? this.between(-1, 1) : this.between(-0.3, 0.3)) * spread * 1.2, -1, 1)
      const y = clamp(hy + (far ? this.between(-0.7, 0.7) : this.between(-0.2, 0.2)) * spread, -1, 1)
      if (Math.hypot(x - s.gx.target, y - s.gy.target) > 0.6 && this.random() < 0.45) this.blink()
      this.stir(0.15)
      s.gx.target = x
      s.gy.target = y
      s.dilate.target = base.dilate ?? 0
      this.next.saccade = t + (base.think ? this.between(0.9, 1.8) : this.between(0.5, 2.6))
    } else if (this.reduced) {
      const [hx, hy] = base.home ?? [0, 0]
      s.gx.target = hx
      s.gy.target = hy
    }
    if (base.think && !look && t >= this.next.think) {
      s.gx.target = -s.gx.target || 0.7
      this.next.think = t + this.between(1.2, 2.2)
    }

    s.yaw.target = s.gx.target * 0.6
    s.pitch.target = (base.pitch ?? 0) + s.gy.target * 0.45
    s.roll.target = (base.roll ?? 0) + (this.reduced ? 0 : Math.sin(t * 0.45) * 1.6) + s.gx.target * 2.5

    if (base.nod && !this.reduced && t >= this.next.nod) {
      this.stir(0.3)
      s.pitch.velocity += 3.2
      this.next.nod = t + this.between(1.8, 3.4)
    }
    if (t >= this.next.blink && !base.sleep) {
      this.blink()
      if (this.random() < 0.2) this.later(0.26, () => this.blink())
      this.next.blink = t + this.between(1.8, 5.5)
    }
    if (t >= this.next.twitch && !this.reduced) {
      const ear = this.random() < 0.5 ? s.ear0 : s.ear1
      ear.velocity += this.between(180, 300) * (base.sleep ? 0.5 : 1)
      if (this.random() < 0.3) this.later(0.17, () => (ear.velocity += 200))
      this.next.twitch = t + this.between(2.5, 8)
    }
    if (t >= this.next.sniff && !base.sleep && !this.reduced) {
      s.sniff.velocity += 26
      s.whisk.velocity += 60
      this.later(0.15, () => {
        s.sniff.velocity += 24
        s.whisk.velocity += 40
      })
      this.next.sniff = t + this.between(6, 14)
    }

    const speaking = voice !== null && voice.level > 0.04
    if (speaking) {
      s.open.target = clamp(voice.level, 0, 1)
      s.wide.target = clamp(voice.tone, 0, 1)
      const loud = voice.level > 0.45
      if (loud && !this.loud && !this.reduced && this.random() < 0.35) {
        s.pitch.velocity += this.between(-1.6, 1.6)
        s.roll.velocity += this.between(-6, 6)
      }
      this.loud = loud
    } else if (base.talk) {
      this.babble(t)
    } else {
      s.open.target = base.open ?? 0
      s.wide.target = base.wide ?? 0.5
    }

    s.hop.target = base.bounce && !this.reduced ? -Math.max(0, Math.sin(t * 6.5)) * 3.2 : 0
    s.squash.target = 0
    s.sniff.target = 0
    s.whisk.target = 0
    for (const spring of this.list) spring.step(dt)

    this.quiet =
      voice === null &&
      look === null &&
      reaction === null &&
      !speaking &&
      !base.talk &&
      !base.bounce &&
      !base.think &&
      !base.sleep &&
      t >= this.stirred &&
      this.queue.length === 0 &&
      this.resting()

    const breathe = this.reduced ? 0 : Math.sin((t * Math.PI * 2) / (base.sleep ? 4.6 : 3.4)) * (base.breathe ?? 1)
    return {
      time: t,
      mood: this.current,
      reaction,
      gaze: [s.gx.value, s.gy.value],
      yaw: s.yaw.value,
      pitch: s.pitch.value,
      roll: s.roll.value,
      ears: [clamp(s.ear0.value, -22, 36), clamp(s.ear1.value, -22, 36)],
      lid: clamp(Math.max(s.lid.value, this.blinkAmount()), 0, 1),
      low: clamp(s.low.value, 0, 1),
      slope: s.slope.value,
      arc: s.arc.value,
      eye: s.eye.value,
      dilate: s.dilate.value,
      squash: s.squash.value,
      hop: s.hop.value,
      breath: breathe,
      open: clamp(s.open.value, 0, 1.1),
      wide: clamp(s.wide.value, 0, 1),
      smile: s.smile.value,
      sniff: s.sniff.value,
      whisk: s.whisk.value,
      blush: s.blush.value,
      speaking: speaking || base.talk === true,
      thinking: base.think === true,
      sleeping: base.sleep === true,
    }
  }

  private resting() {
    for (const spring of this.list) {
      if (Math.abs(spring.velocity) >= 6 || Math.abs(spring.target - spring.value) >= 4) return false
    }
    return true
  }

  private babble(t: number) {
    const s = this.springs
    if (t < this.next.syllable) return
    if (this.phrase <= 0) {
      this.phrase = Math.floor(this.between(5, 14))
      s.open.target = 0
      this.next.syllable = t + this.between(0.35, 0.8)
      if (this.random() < 0.5) this.blink()
      return
    }
    const gap = this.random() < 0.22
    const viseme = gap ? { open: 0, wide: 0.5 } : this.viseme()
    s.open.target = viseme.open * this.between(0.75, 1.05)
    s.wide.target = viseme.wide
    if (!gap && !this.reduced && this.random() < 0.18) {
      s.pitch.velocity += this.between(-1.6, 1.6)
      s.roll.velocity += this.between(-6, 6)
    }
    this.phrase--
    this.next.syllable = t + (gap ? this.between(0.06, 0.12) : this.between(0.08, 0.16))
  }

  private viseme() {
    const total = visemes.reduce((sum, v) => sum + v.weight, 0)
    let roll = this.random() * total
    for (const v of visemes) {
      roll -= v.weight
      if (roll < 0) return v
    }
    return visemes[0]
  }

  private blinkAmount() {
    if (this.blinkAt < 0) return 0
    const elapsed = this.time - this.blinkAt
    if (elapsed < 0.055) return (elapsed / 0.055) ** 2
    if (elapsed < 0.09) return 1
    const opening = (elapsed - 0.09) / 0.12
    return opening >= 1 ? 0 : (1 - opening) ** 2
  }

  private between(min: number, max: number) {
    return min + this.random() * (max - min)
  }

  private later(delay: number, run: () => void) {
    this.queue.push({ at: this.time + delay, run })
  }
}
