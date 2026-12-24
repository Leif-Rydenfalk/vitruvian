// ceml — the intro of the ce-ml page. A web loop: 1600 x 900, 12 s, muted.
//
// What the engine does with a sentence, in the order it does it. Above the
// line the language: the prompt is typed, it is cut into tokens, attention
// draws what each token looks back at. Below the line the numbers: every
// token becomes a vector, the cache fills as it goes, and the cache is
// squeezed. Then the next word lands at the end of the sentence.
//
// The prompt and the word that lands are the ce-ml README's own sample from
// the 5.05M model trained from scratch. The one figure is the README's own
// measurement, with the machine it was measured on.

import {
  AMBER, GROUND, INK, INK2, LINE, MONO, TEXT,
  clamp, easeIn, easeInOut, easeOut, hash, lerp, loadFonts, settle, span,
} from '../lib/look.js'

const W = 1600, H = 900, FPS = 30, DUR = 12

const S = {
  chars: 0.25,    // the prompt is typed
  split: 2.10,    // it is cut into tokens, which spread out
  vectors: 3.70,  // every token becomes a vector
  attend: 5.30,   // attention draws what each token looks back at
  cache: 7.60,    // the cache fills, one column per token
  squeeze: 9.00,  // and is squeezed
  next: 10.30,    // the next word lands
  fade: 11.55,
}

// The ce-ml README's own sample from the model it trains from scratch:
// "Once upon a time, a little girl named Lily lived in a small house."
const PROMPT = 'Once upon a time,'
const TOKS = ['Once', ' upon', ' a', ' time', ',']
const NEXT = ' a'

// The one figure, from the README's KV cache table, with its machine.
const FIG = '3.76\u00d7'
const FIG_IS = 'smaller KV cache'
const FIG_ON = 'SmolLM2-135M on Apple M1, Metal, 320 tokens'

const RULE = 400          // the line: words above it, numbers below
const SX = 150, SY = 372  // where the prompt is typed
const CHIP_W = 240, CHIP_GAP = 30, CHIP_X = 140, CHIP_TOP = 316, CHIP_H = 84
const CACHE_X = 560, FIG_X = 1010   // the cache on the left, what it costs on the right

const c = document.getElementById('fx').getContext('2d')
const A = (k = 1) => `rgba(245,165,36,${k})`
const I = (k = 1) => `rgba(242,243,239,${k})`
const I2 = (k = 1) => `rgba(138,143,135,${k})`

const START = TOKS.reduce((a, t) => (a.push(a[a.length - 1] + t.length), a), [0])
let CW = 36  // one character, measured once the font is in

// weights that stand for what each token looks back at: made once, not claimed
const WEIGHT = TOKS.map((_, i) => {
  const row = TOKS.map((__, j) => (j > i ? 0 : 0.12 + hash(i * 9.1 + j * 2.7) ** 2))
  const sum = row.reduce((a, b) => a + b, 0)
  return row.map(v => v / sum)
})

function chipX(i) { return CHIP_X + i * (CHIP_W + CHIP_GAP) }
function sentX(i) { return SX + START[i] * CW }

/** Where token i sits, and how wide its chip is, as the sentence comes apart. */
function place(i, spread) {
  const e = easeInOut(clamp(spread))
  const w = lerp(TOKS[i].length * CW + 22, CHIP_W, e)
  const x = lerp(sentX(i) - 11, chipX(i), e)
  return { x, w, mid: x + w / 2 }
}

function chip(x, w, k, { lit = false } = {}) {
  if (k <= 0) return
  c.save()
  c.globalAlpha = clamp(k)
  c.strokeStyle = lit ? I(0.9) : A(0.8)
  c.lineWidth = 3
  c.strokeRect(x, CHIP_TOP, w, CHIP_H)
  c.restore()
}

function text(s, x, y, { font = `60px ${MONO}`, color = I(), align = 'left', k = 1 } = {}) {
  if (k <= 0 || !s) return
  c.save()
  c.globalAlpha = clamp(k)
  c.font = font
  c.textAlign = align
  c.fillStyle = color
  c.fillText(s, x, y)
  c.restore()
}

