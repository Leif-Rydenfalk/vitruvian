// Sound for "Do not mix buildings. Mix their rules.". Written, not sampled.
//
// A machine, not a room. 150 bpm, a hard click on every cut, a square bass
// that walks under the data, one stab per card, and a riser into the only
// moment with any air in it: the real building. The hook is the click track
// itself — the film is cut to it, frame for frame.

export const rate = 44100

const TAU = Math.PI * 2

export async function render(duration) {
  const n = Math.ceil(duration * rate)
  const L = new Float32Array(n)
  const R = new Float32Array(n)

  let seed = 777313 >>> 0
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
  const fade = (t, len, inn = 0.3, out = 0.6) => Math.max(0, Math.min(1, t / inn, (len - t) / out))
  const sq = (f, t) => (Math.sin(TAU * f * t) >= 0 ? 1 : -1)

  const BEAT = 0.4          // 150 bpm
  const REAL = 9.2, END = 12.4

  // ---- the floor: one low note that steps up twice
  put(0, duration, t => {
    const f = t < 6.4 ? 49 : t < REAL ? 55 : 61.74
    const grow = Math.min(1, t / 0.4)
    const tail = Math.max(0, Math.min(1, (duration - t) / 1.6))
    const duck = t > REAL && t < REAL + 0.5 ? 0.4 : 1
    return (Math.sin(TAU * f * t) * 0.22 + Math.sin(TAU * f * 2 * t + 0.7) * 0.05) * grow * tail * duck
  })

  // ---- a square pulse that walks under the data
  put(2.0, REAL - 2.0, t => {
    const at = t % BEAT
    const env = Math.exp(-at * 13) * (1 - Math.min(1, at / BEAT) * 0.2)
    const step = Math.floor(t / BEAT) % 4
    const f = [98, 98, 116.5, 87.3][step]
    return sq(f, t) * env * 0.085
  })

  // ---- the click track: the film is cut to this
  const click = (at, gain = 1, pan = 0) => {
    put(at, 0.14, t => {
      const e = Math.exp(-t * 90)
      return (noise() * 0.8 + Math.sin(TAU * 2200 * t) * 0.4) * e * 0.3 * gain
    }, pan)
  }
  const kick = (at, gain = 1) => {
    put(at, 0.4, t => Math.sin(TAU * (50 + 92 * Math.exp(-t * 36)) * t) * Math.exp(-t * 11) * 0.55 * gain)
  }
  const stab = (at, f, gain = 1, pan = 0) => {
    let lo = 0
    put(at, 0.5, t => {
      lo += (sq(f, t) - lo) * (0.12 + 0.5 * Math.min(1, t * 6))
      return lo * Math.exp(-t * 9) * 0.3 * gain
    }, pan)
  }
  const hat = (at, gain = 1, pan = 0) => {
    let hi = 0, prev = 0
    put(at, 0.12, t => {
      const w = noise()
      hi = w - prev + hi * 0.5
      prev = w
      return hi * 0.3 * Math.exp(-t * 55) * gain
    }, pan)
  }

  // ---- the claim
  kick(0.0, 1.0)
  click(0.0, 1.1)
  click(0.8, 1.2)                      // the strike through "buildings"
  put(0.8, 0.5, t => {                 // a dry snap for the strike
    let hi = noise()
    return hi * 0.5 * Math.exp(-t * 24) * (1 - Math.min(1, t * 3))
  })
  kick(1.2, 1.1)
  click(1.2, 1.2)
  stab(1.2, 196, 0.9)

  // ---- the grid, from the two books to the real thing
  for (let b = 5; b * BEAT < REAL; b++) {
    const at = b * BEAT
    const strong = b % 4 === 0
    click(at, strong ? 1.0 : 0.5, strong ? 0 : (b % 2 ? 0.3 : -0.3))
    if (strong) kick(at, 0.85)
    if (b % 2 === 1) hat(at + BEAT / 2, 0.8, b % 4 === 1 ? 0.45 : -0.45)
  }

  // ---- one stab per card of the six ways a rule settles
  const KINDS = [196, 233.1, 174.6, 261.6, 220, 146.8]
  KINDS.forEach((f, i) => stab(4.0 + i * 0.4, f, 0.95, i % 2 ? 0.35 : -0.35))
  stab(3.4, 130.8, 1.0)

  // ---- the ways in space: a harder stab, further apart
  for (let i = 0; i < 4; i++) {
    const at = 6.4 + i * 0.7
    stab(at, [110, 123.5, 146.8, 164.8][i], 1.2, 0)
    kick(at, 0.75)
  }

  // ---- the riser into the real building
  let rLo = 0
  put(REAL - 1.2, 1.3, t => {
    rLo += (noise() - rLo) * (0.02 + 0.3 * t)
    const f = 180 + 900 * Math.pow(Math.min(1, t / 1.2), 2)
    return (rLo * 0.5 + Math.sin(TAU * f * t) * 0.1) * Math.min(1, t * 2) * Math.pow(Math.min(1, t / 1.2), 1.4) * 0.6
  })

  // ---- it lands, and the machine opens out
  kick(REAL, 1.4)
  click(REAL, 1.3)
  let gLo = 0
  put(REAL, 2.6, t => {
    gLo += (noise() - gLo) * 0.025
    return gLo * 1.25 * Math.min(1, t / 0.5) * Math.max(0, 1 - t / 2.4)
  })
  const stack = [123.47, 185, 246.94, 329.63]
  stack.forEach((f, i) => {
    const at = REAL + i * 0.4
    const len = duration - at
    put(at, len, t => {
      const e = fade(t, len, 0.9, 2.0)
      const vib = 1 + 0.0015 * Math.sin(TAU * (0.6 + i * 0.15) * t)
      return (Math.sin(TAU * f * vib * t) + Math.sin(TAU * f * 2 * vib * t + 0.5) * 0.16) * 0.055 * e
    }, (i % 2 ? 1 : -1) * 0.28)
  })
  for (let b = Math.ceil(REAL / BEAT); b * BEAT < END; b++) {
    click(b * BEAT, b % 4 === 0 ? 0.6 : 0.28, b % 2 ? 0.3 : -0.3)
  }
  kick(REAL + 1.6, 0.7)

  // ---- the last word
  put(END, duration - END, t => {
    const len = duration - END
    const e = fade(t, len, 0.45, 1.5)
    return (Math.sin(TAU * 164.81 * t) * 0.34
      + Math.sin(TAU * 246.94 * t + 0.5) * 0.2
      + Math.sin(TAU * 329.63 * t + 1.2) * 0.12) * e * 0.19
  })
  kick(END, 1.1)
  click(END, 1.0)

  // keep every voice inside the rails before the mix normalises
  for (let i = 0; i < n; i++) {
    L[i] = Math.tanh(L[i] * 0.86)
    R[i] = Math.tanh(R[i] * 0.86)
  }
  return [L, R]
}
