// Sound for "Merge the rules, not the buildings". Written, not sampled.
//
// One pulse at 100 bpm, so every cut in the film lands on a beat. The castle
// is heard on the left and the villa on the right; when a rule is settled the
// sound comes to the middle. The code's word is the loudest thing in it.

export const rate = 44100

const TAU = Math.PI * 2

export async function render(duration) {
  const n = Math.ceil(duration * rate)
  const L = new Float32Array(n)
  const R = new Float32Array(n)

  let seed = 20261223 >>> 0
  const noise = () => { seed = (seed * 1664525 + 1013904223) >>> 0; return (seed / 2147483648) - 1 }

  /** Writes one voice into the mix, placed between the ears. */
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

  const bump = (t, a, d) => (t < a ? t / a : Math.exp(-(t - a) / d))
  const fade = (t, len, inn = 0.3, out = 0.6) => Math.min(1, t / inn, (len - t) / out)

  // ---- the floor under everything: a low open fifth that breathes
  put(0, duration, t => {
    const grow = Math.min(1, t / 2.2) * (t > 17.3 && t < 18.5 ? 0.25 : 1)
    const swell = 0.55 + 0.45 * Math.sin(t * 0.33)
    const lift = t > 19.2 ? 1 + 0.5 * Math.min(1, (t - 19.2) / 4) : 1
    const tail = t > 28.4 ? Math.max(0, 1 - (t - 28.4) / 1.6) : 1
    return (
      Math.sin(TAU * 55 * t) * 0.17 +
      Math.sin(TAU * 55.2 * t + 1.1) * 0.12 +
      Math.sin(TAU * 82.4 * t) * 0.065 * swell +
      Math.sin(TAU * 110 * t + 0.4) * 0.03 * swell
    ) * grow * lift * tail
  })

  // ---- air: filtered noise, like a large quiet room
  let airLo = 0
  put(0, duration, t => {
    airLo += (noise() - airLo) * 0.06
    const k = t < 1.2 ? 0.5 + t * 0.6 : t < 17.4 ? 0.5 : t < 18.6 ? 0.3 : 1.0
    return airLo * 0.085 * k
  })

  // ---- the two plates rushing in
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

  // ---- the crash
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
  crash(1.2, 0.84)

  // ---- stone, glass, paper, and the pin that settles a rule
  const stone = (at, gain = 1) => {
    let lo = 0
    put(at, 0.6, t => {
      lo += (noise() - lo) * 0.09
      return (Math.sin(TAU * (118 + 90 * Math.exp(-t * 30)) * t) * Math.exp(-t * 11) + lo * 1.1 * Math.exp(-t * 26)) * 0.55 * gain
    }, -0.6)
  }
  const glass = (at, gain = 1) => {
    put(at, 1.4, t => {
      const e = Math.exp(-t * 4.2)
      return (Math.sin(TAU * 1318 * t) * 0.5 + Math.sin(TAU * 1760 * t) * 0.3 + Math.sin(TAU * 2637 * t) * 0.16) * e * 0.22 * gain
    }, 0.6)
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
  const tick = (at, gain = 1) => {
    put(at, 0.5, t => {
      const e = Math.exp(-t * 26)
      return (Math.sin(TAU * 880 * t) * 0.5 + Math.sin(TAU * 1760 * t) * 0.25 + noise() * 0.5) * e * 0.3 * gain
    })
  }
  const kick = (at, gain = 1) => {
    put(at, 0.42, t => Math.sin(TAU * (46 + 80 * Math.exp(-t * 34)) * t) * Math.exp(-t * 9.5) * 0.5 * gain)
  }

  // ---- the pulse through the argument
  for (let b = 4; b < 29; b++) {
    const at = b * 0.6
    const strong = b % 3 === 0
    kick(at, strong ? 0.95 : 0.5)
    if (b % 3 === 0) paper(at + 0.005, 0.5, (b % 6 === 0 ? -1 : 1) * 0.35)
  }

  // ---- the six decisions
  const beats = [
    { at: 5.4, till: 7.2 },
    { at: 7.2, till: 9.0 },
    { at: 9.0, till: 11.4 },
    { at: 11.4, till: 13.8 },
    { at: 13.8, till: 15.6 },
    { at: 15.6, till: 19.2 },
  ]
  beats.forEach((b, i) => {
    const d = b.till - b.at
    paper(b.at, 1.0, 0)
    stone(b.at + 0.42, 0.9)                 // the castle's range arrives
    if (i !== 1) glass(b.at + 0.56, 0.9)    // the villa's, when it has one
    const m1 = i === 5 ? 1.45 : d - 0.76
    if (i === 2) {                          // it moves elsewhere
      put(b.at + m1 - 0.3, 1.0, t => Math.sin(TAU * (1600 - 900 * Math.min(1, t / 0.7)) * t) * Math.exp(-t * 3.4) * 0.12, 0.4)
      tick(b.at + m1 + 0.5, 0.7)
    }
    if (i === 0) glass(b.at + m1 + 0.1, 0.7)
    if (i !== 5) tick(b.at + m1 + 0.12, 1.0)
  })

  // ---- the code speaks
  crash(17.4, 1.3)
  put(17.4, 0.9, t => {
    const e = Math.exp(-t * 3.2)
    return (Math.sin(TAU * 220 * t) * 0.4 + Math.sin(TAU * 329.6 * t) * 0.25) * e * 0.2
  })
  tick(17.4, 1.2)

  // ---- the wipe
  let wLo = 0
  put(18.4, 1.0, t => {
    wLo += (noise() - wLo) * (0.03 + 0.25 * t)
    return wLo * 0.75 * Math.min(1, t / 0.5) * Math.exp(-Math.max(0, t - 0.6) * 5)
  })

  // ---- the building comes out of the ground
  const stack = [110, 164.81, 220, 246.94, 329.63]
  stack.forEach((f, i) => {
    const at = 19.2 + i * 0.6
    const len = duration - at
    put(at, len, t => {
      const e = fade(t, len, 1.1, 2.6)
      const vib = 1 + 0.0016 * Math.sin(TAU * (0.7 + i * 0.13) * t)
      return (Math.sin(TAU * f * vib * t) + Math.sin(TAU * f * 2 * vib * t + 0.6) * 0.18) * 0.052 * e
    }, (i % 2 ? 1 : -1) * 0.3)
  })
  // earth moving
  let gLo = 0
  put(19.2, 5.6, t => {
    gLo += (noise() - gLo) * 0.025
    return gLo * 1.3 * Math.min(1, t / 0.8) * Math.max(0, 1 - t / 5.4)
  })
  // the tips arriving
  for (const [at, g] of [[20.4, 0.5], [21.6, 0.6], [22.8, 0.7], [24.0, 0.8]]) {
    stone(at, g)
    glass(at + 0.08, g * 0.8)
  }
  kick(19.2, 1.0)
  kick(22.8, 0.7)

  // ---- the last word
  put(26.4, duration - 26.4, t => {
    const e = fade(t, duration - 26.4, 0.9, 1.8)
    return (Math.sin(TAU * 554.37 * t) * 0.5 + Math.sin(TAU * 659.26 * t) * 0.3) * Math.exp(-t * 0.5) * 0.05 * e
  })
  glass(28.2, 1.1)
  tick(26.4, 0.6)

  // keep every voice inside the rails before the mix normalises
  for (let i = 0; i < n; i++) {
    L[i] = Math.tanh(L[i] * 0.85)
    R[i] = Math.tanh(R[i] * 0.85)
  }
  return [L, R]
}
