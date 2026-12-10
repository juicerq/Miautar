const NS = "http://www.w3.org/2000/svg";
const clamp = (v, a, b) => Math.max(a, Math.min(b, v));
const rand = (a, b) => a + Math.random() * (b - a);
const pick = (items) => items[Math.floor(Math.random() * items.length)];
const f = (v) => (Math.round(v * 100) / 100).toString();

class Spring {
  constructor(value, stiffness, damping) {
    this.value = value;
    this.target = value;
    this.velocity = 0;
    this.k = stiffness;
    this.c = damping;
  }
  step(dt) {
    const a = this.k * (this.target - this.value) - this.c * this.velocity;
    this.velocity += a * dt;
    this.value += this.velocity * dt;
  }
}

const MOODS = {
  idle: {},
  listening: { roll: 7, ear: -7, eye: 1.07, dilate: 0.25, home: [0, 0.08], wander: 0.15, nod: true },
  thinking: { roll: -6, lid: 0.22, ear: [4, -6], home: [0.7, -0.85], wander: 0.25, smile: -0.25, think: true },
  talking: { ear: -3, wander: 0.35, talk: true },
  happy: { lid: 1, arc: -1, ear: -6, smile: 1, open: 0.32, wide: 0.6, blush: 1, dilate: 0.3, bounce: true },
  surprised: { eye: 1.24, ear: -10, open: 0.5, wide: 0, dilate: -0.5, home: [0, -0.1], wander: 0.05 },
  sad: { lid: 0.3, slope: -0.75, ear: 28, pitch: 0.6, home: [0, 0.7], wander: 0.2, smile: -1, eye: 1.04 },
  angry: { lid: 0.26, slope: 0.85, low: 0.18, ear: 34, smile: -0.8, dilate: -0.4, home: [0, 0.05], wander: 0.1, pitch: -0.3 },
  sleeping: { lid: 1, ear: 12, pitch: 0.6, roll: 5, wander: 0, breathe: 2.2, sleep: true },
};

const VISEMES = [
  { open: 0.85, wide: 0.45, w: 3 },
  { open: 0.45, wide: 0.95, w: 2 },
  { open: 0.65, wide: 0.05, w: 2 },
  { open: 0.3, wide: 0.15, w: 1 },
  { open: 0.05, wide: 0.5, w: 1 },
];