// ------------------------------------------------------------------ shots
function words(t, fade) {
  const spread = clamp(span(t, S.split, S.split + 0.95))
  const home = clamp(span(t, S.next, S.next + 0.72))   // and back into the sentence
  const sp = spread * (1 - easeInOut(home))
  const typed = Math.floor(clamp(span(t, S.chars, S.chars + 1.25)) * PROMPT.length + 0.001)

  c.font = `60px ${MONO}`
  CW = c.measureText('M').width

  if (t < S.split) {
    // the prompt, one character at a time
    text(PROMPT.slice(0, typed), SX, SY, { k: fade })
    const caret = typed < PROMPT.length || t % 0.7 < 0.42
    if (caret) {
      c.save(); c.globalAlpha = fade; c.fillStyle = I()
      c.fillRect(SX + typed * CW + 5, SY - 44, 5, 52); c.restore()
    }
    return
  }

  const near = t >= S.attend && t < S.cache ? 1 : 0
  TOKS.forEach((tok, i) => {
    const p = place(i, sp)
    const chipK = clamp(span(t, S.split + i * 0.07, S.split + 0.3 + i * 0.07)) * (1 - easeIn(clamp(home * 1.6)))
    chip(p.x, p.w, chipK * fade * (near ? 1 : 0.75))
    const wide = c.measureText(tok).width
    text(tok, p.mid - wide / 2, SY, { k: fade })
  })

  // the next word lands at the end of the sentence
  const n = clamp(span(t, S.next + 0.66, S.next + 0.96))
  if (n > 0) {
    const show = NEXT.slice(0, Math.max(1, Math.round(n * NEXT.length)))
    text(show, SX + PROMPT.length * CW, SY, { color: A(), k: fade })
  }
}

function arcs(t, fade) {
  const k = clamp(span(t, S.attend, S.attend + 0.3)) * (1 - clamp(span(t, S.cache + 0.3, S.cache + 0.8)))
  if (k <= 0) return
  c.save()
  c.globalAlpha = fade * k
  for (let i = 1; i < TOKS.length; i++) {
    const row = clamp(span(t, S.attend + 0.1 + i * 0.34, S.attend + 0.5 + i * 0.34))
    if (row <= 0) continue
    const live = i === TOKS.length - 1 || t < S.attend + 0.5 + (i + 1) * 0.34 + 0.5 ? 1 : 0.42
    for (let j = 0; j <= i; j++) {
      const w = WEIGHT[i][j]
      if (w < 0.08) continue
      const a = place(i, 1).mid, b = place(j, 1).mid
      const rise = 70 + Math.abs(i - j) * 48
      c.strokeStyle = A((0.22 + w * 1.7) * live)
      c.lineWidth = 2 + w * 12
      c.lineCap = 'round'
      c.beginPath()
      const steps = 26, upto = Math.max(2, Math.round(steps * easeOut(row)))
      for (let s = 0; s <= upto; s++) {
        const u = s / steps
        const x = (1 - u) ** 2 * a + 2 * (1 - u) * u * ((a + b) / 2) + u * u * b
        const y = (1 - u) ** 2 * CHIP_TOP + 2 * (1 - u) * u * (CHIP_TOP - rise) + u * u * CHIP_TOP
        s === 0 ? c.moveTo(x, y) : c.lineTo(x, y)
      }
      c.stroke()
    }
  }
  c.restore()
}

function vectors(t, fade) {
  const k = clamp(span(t, S.vectors, S.vectors + 0.3)) * (1 - clamp(span(t, S.cache, S.cache + 0.5)) * 0.72)
  if (k <= 0) return
  const n = 12, cw = 11, gap = 5
  const wide = n * (cw + gap) - gap
  TOKS.forEach((tok, i) => {
    const p = place(i, 1)
    const x0 = p.mid - wide / 2
    for (let j = 0; j < n; j++) {
      const up = settle(clamp(span(t, S.vectors + i * 0.1 + j * 0.012, S.vectors + 0.34 + i * 0.1 + j * 0.012)))
      const h = 46 * up
      const v = 0.18 + hash(i * 5.3 + j * 1.9) * 0.82
      c.save()
      c.globalAlpha = fade * k * v
      c.fillStyle = AMBER
      c.fillRect(x0 + j * (cw + gap), RULE + 30 + (46 - h) / 2, cw, h)
      c.restore()
    }
  })
}

