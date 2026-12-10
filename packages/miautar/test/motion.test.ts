import { describe, expect, it } from "vitest"

import { Motion, type Pose, moods } from "../src/live/motion.js"

const seeded = (seed: number) => {
  let a = seed
  return () => {
    a = (a + 0x6d2b79f5) | 0
    let t = Math.imul(a ^ (a >>> 15), 1 | a)
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296
  }
}

const run = (motion: Motion, seconds: number, step: (pose: Pose, i: number) => void = () => {}) => {
  let pose = motion.tick(0, null, null)
  for (let i = 0; i < seconds * 60; i++) {
    pose = motion.tick(1 / 60, null, null)
    step(pose, i)
  }
  return pose
}

describe("live motion", () => {
  it("publishes the moods the view understands", () => {
    expect(moods).toEqual(["idle", "listening", "thinking", "talking", "happy", "surprised", "sad", "angry", "sleeping"])
  })

  it("is deterministic for a given random source", () => {
    const a = run(new Motion(seeded(3)), 5)
    const b = run(new Motion(seeded(3)), 5)
    expect(a).toEqual(b)
  })

  it("blinks on its own while idle", () => {
    let blinks = 0
    let closed = false
    run(new Motion(seeded(9)), 20, (pose) => {
      if (pose.lid > 0.9 && !closed) blinks++
      closed = pose.lid > 0.9
    })
    expect(blinks).toBeGreaterThanOrEqual(3)
  })

  it("settles each mood into its face", () => {
    const settle = (mood: (typeof moods)[number]) => {
      const motion = new Motion(seeded(1))
      motion.set(mood)
      return run(motion, 2.5)
    }
    const sleeping = settle("sleeping")
    expect(sleeping.lid).toBeGreaterThan(0.95)
    expect(sleeping.sleeping).toBe(true)
    const happy = settle("happy")
    expect(happy.arc).toBeLessThan(-0.8)
    expect(happy.smile).toBeGreaterThan(0.8)
    expect(settle("sad").slope).toBeLessThan(-0.5)
    expect(settle("angry").slope).toBeGreaterThan(0.5)
    expect(settle("angry").ears[0]).toBeGreaterThan(20)
    expect(settle("listening").ears[0]).toBeLessThan(0)
    expect(settle("surprised").eye).toBeGreaterThan(1.15)
    expect(settle("thinking").thinking).toBe(true)
  })

  it("opens the mouth with the voice and closes it in silence", () => {
    const motion = new Motion(seeded(4))
    let pose = motion.tick(0, null, null)
    for (let i = 0; i < 30; i++) pose = motion.tick(1 / 60, null, { level: 0.9, tone: 0.2 })
    expect(pose.open).toBeGreaterThan(0.6)
    expect(pose.speaking).toBe(true)
    for (let i = 0; i < 30; i++) pose = motion.tick(1 / 60, null, { level: 0, tone: 0 })
    expect(pose.open).toBeLessThan(0.1)
  })

  it("babbles while talking without a voice", () => {
    const motion = new Motion(seeded(5))
    motion.set("talking")
    let widest = 0
    run(motion, 4, (pose) => {
      widest = Math.max(widest, pose.open)
    })
    expect(widest).toBeGreaterThan(0.4)
  })

  it("winces and then cheers when booped", () => {
    const motion = new Motion(seeded(6))
    run(motion, 1)
    motion.boop()
    const reactions: Array<Pose["reaction"]> = []
    run(motion, 2, (pose) => reactions.push(pose.reaction))
    expect(reactions[0]).toBe("squeeze")
    expect(reactions).toContain("joy")
    expect(reactions.at(-1)).toBe(null)
  })

  it("looks where it is told", () => {
    const motion = new Motion(seeded(7))
    let pose = motion.tick(0, null, null)
    for (let i = 0; i < 40; i++) pose = motion.tick(1 / 60, { x: 1, y: 0, near: false }, null)
    expect(pose.gaze[0]).toBeGreaterThan(0.9)
    expect(pose.yaw).toBeGreaterThan(0.3)
  })

  it("keeps still when motion is reduced", () => {
    const motion = new Motion(seeded(8), true)
    motion.set("happy")
    let moved = 0
    run(motion, 4, (pose) => {
      moved = Math.max(moved, Math.abs(pose.hop), Math.abs(pose.gaze[0]), Math.abs(pose.breath))
    })
    expect(moved).toBeLessThan(0.01)
  })
})
