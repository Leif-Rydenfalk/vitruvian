// Sound for "Merge the rules, not the buildings". Written, not sampled.
//
// One pulse at 100 bpm, so every cut in the film lands on a beat. The castle
// is heard on the left and the villa on the right; when a rule is settled the
// sound comes to the middle. The code's word is the loudest thing in it, the
// nine quick cuts are a machine, and the building arrives one storey a note.

export const rate = 44100
const TAU = Math.PI * 2

// the film's own clock, in seconds
const T = { impact: 1.2, books: 2.4, agree: 4.8, add: 6.6, move: 8.4, meet: 10.8, room: 13.2, law: 15.0, slam: 16.2, ways: 16.8, grow: 19.8, town: 25.2 }

export async function render(duration) {
  const n = Math.ceil(duration * rate)
  const L = new Float32Array(n)
  const R = new Float32Array(n)

  let seed = 20261223 >>> 0
  const noise = () => { seed = (seed * 1664525 + 1013904223) >>> 0; return (seed / 2147483648) - 1 }

  const put = (at, dur, fn, pan = 0) => {
    const a = Math.max(0, Math.round(at * rate))
    const b = Math.min(n, Math.round((at + dur) * rate))
    const gl = Math.sqrt((1 - pan) / 2) * 1.414
    const gr = Math.sqrt((1 + pan) / 2) * 1.414
    for (let i = a; i < b; i++) {
      const s = fn((i - a) / rate)
      L[i] += s * gl
      R[i] += s * gr
    }
  }
  const fade = (t, len, inn = 0.3, out = 0.6) => Math.min(1, t / inn, (len - t) / out)

  // ---- the floor under everything: a low open fifth that breathes
  put(0, duration, t => {
    const grow = Math.min(1, t / 2.0) * (t > T.slam - 0.1 && t < T.ways ? 0.22 : 1)
    const swell = 0.55 + 0.45 * Math.sin(t * 0.33)
    const lift = t > T.grow ? 1 + 0.5 * Math.min(1, (t - T.grow) / 4) : 1
    const tail = t > duration - 1.6 ? Math.max(0, (duration - t) / 1.6) : 1
    return (
      Math.sin(TAU * 55 * t) * 0.17 +
      Math.sin(TAU * 55.2 * t + 1.1) * 0.12 +
      Math.sin(TAU * 82.4 * t) * 0.065 * swell +
      Math.sin(TAU * 110 * t + 0.4) * 0.03 * swell
    ) * grow * lift * tail
  })

  // ---- air
  let airLo = 0
  put(0, duration, t => {
    airLo += (noise() - airLo) * 0.06
    const k = t < T.impact ? 0.5 + t * 0.6 : t < T.slam ? 0.5 : t < T.ways ? 0.3 : 1.0
    return airLo * 0.085 * k
  })

  // ---- the two plates rushing in, and the crash
  const rush = (at, pan) => {
    let lo = 0
    put(at, 1.3, t => {
      lo += (noise() - lo) * (0.02 + 0.12 * t)
      const e = Math.pow(Math.min(1, t / 1.15), 2.4)
      return lo * 0.9 * e + Math.sin(TAU * (60 + 220 * t * t) * t) * 0.06 * e
    }, pan)
  }
  rush(0.0, -0.75)
  rush(0.1, 0.75)

  const crash = (at, gain) => {
    let lo = 0, mid = 0
    put(at, 3.4, t => {
      lo += (noise() - lo) * 0.035
      mid += (noise() - mid) * 0.35
      const body = Math.sin(TAU * (54 + 150 * Math.exp(-t * 16)) * t) * Math.exp(-t * 2.3)
      const hit = (lo * 2.2 + mid * 0.5) * Math.exp(-t * 7)
      const ring = Math.sin(TAU * 96 * t) * Math.exp(-t * 1.5) * 0.3
      return (body * 0.85 + hit * 0.8 + ring) * gain
    })
  }
  crash(T.impact, 0.84)

  // ---- the voices of the two books, and the pin that settles a rule
  const stone = (at, gain = 1) => {
    let lo = 0
    put(at, 0.6, t => {
      lo += (noise() - lo) * 0.09
      return (Math.sin(TAU * (118 + 90 * Math.exp(-t * 30)) * t) * Math.exp(-t * 11) + lo * 1.1 * Math.exp(-t * 26)) * 0.55 * gain
    }, -0.6)
  }
  const glass = (at, gain = 1, pan = 0.6) => {
    put(at, 1.4, t => {
      const e = Math.exp(-t * 4.2)
      return (Math.sin(TAU * 1318 * t) * 0.5 + Math.sin(TAU * 1760 * t) * 0.3 + Math.sin(TAU * 2637 * t) * 0.16) * e * 0.22 * gain
    }, pan)
  }
  const paper = (at, gain = 1, pan = 0) => {
    let hi = 0, last = 0
    put(at, 0.45, t => {
      const w = noise()
      hi = w - last + hi * 0.72
      last = w
      return hi * 0.5 * Math.exp(-t * 13) * (0.4 + 0.6 * Math.min(1, t * 24)) * gain
    }, pan)
  }
  const tick = (at, gain = 1, pan = 0) => {
    put(at, 0.5, t => {
      const e = Math.exp(-t * 26)
      return (Math.sin(TAU * 880 * t) * 0.5 + Math.sin(TAU * 1760 * t) * 0.25 + noise() * 0.5) * e * 0.3 * gain
    }, pan)
  }
  const kick = (at, gain = 1) => {
    put(at, 0.42, t => Math.sin(TAU * (46 + 80 * Math.exp(-t * 34)) * t) * Math.exp(-t * 9.5) * 0.5 * gain)
  }

  // ---- the swarm of rules: many small papers crossing the frame
  for (let i = 0; i < 26; i++) {
    const at = T.books + 0.15 + (i / 26) * 1.9 + (i % 3) * 0.02
    paper(at, 0.22 + (i % 4) * 0.04, i % 2 ? 0.7 - (i / 26) * 1.4 : -0.7 + (i / 26) * 1.4)
  }
  tick(T.agree - 0.6, 0.8)

  // ---- the pulse through the argument
  for (let b = 4; b < 27; b++) {
    const at = b * 0.6
    kick(at, b % 3 === 0 ? 0.95 : 0.5)
    if (b % 3 === 0) paper(at + 0.005, 0.45, (b % 6 === 0 ? -1 : 1) * 0.35)
  }

  // ---- the six decisions
  const beats = [
    { at: T.agree, till: T.add, kind: 'agree' },
    { at: T.add, till: T.move, kind: 'add' },
    { at: T.move, till: T.meet, kind: 'move' },
    { at: T.meet, till: T.room, kind: 'meet' },
    { at: T.room, till: T.law, kind: 'room' },
    { at: T.law, till: T.ways, kind: 'law' },
  ]
  beats.forEach((b, i) => {
    const d = b.till - b.at
    paper(b.at, 0.9, 0)
    stone(b.at + 0.36, 0.9)
    if (b.kind !== 'add') glass(b.at + 0.5, 0.9)
    const m1 = b.kind === 'law' ? 1.1 : d - 0.72
    if (b.kind === 'agree') {
      // water: a slow fill
      let lo = 0
      put(b.at + 0.8, 1.2, t => { lo += (noise() - lo) * 0.02; return lo * 0.5 * Math.min(1, t / 0.4) * Math.max(0, 1 - t / 1.2) })
    }
    if (b.kind === 'move') {
      put(b.at + m1 - 0.3, 1.0, t => Math.sin(TAU * (900 + 900 * Math.min(1, t / 0.7)) * t) * Math.exp(-t * 3.4) * 0.1, 0.45)
    }
    if (b.kind === 'meet') {
      // the section opening
      let lo = 0
      put(b.at + 0.8, 1.1, t => { lo += (noise() - lo) * 0.09; return lo * 0.4 * Math.min(1, t / 0.25) * Math.max(0, 1 - t / 1.1) }, -0.2)
    }
    if (b.kind !== 'law') tick(b.at + m1 + 0.1, 1.0)
    void i
  })

  // ---- the code speaks
  crash(T.slam, 1.3)
  put(T.slam, 0.9, t => (Math.sin(TAU * 220 * t) * 0.4 + Math.sin(TAU * 329.6 * t) * 0.25) * Math.exp(-t * 3.2) * 0.2)
  tick(T.slam, 1.2)

  // ---- nine other ways: a machine, one stab a card
  const each = (T.grow - T.ways) / 9
  for (let i = 0; i < 9; i++) {
    const at = T.ways + i * each
    const f = [196, 220, 262, 294, 330, 392, 440, 494, 587][i]
    put(at, each * 1.4, t => {
      const e = Math.exp(-t * 11)
      return (Math.sin(TAU * f * t) * 0.6 + Math.sin(TAU * f * 2.01 * t) * 0.2 + noise() * 0.25 * Math.exp(-t * 40)) * e * 0.3
    }, (i % 3 - 1) * 0.5)
    kick(at, 0.55)
  }

  // ---- the building, one note a storey
  const stack = [110, 164.81, 220, 246.94, 329.63]
  stack.forEach((f, i) => {
    const at = T.grow + i * 0.6
    const len = duration - at
    put(at, len, t => {
      const e = fade(t, len, 1.1, 2.2)
      const vib = 1 + 0.0016 * Math.sin(TAU * (0.7 + i * 0.13) * t)
      return (Math.sin(TAU * f * vib * t) + Math.sin(TAU * f * 2 * vib * t + 0.6) * 0.18) * 0.05 * e
    }, (i % 2 ? 1 : -1) * 0.3)
  })
  let gLo = 0
  put(T.grow, 4.6, t => {
    gLo += (noise() - gLo) * 0.025
    return gLo * 1.25 * Math.min(1, t / 0.7) * Math.max(0, 1 - t / 4.4)
  })
  for (let i = 0; i < 7; i++) {
    const at = T.grow + 0.2 + i * 0.62
    stone(at, 0.32 + i * 0.05)
    glass(at + 0.06, 0.3 + i * 0.05, i % 2 ? 0.4 : -0.4)
  }
  kick(T.grow, 1.0)

  // ---- the town, and the last word
  kick(T.town, 0.9)
  put(T.town, duration - T.town, t => {
    const len = duration - T.town
    const e = fade(t, len, 1.0, 1.8)
    return (Math.sin(TAU * 554.37 * t) * 0.45 + Math.sin(TAU * 659.26 * t) * 0.28) * Math.exp(-t * 0.4) * 0.05 * e
  })
  glass(duration - 2.3, 1.1, 0)
  tick(T.town, 0.6)

  for (let i = 0; i < n; i++) {
    L[i] = Math.tanh(L[i] * 0.85)
    R[i] = Math.tanh(R[i] * 0.85)
  }
  return [L, R]
}