function cache(t, fade) {
  const k = clamp(span(t, S.cache, S.cache + 0.25)) * (1 - clamp(span(t, S.next + 0.5, S.next + 1.0)))
  if (k <= 0) return
  const rows = 8, ch = 26, cg = 5, y0 = 520
  const sq = easeInOut(clamp(span(t, S.squeeze, S.squeeze + 0.75)))
  const cw = lerp(72, 72 / 3.76, sq)
  const gap = 16
  const wide = TOKS.length * (cw + gap) - gap
  const x0 = CACHE_X - wide / 2
  for (let i = 0; i < TOKS.length; i++) {
    const col = clamp(span(t, S.cache + 0.1 + i * 0.24, S.cache + 0.42 + i * 0.24))
    if (col <= 0) continue
    for (let j = 0; j < rows; j++) {
      const cell = clamp(span(t, S.cache + 0.1 + i * 0.24 + j * 0.02, S.cache + 0.3 + i * 0.24 + j * 0.02))
      if (cell <= 0) continue
      let v = 0.14 + hash(i * 3.7 + j * 8.1) * 0.86
      if (sq > 0.5) v = Math.round(v * 3) / 3 + 0.06   // the same cache, in fewer steps
      c.save()
      c.globalAlpha = fade * k * cell * v
      c.fillStyle = AMBER
      c.fillRect(x0 + i * (cw + gap), y0 + j * (ch + cg), cw, ch)
      c.restore()
    }
  }
  // the bracket that holds what the cache now costs
  const bk = clamp(span(t, S.squeeze + 0.3, S.squeeze + 0.7))
  if (bk > 0) {
    const y = y0 + rows * (ch + cg) + 18
    c.save()
    c.globalAlpha = fade * k * bk
    c.strokeStyle = A(0.8)
    c.lineWidth = 3
    c.beginPath()
    c.moveTo(x0, y + 12); c.lineTo(x0, y); c.lineTo(x0 + wide, y); c.lineTo(x0 + wide, y + 12)
    c.stroke()
    c.restore()
  }
}

function figure(t, fade) {
  const k = clamp(span(t, S.squeeze + 0.35, S.squeeze + 0.75))
  if (k <= 0) return
  const up = settle(clamp(span(t, S.squeeze + 0.35, S.squeeze + 0.95)))
  const y = lerp(640, 620, up)
  text(FIG, FIG_X, y, { font: `104px ${MONO}`, color: A(), k: fade * k })
  text(FIG_IS, FIG_X, 676, { font: `44px ${TEXT}`, color: I(0.95), k: fade * k })
  text(FIG_ON, FIG_X, 726, { font: `40px ${MONO}`, color: I2(), k: fade * k })
}

// ------------------------------------------------------------------ draw
function seek(t) {
  t = clamp(t, 0, DUR - 1e-4)
  const fade = 1 - easeInOut(clamp(span(t, S.fade, DUR - 0.05)))

  c.setTransform(1, 0, 0, 1, 0, 0)
  c.fillStyle = GROUND
  c.fillRect(0, 0, W, H)
  c.save()
  c.strokeStyle = LINE
  c.lineWidth = 1
  c.beginPath()
  for (let x = 40; x < W; x += 40) { c.moveTo(x + 0.5, 0); c.lineTo(x + 0.5, H) }
  for (let y = 40; y < H; y += 40) { c.moveTo(0, y + 0.5); c.lineTo(W, y + 0.5) }
  c.stroke()
  c.restore()

  vectors(t, fade)
  cache(t, fade)
  figure(t, fade)
  arcs(t, fade)
  words(t, fade)

  // the line itself is always there, so no frame of the loop is empty
  c.save()
  c.strokeStyle = A(0.85)
  c.lineWidth = 3
  c.beginPath()
  c.moveTo(110, RULE + 0.5)
  c.lineTo(1490, RULE + 0.5)
  c.stroke()
  c.restore()
}

window.film = { width: W, height: H, fps: FPS, duration: DUR, poster: 9.8, seek, ready: loadFonts() }
