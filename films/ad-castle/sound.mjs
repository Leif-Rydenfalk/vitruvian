// Sound for "What if a castle had a villa's windows?". Written, not sampled.
//
// The opposite of a percussion track: one long bowed breath that opens as the
// lens opens, stone on the left where the castle speaks, glass on the right
// where the villa does, and a single bell on the answer. 120 bpm, so the soft
// heartbeat lands on every landing in the film.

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
  const fade = (t, len, inn = 0.3, out = 0.6) => Math.max(0, Math.min(1, t / inn, (len - t) / out))

  // ---- the breath under everything: D and A, bowed, opening as the lens opens
  put(0, duration, t => {
    const grow = Math.min(1, t / 1.8)
    const open = 0.55 + 0.45 * Math.min(1, t / 11)
    const vib = 1 + 0.0012 * Math.sin(TAU * 0.6 * t)
    const tail = Math.max(0, Math.min(1, (duration - t) / 1.4))
    return (
      Math.sin(TAU * 73.42 * vib * t) * 0.2 +
      Math.sin(TAU * 73.7 * t + 1.3) * 0.12 +
      Math.sin(TAU * 110 * vib * t) * 0.075 * open +
      Math.sin(TAU * 146.83 * t + 0.4) * 0.03 * open
    ) * grow * tail
  })

  // ---- air: a large quiet room that gets larger
  let airLo = 0
  put(0, duration, t => {
    airLo += (noise() - airLo) * 0.055
    return airLo * (0.055 + 0.05 * Math.min(1, t / 9))
  })

  // ---- the lens opening: a slow rising hiss over the first half second
  let inLo = 0
  put(0, 1.2, t => {
    inLo += (noise() - inLo) * (0.02 + 0.3 * t)
    return inLo * 0.5 * Math.min(1, t / 0.45) * Math.exp(-Math.max(0, t - 0.5) * 4.2)
  })

  // ---- the parts
  const stone = (at, gain = 1, pan = -0.62) => {
    let lo = 0
    put(at, 0.8, t => {
      lo += (noise() - lo) * 0.085
      return (Math.sin(TAU * (112 + 86 * Math.exp(-t * 28)) * t) * Math.exp(-t * 9.5)
        + lo * 1.05 * Math.exp(-t * 22)) * 0.5 * gain
    }, pan)
  }
  const glass = (at, gain = 1, pan = 0.62) => {
    put(at, 1.8, t => {
      const e = Math.exp(-t * 3.6)
      return (Math.sin(TAU * 1396.9 * t) * 0.5 + Math.sin(TAU * 1864.7 * t) * 0.28
        + Math.sin(TAU * 2793.8 * t) * 0.14) * e * 0.2 * gain
    }, pan)
  }
  const heart = (at, gain = 1) => {
    put(at, 0.5, t => Math.sin(TAU * (44 + 62 * Math.exp(-t * 30)) * t) * Math.exp(-t * 10) * 0.42 * gain)
  }
  const tick = (at, gain = 1, pan = 0) => {
    put(at, 0.4, t => {
      const e = Math.exp(-t * 28)
      return (Math.sin(TAU * 1046.5 * t) * 0.5 + noise() * 0.4) * e * 0.2 * gain
    }, pan)
  }

  // ---- the heartbeat, one a second, under the whole argument
  for (let b = 2; b <= 25; b++) heart(b * 0.5, b % 2 === 0 ? 0.5 : 0.22)

  // ---- the villa speaks on the right, the castle on the left
  glass(2.5, 1.0)
  put(2.5, 1.0, t => Math.sin(TAU * 587.33 * t) * Math.exp(-t * 4.5) * 0.06, 0.5)
  stone(4.0, 1.0)

  // ---- they cannot both have it here: dry friction, and the floor drops
  let fr = 0, prev = 0
  put(5.5, 0.7, t => {
    const w = noise()
    fr = w - prev + fr * 0.6
    prev = w
    return fr * 0.42 * Math.exp(-t * 7) * Math.min(1, t * 40)
  })
  put(5.5, 1.2, t => Math.sin(TAU * (96 - 42 * Math.min(1, t / 0.8)) * t) * Math.exp(-t * 2.6) * 0.18)

  // ---- the glass goes up: a rising glide on the right
  put(6.5, 1.3, t => {
    const f = 520 + 940 * Math.min(1, t / 0.75)
    return Math.sin(TAU * f * t) * Math.exp(-t * 2.8) * 0.085
  }, 0.45)

  // ---- the answer: the one bell in the film
  put(7.5, duration - 7.5, t => {
    const e = Math.exp(-t * 1.25)
    return (Math.sin(TAU * 587.33 * t) * 0.5
      + Math.sin(TAU * 880 * t + 0.4) * 0.3
      + Math.sin(TAU * 1174.66 * t + 1.1) * 0.16
      + Math.sin(TAU * 1760 * t) * 0.06) * e * 0.3
  })
  heart(7.5, 1.3)
  put(7.5, 2.0, t => Math.sin(TAU * (73.42 + 30 * Math.exp(-t * 12)) * t) * Math.exp(-t * 1.6) * 0.22)

  // ---- what was built
  tick(10.0, 0.9, -0.3)
  tick(10.3, 0.6, 0.3)
  stone(10.0, 0.35, -0.2)

  // ---- the last word: the fifth opens out
  put(12.5, duration - 12.5, t => {
    const len = duration - 12.5
    const e = fade(t, len, 0.5, 1.5)
    return (Math.sin(TAU * 146.83 * t) * 0.34
      + Math.sin(TAU * 220 * t + 0.6) * 0.22
      + Math.sin(TAU * 293.66 * t + 1.4) * 0.14) * e * 0.17
  })
  glass(12.5, 0.8, 0.2)

  // keep every voice inside the rails before the mix normalises
  for (let i = 0; i < n; i++) {
    L[i] = Math.tanh(L[i] * 0.88)
    R[i] = Math.tanh(R[i] * 0.88)
  }
  return [L, R]
}
