// Sound for "A book of rules". Written in code, not sampled.
//
// One pulse at 100 bpm, so every cut in the film lands on a beat. The castle
// is heard on the left and the modern villa on the right; when a rule is
// settled the sound comes to the middle. The code's word is the loudest thing
// in the film. The tally chapter is a dry count on the beat and nothing else,
// and the honest limits are nearly silent.

export const rate = 44100

const TAU = Math.PI * 2

// the chapters, in seconds — the same clock the picture is cut on
const C = {
  open: 0, plate: 4.2, villaBook: 11.4, claim: 17.4,
  collide: 19.2, ways: 25.2, step: 7.2,
  rooms: 61.2, fuse: 67.8,
  grow: 73.2, checks: 86.4,
  others: 97.2, other2: 106.2,
  space: 115.2, tower1: 117.0, towerStep: 6.0,
  limits: 135.0, end: 145.2,
}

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

  const fade = (t, len, inn = 0.3, out = 0.6) => Math.min(1, t / inn, (len - t) / out)

  // ---- the floor under everything: a low open fifth that changes with the chapter
  put(0, duration, t => {
    // the room gets taller when the building does, and empties out at the limits
    const lift =
      t < C.collide ? 1.0
        : t < C.rooms ? 1.06
          : t < C.grow ? 1.0
            : t < C.checks ? 1.5
              : t < C.others ? 0.5
                : t < C.space ? 1.25
                  : t < C.limits ? 1.4
                    : t < C.end ? 0.22
                      : 1.35
    const grow = Math.min(1, t / 2.6)
    const swell = 0.55 + 0.45 * Math.sin(t * 0.21)
    const dip = (t > C.claim - 0.3 && t < C.claim + 0.5) || (t > C.limits - 0.3 && t < C.limits + 0.4) ? 0.3 : 1
    const tail = t > duration - 3.2 ? Math.max(0, 1 - (t - (duration - 3.2)) / 3.0) : 1
    return (
      Math.sin(TAU * 55 * t) * 0.17 +
      Math.sin(TAU * 55.2 * t + 1.1) * 0.12 +
      Math.sin(TAU * 82.4 * t) * 0.06 * swell +
      Math.sin(TAU * 110 * t + 0.4) * 0.028 * swell
    ) * grow * lift * dip * tail
  })

  // ---- air: filtered noise, like a large quiet room
  let airLo = 0
  put(0, duration, t => {
    airLo += (noise() - airLo) * 0.06
    const k =
      t < C.plate ? 1.0
        : t < C.collide ? 0.45
          : t < C.grow ? 0.4
            : t < C.checks ? 1.0
              : t < C.others ? 0.3
                : t < C.limits ? 0.85
                  : t < C.end ? 0.2
                    : 0.8
    return airLo * 0.085 * k
  })

  // ---- the instruments
  const stone = (at, gain = 1, pan = -0.6) => {
    let lo = 0
    put(at, 0.6, t => {
      lo += (noise() - lo) * 0.09
      return (Math.sin(TAU * (118 + 90 * Math.exp(-t * 30)) * t) * Math.exp(-t * 11) + lo * 1.1 * Math.exp(-t * 26)) * 0.55 * gain
    }, pan)
  }
  const glass = (at, gain = 1, pan = 0.6) => {
    put(at, 1.4, t => {
      const e = Math.exp(-t * 4.2)
      return (Math.sin(TAU * 1318 * t) * 0.5 + Math.sin(TAU * 1760 * t) * 0.3 + Math.sin(TAU * 2637 * t) * 0.16) * e * 0.2 * gain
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
  const sweep = (at, len, from, to, gain, pan = 0) => {
    put(at, len, t => {
      const u = Math.min(1, t / len)
      return Math.sin(TAU * (from + (to - from) * u) * t) * Math.exp(-t * (2.4 / len)) * gain
    }, pan)
  }

  // ---- A: the castle stands, then it is printed
  put(0, 4.2, t => {
    const e = Math.min(1, t / 1.6) * Math.max(0, 1 - Math.max(0, t - 3.2) / 1.0)
    return (Math.sin(TAU * 110 * t) * 0.5 + Math.sin(TAU * 164.81 * t + 0.4) * 0.3) * 0.055 * e
  }, -0.2)
  kick(1.8, 0.9)
  stone(1.8, 0.9)
  crash(C.plate, 0.55)                     // matter becomes print
  paper(C.plate + 0.02, 1.2, 0)
  // the rules print, one a beat
  for (let i = 0; i < 7; i++) paper(4.8 + 0.6 + i * 0.72, 0.5, -0.4)
  for (let i = 0; i < 6; i++) paper(C.villaBook + 0.6 + i * 0.6, 0.45, 0.4)
  kick(C.villaBook, 0.6)
  tick(C.claim, 0.9)
  glass(C.claim + 0.04, 0.8, 0)

  // ---- B: the two columns converge
  for (let i = 0; i < 6; i++) {
    stone(C.collide + 0.7 + i * 0.33, 0.35, -0.7)
    glass(C.collide + 0.72 + i * 0.33, 0.3, 0.7)
    tick(C.collide + 0.9 + i * 0.33, 0.35, 0)
  }
  kick(C.collide + 3.6, 1.0)
  crash(C.collide + 3.6, 0.45)

  // ---- the pulse through the argument, and the rest of the film
  for (let b = Math.round(C.ways / 0.6); b < Math.round((C.limits - 0.6) / 0.6); b++) {
    const at = b * 0.6
    if (at >= C.limits) break
    const strong = b % 4 === 0
    const quiet = at >= C.checks && at < C.others
    kick(at, (strong ? 0.9 : 0.42) * (quiet ? 0.55 : 1))
    if (strong && !quiet) paper(at + 0.005, 0.45, (b % 8 === 0 ? -1 : 1) * 0.35)
  }

  // ---- C: five ways, each one argued and settled
  for (let i = 0; i < 5; i++) {
    const at = C.ways + i * C.step
    paper(at, 1.0, 0)                      // the panel slides in
    sweep(at, 0.5, 300, 120, 0.06, i % 2 ? 0.3 : -0.3)
    stone(at + 0.44, 0.9)                  // the castle's range arrives
    if (i !== 1) glass(at + 0.58, 0.9)     // the villa's, when it has one
    const m1 = i === 4 ? 2.3 : 2.6
    if (i === 2) {                         // it is kept elsewhere
      sweep(at + m1 - 0.4, 1.0, 1500, 500, 0.1, 0.45)
      tick(at + m1 + 0.6, 0.6, 0.4)
    }
    if (i === 0) glass(at + m1 + 0.1, 0.7, 0)
    if (i !== 4) tick(at + m1 + 0.16, 1.0, 0)
  }
  // the code speaks, in the fifth panel
  const lawAt = C.ways + 4 * C.step + 4.2
  crash(lawAt, 1.25)
  tick(lawAt, 1.2)
  put(lawAt, 1.1, t => {
    const e = Math.exp(-t * 3.0)
    return (Math.sin(TAU * 220 * t) * 0.4 + Math.sin(TAU * 329.6 * t) * 0.24) * e * 0.19
  })

  // ---- D: two rooms become one
  paper(C.rooms, 1.0, 0)
  stone(C.rooms + 2.2, 0.5, -0.5)
  glass(C.rooms + 2.6, 0.5, 0.5)
  for (let i = 0; i < 5; i++) {
    const u = C.rooms + 3.6 + i * 0.6
    tick(u, 0.3 + i * 0.1, (1 - i / 4) * -0.4 + (i / 4) * 0.4)
  }
  kick(C.fuse, 0.9)
  put(C.fuse, 2.0, t => {
    const e = Math.exp(-t * 1.5) * Math.min(1, t / 0.05)
    return (Math.sin(TAU * 261.63 * t) * 0.4 + Math.sin(TAU * 392 * t) * 0.24 + Math.sin(TAU * 523.25 * t) * 0.12) * e * 0.085
  })
  paper(C.rooms + 7.8, 0.8, 0.5)

  // ---- E: it grows out of the ground
  const stack = [110, 164.81, 220, 246.94, 329.63]
  stack.forEach((f, i) => {
    const at = C.grow + i * 0.6
    const len = C.checks - at
    put(at, len, t => {
      const e = fade(t, len, 1.2, 2.2)
      const vib = 1 + 0.0016 * Math.sin(TAU * (0.7 + i * 0.13) * t)
      return (Math.sin(TAU * f * vib * t) + Math.sin(TAU * f * 2 * vib * t + 0.6) * 0.18) * 0.05 * e
    }, (i % 2 ? 1 : -1) * 0.3)
  })
  let gLo = 0
  put(C.grow, 7.2, t => {
    gLo += (noise() - gLo) * 0.025
    return gLo * 1.25 * Math.min(1, t / 0.9) * Math.max(0, 1 - t / 6.8)
  })
  kick(C.grow, 1.0)
  for (const [at, g] of [[C.grow + 1.8, 0.5], [C.grow + 3.0, 0.6], [C.grow + 4.2, 0.75], [C.grow + 5.4, 0.85]]) {
    stone(at, g)
    glass(at + 0.08, g * 0.8)
  }

  // ---- F: the tally. A dry count, and nothing else.
  for (let i = 0; i < 44; i++) {
    const at = C.checks + 1.3 + i * 0.082
    tick(at, 0.16 + 0.05 * Math.sin(i * 0.7), ((i % 7) / 6 - 0.5) * 1.3)
  }
  tick(C.checks + 5.2, 1.0, 0)
  put(C.checks + 5.2, 1.6, t => {
    const e = Math.exp(-t * 2.2)
    return (Math.sin(TAU * 329.63 * t) * 0.4 + Math.sin(TAU * 493.88 * t) * 0.2) * e * 0.07
  })
  for (let i = 0; i < 3; i++) paper(C.checks + 5.4 + i * 1.77, 0.6, 0)

  // ---- G: two other books, and a match cut between them
  for (const at of [C.others, C.other2]) {
    crash(at, 0.5)
    paper(at + 0.03, 1.0, 0)
    stone(at + 0.6, 0.7, -0.4)
    glass(at + 0.8, 0.7, 0.4)
    put(at, 4.6, t => {
      const e = fade(t, 4.6, 0.8, 1.6)
      return (Math.sin(TAU * 146.83 * t) * 0.4 + Math.sin(TAU * 220 * t + 0.3) * 0.22) * 0.055 * e
    }, at === C.others ? -0.25 : 0.25)
    tick(at + 3.0, 0.7, 0)
  }

  // ---- H: three towers, each one a climb
  paper(C.space, 1.2, 0)
  tick(C.space + 0.2, 0.8, 0)
  for (let i = 0; i < 3; i++) {
    const at = C.tower1 + i * C.towerStep
    const base = [164.81, 196, 220][i]
    crash(at, 0.42)
    put(at, C.towerStep, t => {
      const e = fade(t, C.towerStep, 0.9, 1.4)
      const climb = 1 + 0.5 * Math.min(1, t / C.towerStep)        // the crane rises
      return (
        Math.sin(TAU * base * climb * t) * 0.4 +
        Math.sin(TAU * base * 1.5 * climb * t + 0.4) * 0.2 +
        Math.sin(TAU * base * 2 * climb * t + 0.9) * 0.1
      ) * 0.052 * e
    }, (i - 1) * 0.4)
    for (let j = 0; j < 5; j++) glass(at + 0.8 + j * 1.0, 0.3 + j * 0.08, (j % 2 ? 1 : -1) * 0.5)
    stone(at + 0.4, 0.6, (i - 1) * 0.4)
  }

  // ---- I: the honest limits. Almost nothing.
  put(C.limits, C.end - C.limits, t => {
    const len = C.end - C.limits
    const e = fade(t, len, 1.4, 1.6)
    return Math.sin(TAU * 110 * t) * 0.045 * e
  })
  for (let i = 0; i < 3; i++) tick(C.limits + 1.2 + i * 2.7, 0.45, 0)

  // ---- J: the last rise
  crash(C.end, 0.6)
  kick(C.end, 0.9)
  put(C.end, duration - C.end, t => {
    const len = duration - C.end
    const e = fade(t, len, 1.1, 2.4)
    return (
      Math.sin(TAU * 110 * t) * 0.4 +
      Math.sin(TAU * 164.81 * t + 0.3) * 0.26 +
      Math.sin(TAU * 220 * t + 0.8) * 0.16 +
      Math.sin(TAU * 329.63 * t + 1.2) * 0.08
    ) * 0.062 * e
  })
  glass(C.end + 2.6, 1.0, 0)
  stone(C.end + 1.2, 0.6, -0.3)
  tick(C.end + 2.6, 0.6, 0)

  // keep every voice inside the rails before the mix normalises
  for (let i = 0; i < n; i++) {
    L[i] = Math.tanh(L[i] * 0.85)
    R[i] = Math.tanh(R[i] * 0.85)
  }
  return [L, R]
}