export class Live {
  constructor(svg, options = {}) {
    this.svg = svg;
    this.interactive = options.interactive ?? true;
    this.q = (part) => [...svg.querySelectorAll(`[data-part="${part}"]`)];
    this.body = this.q("body")[0];
    this.head = this.q("head")[0];
    this.face = this.q("face")[0];
    this.shadow = this.q("shadow")[0];
    this.ears = this.q("ear").map((el) => ({ el, x: +el.dataset.x, y: +el.dataset.y, ix: +el.dataset.ix, iy: +el.dataset.iy }));
    this.eyes = this.q("eye").map((el) => ({
      el,
      side: +el.dataset.side,
      x: +el.dataset.x,
      y: +el.dataset.y,
      rx: +el.dataset.rx,
      ry: +el.dataset.ry,
      look: el.querySelector('[data-part="look"]'),
      pupil: el.querySelector('[data-part="pupil"]'),
      lids: [...el.querySelectorAll('[data-part="lid"]')],
      lows: [...el.querySelectorAll('[data-part="lid-low"]')],
      lash: el.querySelector('[data-part="lash"]'),
    }));
    this.whiskers = this.q("whiskers").map((el) => ({ el, side: +el.dataset.side }));
    this.nose = this.q("nose")[0];
    this.mouth = this.q("mouth")[0];
    this.talkGroup = this.q("talk")[0];
    this.mouthShapes = this.q("mouth-shape");
    this.tongue = this.q("tongue")[0];
    this.blushGroup = this.q("blush")[0];
    this.line = document.createElementNS(NS, "path");
    const stroke = this.mouthShapes.find((el) => el.getAttribute("stroke"));
    this.line.setAttribute("fill", "none");
    this.line.setAttribute("stroke", stroke ? stroke.getAttribute("stroke") : "#333");
    this.line.setAttribute("stroke-width", "1.15");
    this.line.setAttribute("stroke-linecap", "round");
    this.face.appendChild(this.line);
    this.overlay = document.createElementNS(NS, "g");
    svg.appendChild(this.overlay);

    const s = (v, k, d) => new Spring(v, k, d);
    this.p = {
      gx: s(0, 700, 48), gy: s(0, 700, 48),
      yaw: s(0, 55, 12), pitch: s(0, 55, 12), roll: s(0, 45, 10),
      ear0: s(0, 240, 9), ear1: s(0, 240, 9),
      lid: s(0, 520, 44), low: s(0, 420, 40), slope: s(0, 120, 20),
      eye: s(1, 260, 16), dilate: s(0, 120, 18),
      squash: s(0, 320, 13), hop: s(0, 220, 16),
      open: s(0, 900, 52), wide: s(0.5, 600, 44), smile: s(0, 200, 26),
      sniff: s(0, 700, 22), whisk: s(0, 260, 10), blush: s(0, 40, 12), arc: s(1, 300, 30),
    };
    this.blinkUntil = 0;
    this.blinkStart = 0;
    this.mood = "idle";
    this.time = 0;
    this.next = { saccade: 0.4, blink: rand(1, 3), twitch: rand(2, 6), sniff: rand(5, 10), nod: 2, syllable: 0, think: 1.5, zz: 0.5 };
    this.pointer = null;
    this.pointerAt = -10;
    this.react = null;
    this.zz = [];
    this.reduced = matchMedia("(prefers-reduced-motion: reduce)").matches;

    if (this.interactive) {
      addEventListener("pointermove", (e) => {
        this.pointer = [e.clientX, e.clientY];
        this.pointerAt = this.time;
      });
      svg.addEventListener("click", () => this.boop());
      svg.style.cursor = "pointer";
    }
    for (let i = 0; i < (options.warm ?? 0); i++) this.tick(1 / 60);
    this.last = performance.now();
    const loop = (now) => {
      const dt = Math.min(0.05, (now - this.last) / 1000);
      this.last = now;
      this.tick(dt);
      requestAnimationFrame(loop);
    };
    requestAnimationFrame(loop);
  }

  set(mood) {
    if (!MOODS[mood]) return;
    const was = this.mood;
    this.mood = mood;
    this.next.saccade = 0;
    if (mood === "surprised") {
      this.p.squash.velocity -= 1.6;
      setTimeout(() => { this.p.squash.velocity += 3.2; this.p.hop.velocity -= 45; }, 90);
    }
    if (mood === "happy") this.p.hop.velocity -= 70;
    if (was === "sleeping" && mood !== "sleeping") this.blink();
  }

  blink() {
    this.blinkStart = this.time;
    this.blinkUntil = this.time + 0.2;
  }

  boop() {
    const t = this.time;
    this.react = { start: t };
    this.p.squash.velocity -= 2.4;
    this.p.pitch.velocity -= 6;
    this.p.ear0.velocity += 160;
    this.p.ear1.velocity += 160;
    this.p.sniff.velocity += 30;
  }

  bubble() {
    if (this.bubbleEl) return this.bubbleEl;
    const g = document.createElementNS(NS, "g");
    g.innerHTML = `<rect x="66" y="9" width="24" height="12" rx="6" fill="#fff" opacity=".95"/><circle cx="65" cy="25" r="2.2" fill="#fff" opacity=".95"/><circle cx="62" cy="29" r="1.3" fill="#fff" opacity=".95"/>` +
      [72, 78, 84].map((x) => `<circle cx="${x}" cy="15" r="1.7" fill="#4b4b5a"/>`).join("");
    this.overlay.appendChild(g);
    this.bubbleEl = g;
    return g;
  }

  tick(dt) {
    this.time += dt;
    const t = this.time;
    const p = this.p;
    const m = MOODS[this.mood];
    const reacting = this.react && t - this.react.start < 1.6;
    const squeezing = this.react && t - this.react.start < 0.22;
    const after = reacting && !squeezing;
    const tracking = this.interactive && this.pointer && t - this.pointerAt < 1.4 && !m.sleep && !m.think;

    const base = { lid: 0, low: 0, slope: 0, ear: 0, eye: 1, dilate: 0, smile: 0, open: 0, wide: 0.5, blush: 0, roll: 0, pitch: 0, ...m };
    if (after) Object.assign(base, MOODS.happy);
    if (squeezing) Object.assign(base, { lid: 1, arc: 0.2, low: 0.4, ear: 24, smile: 0.4, open: 0 });

    const ears = Array.isArray(base.ear) ? base.ear : [base.ear, base.ear];
    p.ear0.target = ears[0] - p.roll.velocity * 0.9;
    p.ear1.target = ears[1] + p.roll.velocity * 0.9;
    p.lid.target = base.lid;
    p.low.target = base.low;
    p.slope.target = base.slope ?? 0;
    p.eye.target = base.eye;
    p.smile.target = base.smile;
    p.blush.target = base.blush;
    p.arc.target = base.arc ?? 1;

    if (tracking) {
      const r = this.svg.getBoundingClientRect();
      const dx = this.pointer[0] - (r.left + r.width / 2);
      const dy = this.pointer[1] - (r.top + r.height * 0.5);
      const d = Math.hypot(dx, dy) || 1;
      const reach = clamp(d / (r.width * 1.2), 0, 1);
      p.gx.target = (dx / d) * reach;
      p.gy.target = (dy / d) * reach * 0.8;
      const inside = Math.abs(dx) < r.width / 2 && Math.abs(dy) < r.height / 2;
      p.dilate.target = base.dilate + (inside ? 0.45 : 0.1);
      if (inside && !reacting) { p.low.target = Math.max(p.low.target, 0.18); p.smile.target = Math.max(p.smile.target, 0.4); }
    } else if (t > this.next.saccade && !this.reduced) {
      const [hx, hy] = base.home ?? [0, 0];
      const spread = base.wander ?? 0.8;
      const far = Math.random() < 0.35;
      const nx = clamp(hx + (far ? rand(-1, 1) : rand(-0.3, 0.3)) * spread * 1.2, -1, 1);
      const ny = clamp(hy + (far ? rand(-0.7, 0.7) : rand(-0.2, 0.2)) * spread, -1, 1);
      if (Math.hypot(nx - p.gx.target, ny - p.gy.target) > 0.6 && Math.random() < 0.45) this.blink();
      p.gx.target = nx;
      p.gy.target = ny;
      p.dilate.target = base.dilate;
      this.next.saccade = t + (m.think ? rand(0.9, 1.8) : rand(0.5, 2.6));
    }
    if (m.think && t > this.next.think) {
      p.gx.target = -p.gx.target || 0.7;
      this.next.think = t + rand(1.2, 2.2);
    }

    p.yaw.target = p.gx.target * 0.6;
    p.pitch.target = (base.pitch ?? 0) + p.gy.target * 0.45;
    p.roll.target = (base.roll ?? 0) + Math.sin(t * 0.45) * 1.6 + p.gx.target * 2.5;

    if (m.nod && t > this.next.nod) {
      p.pitch.velocity += 3.2;
      this.next.nod = t + rand(1.8, 3.4);
    }

    if (t > this.next.blink && !m.sleep) {
      this.blink();
      if (Math.random() < 0.2) setTimeout(() => this.blink(), 260);
      this.next.blink = t + rand(1.8, 5.5);
    }
    if (t > this.next.twitch && !this.reduced) {
      const ear = Math.random() < 0.5 ? p.ear0 : p.ear1;
      ear.velocity += rand(180, 300) * (m.sleep ? 0.5 : 1);
      if (Math.random() < 0.3) setTimeout(() => (ear.velocity += 200), 170);
      this.next.twitch = t + rand(2.5, 8);
    }
    if (t > this.next.sniff && !m.sleep && !this.reduced) {
      p.sniff.velocity += 26;
      p.whisk.velocity += 60;
      setTimeout(() => { p.sniff.velocity += 24; p.whisk.velocity += 40; }, 150);
      this.next.sniff = t + rand(6, 14);
    }

    if (m.talk) {
      if (t > this.next.syllable) {
        if (!this.phrase || this.phrase.left <= 0) {
          this.phrase = { left: Math.floor(rand(5, 14)) };
          p.open.target = 0;
          this.next.syllable = t + rand(0.35, 0.8);
          if (Math.random() < 0.5) this.blink();
        } else {
          const gap = Math.random() < 0.22;
          const v = gap ? { open: 0, wide: 0.5 } : this.viseme();
          p.open.target = v.open * rand(0.75, 1.05);
          p.wide.target = v.wide;
          if (!gap && Math.random() < 0.18) { p.pitch.velocity += rand(-1.6, 1.6); p.roll.velocity += rand(-6, 6); }
          this.phrase.left--;
          this.next.syllable = t + (gap ? rand(0.06, 0.12) : rand(0.08, 0.16));
        }
      }
    } else {
      p.open.target = base.open;
      p.wide.target = base.wide;
    }

    if (m.bounce && !this.reduced) p.hop.target = -Math.max(0, Math.sin(t * 6.5)) * 3.2;
    else p.hop.target = 0;
    p.squash.target = 0;
    p.sniff.target = 0;
    p.whisk.target = 0;

    for (const s of Object.values(p)) s.step(dt);
    this.draw(base);
  }

  viseme() {
    const total = VISEMES.reduce((a, v) => a + v.w, 0);
    let r = Math.random() * total;
    for (const v of VISEMES) if ((r -= v.w) < 0) return v;
    return VISEMES[0];
  }

  blinkAmount() {
    const e = this.time - this.blinkStart;
    if (this.time > this.blinkUntil + 0.05 || e < 0) return 0;
    if (e < 0.055) return (e / 0.055) ** 2;
    if (e < 0.09) return 1;
    const o = (e - 0.09) / 0.12;
    return o >= 1 ? 0 : 1 - (1 - (1 - o) ** 2) ** 1 * 1;
  }

  draw(base) {
    const p = this.p;
    const t = this.time;
    const v = (k) => p[k].value;
    const breathe = Math.sin((t * Math.PI * 2) / (base.sleep ? 4.6 : 3.4)) * (base.breathe ?? 1);
    const sy = 1 + v("squash") + breathe * 0.012;
    const sx = 1 - v("squash") * 0.55 - breathe * 0.004;
    this.body.setAttribute("transform", `translate(0 ${f(v("hop"))}) translate(50 92) scale(${f(sx * 1000) / 1000} ${f(sy * 1000) / 1000}) translate(-50 -92)`);
    if (this.shadow) {
      this.shadow.setAttribute("transform", `translate(0 ${f(2.6 - v("hop"))})`);
      this.shadow.setAttribute("opacity", f(0.4 * clamp(1 + v("hop") / 14, 0.4, 1)));
    }
    const yaw = v("yaw"), pitch = v("pitch");
    this.head.setAttribute("transform", `translate(${f(yaw * 1.6)} ${f(pitch * 1.3)}) rotate(${f(v("roll"))} 50 74)`);
    this.face.setAttribute("transform", `translate(${f(yaw * 2.6)} ${f(pitch * 2)})`);
    for (const ear of this.ears) {
      const side = ear.el.dataset.side === "0" ? -1 : 1;
      const amount = clamp(v(side === -1 ? "ear0" : "ear1"), -22, 36);
      const angle = side === -1 ? -amount : amount;
      const bend = amount >= 0
        ? `rotate(${f(angle)} ${ear.x} ${ear.y})`
        : `translate(${ear.ix} ${ear.iy}) skewX(${f(-side * amount)}) scale(1 ${f(1 - amount * 0.006)}) translate(${-ear.ix} ${-ear.iy})`;
      ear.el.setAttribute("transform", `translate(${f(-yaw * 0.8)} ${f(-pitch * 0.9)}) ${bend}`);
    }

    const blink = this.blinkAmount();
    const gx = v("gx"), gy = v("gy");
    for (const eye of this.eyes) {
      const scale = v("eye");
      const shift = eye.pupil ? [gx * 0.9, gy * 0.7] : [gx * eye.rx * 0.3, gy * eye.ry * 0.2];
      eye.look.setAttribute("transform", `translate(${f(shift[0])} ${f(shift[1])}) translate(${eye.x} ${eye.y}) scale(${f(scale * 100) / 100}) translate(${-eye.x} ${-eye.y})`);
      if (eye.pupil) {
        const d = v("dilate");
        eye.pupil.setAttribute("transform", `translate(${f(gx * eye.rx * 0.38)} ${f(gy * eye.ry * 0.3)}) translate(${eye.x} ${eye.y}) scale(${f(1 + d * 0.55)} ${f(1 + d * 0.15)}) translate(${-eye.x} ${-eye.y})`);
      }
      const inward = eye.side === 0 ? 1 : -1;
      const upper = clamp(Math.max(v("lid"), blink), 0, 1);
      const low = clamp(v("low"), 0, 1) * (1 - upper * 0.6);
      const { x, y, rx, ry } = eye;
      const w = rx + 2.5;
      const slope = v("slope") * ry * 1.1;
      const center = y - ry - 0.6 + 2 * (ry + 0.6) * upper;
      const bow = ry * 0.75 * (1 - upper) * (1 - Math.min(1, Math.abs(v("slope"))) * 0.6);
      const tilt = slope * (1 - upper * 0.7);
      const yIn = center - bow + tilt;
      const yOut = center - bow - tilt;
      const yl = inward === 1 ? yOut : yIn;
      const yr = inward === 1 ? yIn : yOut;
      const ctrl = 2 * center - (yl + yr) / 2;
      const top = y - ry - 6;
      const lidD = upper < 0.001 && Math.abs(tilt) < 0.05 ? "" : `M${f(x - w)} ${f(top)}L${f(x + w)} ${f(top)}L${f(x + w)} ${f(yr)}Q${f(x)} ${f(ctrl)} ${f(x - w)} ${f(yl)}Z`;
      for (const l of eye.lids) l.setAttribute("d", lidD);
      const lowCenter = y + ry + 0.6 - 2 * (ry + 0.6) * low;
      const lowCorner = lowCenter + ry * 0.55;
      const lowCtrl = 2 * lowCenter - lowCorner;
      const bottom = y + ry + 6;
      const lowD = low < 0.01 ? "" : `M${f(x - w)} ${f(bottom)}L${f(x + w)} ${f(bottom)}L${f(x + w)} ${f(lowCorner)}Q${f(x)} ${f(lowCtrl)} ${f(x - w)} ${f(lowCorner)}Z`;
      for (const l of eye.lows) l.setAttribute("d", lowD);
      const closed = clamp((upper - 0.78) / 0.18, 0, 1);
      const ly = y + ry * 0.25;
      const arc = p.arc.value;
      const curve = (base.sleep ? ry * 0.28 : ry * 0.38) * arc;
      const lift = arc < 0 ? ry * 0.35 * -arc : 0;
      eye.lash.setAttribute("d", `M${f(x - rx * 1.05)} ${f(ly - 0.4 + lift)}Q${f(x)} ${f(ly + curve * 2 + lift)} ${f(x + rx * 1.05)} ${f(ly - 0.4 + lift)}`);
      eye.lash.setAttribute("opacity", f(closed));
    }

    for (const w of this.whiskers) {
      const sign = w.side === 0 ? 1 : -1;
      const ax = w.side === 0 ? 29 : 71;
      w.el.setAttribute("transform", `rotate(${f(sign * (v("whisk") * 0.12 + v("open") * 5 + v("smile") * 2))} ${ax} 67)`);
    }
    const sn = v("sniff") * 0.06;
    this.nose.setAttribute("transform", `translate(0 ${f(-sn * 6)}) translate(50 65.6) scale(${f(1 + sn)} ${f(1 - sn * 0.5)}) translate(-50 -65.6)`);
    if (this.blushGroup) this.blushGroup.setAttribute("opacity", f(clamp(0.35 + v("blush"), 0, 1)));

    const open = clamp(v("open"), 0, 1.1), wide = clamp(v("wide"), 0, 1), smile = v("smile");
    const show = clamp((open - 0.03) / 0.07, 0, 1);
    const mood = (1 - show) * clamp((Math.abs(smile) - 0.12) / 0.2, 0, 1);
    this.talkGroup.setAttribute("opacity", f(show));
    this.mouth.setAttribute("opacity", f((1 - show) * (1 - mood)));
    this.line.setAttribute("opacity", f(mood));
    if (mood > 0) {
      const half = 3 + Math.abs(smile) * 1.2;
      const ends = 68.9 - smile * 1.1;
      const ctrl = 68.9 + smile * 2.6;
      this.line.setAttribute("d", `M${f(50 - half)} ${f(ends)}Q50 ${f(ctrl)} ${f(50 + half)} ${f(ends)}`);
    }
    if (show > 0) {
      const half = 2.2 + wide * 3 + Math.max(0, smile) * 0.8;
      const cy = 68.4 - smile * 0.9 + open * 0.4;
      const by = 68.8 + open * 6.2 + Math.max(0, smile) * 0.6;
      const L = [50 - half, cy], R = [50 + half, cy];
      const round = half * 0.75;
      const d = `M${f(L[0])} ${f(L[1])}Q50 ${f(68.1 - smile * 0.3)} ${f(R[0])} ${f(R[1])}C${f(R[0] + 0.3)} ${f(by - 1.5)} ${f(50 + round)} ${f(by)} 50 ${f(by)}C${f(50 - round)} ${f(by)} ${f(L[0] - 0.3)} ${f(by - 1.5)} ${f(L[0])} ${f(L[1])}Z`;
      for (const s of this.mouthShapes) s.setAttribute("d", d);
      this.tongue.setAttribute("cy", f(by - 0.4));
      this.tongue.setAttribute("rx", f(half * 0.75));
    }

    const bubble = base.think ? this.bubble() : this.bubbleEl;
    if (bubble) {
      bubble.setAttribute("opacity", base.think ? "1" : "0");
      if (base.think) [...bubble.querySelectorAll("circle")].slice(2).forEach((c, i) => c.setAttribute("cy", f(15 - Math.max(0, Math.sin(t * 7 - i * 0.9)) * 1.6)));
    }
    if (base.sleep && t > this.next.zz) {
      const z = document.createElementNS(NS, "text");
      z.textContent = "z";
      z.setAttribute("font-family", "ui-rounded, system-ui, sans-serif");
      z.setAttribute("font-weight", "800");
      z.setAttribute("fill", "#fff");
      z.setAttribute("stroke", "rgba(0,0,0,.25)");
      z.setAttribute("stroke-width", ".6");
      z.setAttribute("paint-order", "stroke");
      this.overlay.appendChild(z);
      this.zz.push({ el: z, born: t, dx: rand(-2, 2) });
      this.next.zz = t + 1.1;
    }
    this.zz = this.zz.filter((z) => {
      const age = t - z.born;
      if (age > 2.6) { z.el.remove(); return false; }
      const k = age / 2.6;
      z.el.setAttribute("x", f(64 + k * 12 + Math.sin(age * 3) * 1.5 + z.dx));
      z.el.setAttribute("y", f(30 - k * 22));
      z.el.setAttribute("font-size", f(6 + k * 6));
      z.el.setAttribute("opacity", f(Math.min(1, age * 4) * (1 - k)));
      return true;
    });
  }
}
