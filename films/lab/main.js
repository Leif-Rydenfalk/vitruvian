// lab — the intro of the Lab page. A web loop: 1600 x 900, 9 s, muted.
//
// One line across a dark table. Six different things grow out of it, one at a
// time, each drawn in the same amber line, each with its own motion: a
// building, a stream of tokens that becomes words, the joints of a leg that
// walks, a turbine, a conveyor with parts on it, a network of nodes. Each one
// goes back into the line, and the film ends on the line alone, calm, with the
// room the page's headline needs. No words, no claims.

import {
  GROUND, LINE,
  clamp, easeIn, easeInOut, easeOut, hash, lerp, settle,
} from '../lib/look.js'

const W = 1600, H = 900, FPS = 30, DUR = 9
const BASE = 690          // the one line everything grows out of
const CX = 800
const START = 0.55, STEP = 1.30, LIFE = 1.45

const c = document.getElementById('fx').getContext('2d')

// ---------------------------------------------------------------- the hand
const A = (k = 1) => `rgba(245,165,36,${k})`
const I = (k = 1) => `rgba(242,243,239,${k})`

/** A straight line that draws itself from its first end. */
function seg(x0, y0, x1, y1, { w = 3, k = 1, color = A(), cap = 'butt' } = {}) {
  if (k <= 0) return
  const e = easeOut(clamp(k))
  c.save()
  c.strokeStyle = color
  c.lineWidth = w
  c.lineCap = cap
  c.lineJoin = 'round'
  c.beginPath()
  c.moveTo(x0, y0)
  c.lineTo(lerp(x0, x1, e), lerp(y0, y1, e))
  c.stroke()
  c.restore()
}

function path(points, { w = 3, k = 1, color = A(), close = false, fill = null } = {}) {
  if (k <= 0 || points.length < 2) return
  c.save()
  c.globalAlpha = clamp(k * 2)
  c.strokeStyle = color
  c.lineWidth = w
  c.lineJoin = 'round'
  c.lineCap = 'round'
  c.beginPath()
  c.moveTo(points[0][0], points[0][1])
  for (const p of points.slice(1)) c.lineTo(p[0], p[1])
  if (close) c.closePath()
  if (fill) { c.fillStyle = fill; c.fill() }
  c.stroke()
  c.restore()
}

function ring(x, y, r, { w = 3, k = 1, color = A(), fill = null } = {}) {
  if (k <= 0 || r <= 0) return
  c.save()
  c.globalAlpha = clamp(k * 2)
  c.strokeStyle = color
  c.lineWidth = w
  c.beginPath()
  c.arc(x, y, r, 0, Math.PI * 2)
  if (fill) { c.fillStyle = fill; c.fill() }
  c.stroke()
  c.restore()
}

function bar(x, y, w, h, { k = 1, color = A(), line = null, lw = 2.5 } = {}) {
  if (k <= 0) return
  c.save()
  c.globalAlpha = clamp(k * 2)
  if (color) { c.fillStyle = color; c.fillRect(x, y, w, h) }
  if (line) { c.strokeStyle = line; c.lineWidth = lw; c.strokeRect(x, y, w, h) }
  c.restore()
}

// ---------------------------------------------------------------- the six
// Each one is drawn from `k`, how far out of the line it has come, and `s`,
// its own age in seconds, so that a frame is drawn from nothing but its time.

function aBuilding(k, s) {
  const half = 236 * k
  const wall = 268 * k
  const x0 = CX - 250, x1 = CX + 222
  seg(x0, BASE, x0 + half * 2, BASE, { w: 4, k: clamp(s / 0.26) })
  const lk = clamp((s - 0.14) / 0.34), rk = clamp((s - 0.22) / 0.34)
  const hl = wall * settle(lk), hr = wall * settle(rk)
  seg(x0, BASE, x0, BASE - hl, { w: 4, k: 1 })
  seg(x1, BASE, x1, BASE - hr, { w: 4, k: 1 })
  // the roof closes the two walls, with a ridge
  const rk2 = clamp((s - 0.42) / 0.3)
  if (rk2 > 0) {
    const e = easeOut(rk2)
    const ridge = BASE - wall - 88 * k
    path([[x0, BASE - hl], [lerp(x0, CX - 14, e), lerp(BASE - hl, ridge, e)]], { w: 4 })
    path([[x1, BASE - hr], [lerp(x1, CX - 14, e), lerp(BASE - hr, ridge, e)]], { w: 4 })
  }
  // windows, lit one after another
  for (let i = 0; i < 5; i++) {
    const wk = clamp((s - 0.56 - i * 0.055) / 0.2)
    bar(x0 + 46 + i * 84, BASE - 120 * k, 44, 62 * k, { k: wk, color: null, line: I(0.9), lw: 3 })
  }
  // a low wing, late, so the shape is not symmetrical
  const gk = clamp((s - 0.72) / 0.3)
  const gh = 132 * k * settle(gk)
  if (gk > 0) {
    seg(x1, BASE - gh, x1 + 150, BASE - gh, { w: 4, k: 1 })
    seg(x1 + 150, BASE - gh, x1 + 150, BASE, { w: 4, k: 1 })
  }
}

function tokens(k, s) {
  const n = 16, gap = 47, x0 = CX - (n - 1) * gap / 2
  // ticks on the line lift into tokens
  for (let i = 0; i < n; i++) {
    const up = settle(clamp((s - 0.1 - i * 0.022) / 0.4))
    const y = BASE - lerp(0, 132, up * k)
    const w = 18 + Math.round(hash(i * 3.1) * 26)
    if (up < 0.04) seg(x0 + i * gap, BASE - 7, x0 + i * gap, BASE + 7, { w: 3, k: 1 })
    else bar(x0 + i * gap - w / 2, y - 13, w, 26, { k: 1, color: A(0.9) })
  }
  // and the tokens become words
  const wk = clamp((s - 0.62) / 0.42)
  if (wk <= 0) return
  const words = [3, 2, 4, 3, 4]
  let at = 0
  let x = CX - 350
  words.forEach((len, i) => {
    const e = settle(clamp((wk - i * 0.08) * 1.5))
    const w = len * 47 - 16
    const y = BASE - 132 * k - 92 * e * k
    bar(x, y - 16, w * e, 32, { k: e, color: A(), line: null })
    x += w + 18
    at += len
  })
  void at
  // the caret, where the next word would land
  const cr = clamp((wk - 0.5) * 2)
  bar(x + 4, BASE - 224 * k - 16, 5, 32, { k: cr * (0.45 + 0.55 * Math.cos(s * 9) ** 2), color: I() })
}

function leg(k, s) {
  const L = 168
  const hip = [CX - 30, BASE - 300 * k]
  // the foot: six tenths of each step on the ground, four in the air
  const p = (s - 0.1) * 1.15
  const ph = p - Math.floor(p)
  const foot = ph < 0.6
    ? [CX + lerp(128, -128, ph / 0.6), BASE]
    : [CX + lerp(-128, 128, easeInOut((ph - 0.6) / 0.4)), BASE - 86 * Math.sin(Math.PI * (ph - 0.6) / 0.4)]
  // the knee is where two bones of the same length can reach
  const dx = foot[0] - hip[0], dy = foot[1] - hip[1]
  const d = Math.min(Math.hypot(dx, dy), L * 1.97)
  const h = Math.sqrt(Math.max(0, L * L - (d / 2) ** 2))
  const ux = dx / (d || 1), uy = dy / (d || 1)
  const knee = [hip[0] + ux * d / 2 + uy * h, hip[1] + uy * d / 2 - ux * h]
  const live = clamp(s / 0.3)
  // the frame the leg hangs from
  seg(hip[0] - 96, hip[1], hip[0] + 96, hip[1], { w: 5, k: live })
  seg(hip[0] - 96, hip[1], hip[0] - 96, hip[1] - 56 * k, { w: 3, k: clamp((s - 0.2) / 0.3) })
  seg(hip[0] + 96, hip[1], hip[0] + 96, hip[1] - 56 * k, { w: 3, k: clamp((s - 0.26) / 0.3) })
  if (live < 1) return
  path([hip, knee, foot], { w: 6 })
  // the foot, flat on the ground when it is on the ground
  const lift = clamp((BASE - foot[1]) / 80)
  path([[foot[0] - 20, foot[1] + lift * 10], [foot[0] + 56, foot[1] - lift * 4]], { w: 5 })
  ring(hip[0], hip[1], 13, { w: 4, fill: GROUND })
  ring(knee[0], knee[1], 12, { w: 4, fill: GROUND })
  ring(foot[0], foot[1], 9, { w: 4, fill: GROUND, color: I() })
}

function turbine(k, s) {
  const x = CX - 10
  const top = BASE - 352 * k * settle(clamp(s / 0.42))
  const live = clamp(s / 0.2)
  // a tapered tower, drawn as its two edges
  path([[x - 13, BASE], [x - 5, top]], { w: 4, k: live })
  path([[x + 13, BASE], [x + 5, top]], { w: 4, k: live })
  seg(x - 44, BASE, x + 44, BASE, { w: 4, k: live })
  const nk = clamp((s - 0.4) / 0.26)
  if (nk <= 0) return
  bar(x - 10, top - 13, 56, 26, { k: nk, color: null, line: A(), lw: 4 })
  const hub = [x + 46, top]
  const spin = -0.7 + (s - 0.4) * 2.35
  for (let i = 0; i < 3; i++) {
    const a = spin + (i * Math.PI * 2) / 3
    const len = 196 * k * settle(clamp((s - 0.46 - i * 0.07) / 0.34))
    const tip = [hub[0] + Math.cos(a) * len, hub[1] + Math.sin(a) * len]
    const n = [-Math.sin(a), Math.cos(a)]
    path([
      [hub[0] + n[0] * 9, hub[1] + n[1] * 9],
      [tip[0], tip[1]],
      [hub[0] - n[0] * 9, hub[1] - n[1] * 9],
    ], { w: 3.5, close: true })
  }
  ring(hub[0], hub[1], 10, { w: 4, fill: GROUND })
}

function conveyor(k, s) {
  const x0 = CX - 470, x1 = CX + 470
  const topY = BASE - 44 * k
  const live = clamp(s / 0.3)
  seg(x0, topY, x1, topY, { w: 4, k: live })
  for (let i = 0; i < 9; i++) {
    const rk = clamp((s - 0.12 - i * 0.03) / 0.26)
    ring(x0 + 54 + i * 110, BASE - 22 * k, 18 * k, { w: 3, k: rk, color: A(0.6) })
  }
  // the parts, moving along it at a steady pace
  const pk = clamp((s - 0.34) / 0.3)
  if (pk <= 0) return
  const run = x1 - x0
  for (let i = 0; i < 7; i++) {
    const at = (((s - 0.34) * 190 + i * 150) % (run + 140)) - 70
    const x = x0 + at
    if (x < x0 - 50 || x > x1 + 10) continue
    const edge = clamp(Math.min(x - x0, x1 - x - 46) / 60)
    const size = 46 * k
    if (i % 3 === 1) {
      // one part in three is further along: it has its hole cut
      bar(x, topY - size, size, size, { k: pk * edge, color: null, line: A(), lw: 3.5 })
      ring(x + size / 2, topY - size / 2, 8, { w: 3, k: pk * edge, color: I(0.9) })
    } else {
      bar(x, topY - size, size, size, { k: pk * edge, color: null, line: A(), lw: 3.5 })
    }
  }
  // the head that works on them, coming down as each part passes under it
  const hx = CX + 190
  const beat = ((s - 0.34) * 190) % 150 / 150
  const drop = Math.max(0, Math.sin(Math.PI * beat)) * 52
  seg(hx, BASE - 330 * k, hx, topY - 120 * k + drop, { w: 5, k: clamp((s - 0.4) / 0.3) })
  bar(hx - 26, topY - 124 * k + drop, 52, 18, { k: clamp((s - 0.46) / 0.3), color: A() })
}

const NODES = Array.from({ length: 9 }, (_, i) => ({
  x: CX - 400 + (i % 3) * 200 + (hash(i * 7.3) - 0.5) * 150 + Math.floor(i / 3) * 95,
  y: BASE - 110 - Math.floor(i / 3) * 112 - hash(i * 2.7) * 60,
  d: hash(i * 5.1) * 0.5,
}))
const EDGES = (() => {
  const out = []
  for (let i = 0; i < NODES.length; i++) {
    for (let j = i + 1; j < NODES.length; j++) {
      if (Math.hypot(NODES[i].x - NODES[j].x, NODES[i].y - NODES[j].y) < 265) out.push([i, j])
    }
  }
  return out
})()
const WALK = [0, 3, 5, 8]

function network(k, s) {
  const at = i => {
    const n = NODES[i]
    const up = settle(clamp((s - 0.08 - n.d * 0.5) / 0.45))
    return [n.x, lerp(BASE, n.y, up * k)]
  }
  EDGES.forEach(([i, j], e) => {
    const ek = clamp((s - 0.4 - (e % 5) * 0.035) / 0.3)
    if (ek <= 0) return
    const a = at(i), b = at(j)
    seg(a[0], a[1], b[0], b[1], { w: 2, k: ek, color: A(0.42) })
  })
  for (let i = 0; i < NODES.length; i++) {
    const p = at(i)
    const nk = clamp((s - 0.08 - NODES[i].d * 0.5) / 0.3)
    ring(p[0], p[1], 13, { w: 4, k: nk, fill: GROUND })
  }
  // one message finding its way across
  const mk = clamp((s - 0.62) / 0.2)
  if (mk <= 0) return
  const u = clamp((s - 0.62) / 0.62) * (WALK.length - 1)
  const i = Math.min(WALK.length - 2, Math.floor(u))
  const a = at(WALK[i]), b = at(WALK[i + 1])
  const e = easeInOut(u - i)
  ring(lerp(a[0], b[0], e), lerp(a[1], b[1], e), 8, { w: 2, k: mk, color: I(), fill: I() })
}

const THINGS = [[aBuilding, 1.55], [tokens, 1.7], [leg, 1.5], [turbine, 1.05], [conveyor, 1.4], [network, 1.35]]

// ---------------------------------------------------------------- draw
function seek(t) {
  t = clamp(t, 0, DUR - 1e-4)
  c.setTransform(1, 0, 0, 1, 0, 0)
  c.fillStyle = GROUND
  c.fillRect(0, 0, W, H)

  // the same faint ruling as the drafting table of the other films
  c.save()
  c.strokeStyle = LINE
  c.lineWidth = 1
  c.beginPath()
  for (let x = 40; x < W; x += 40) { c.moveTo(x + 0.5, 0); c.lineTo(x + 0.5, H) }
  for (let y = 40; y < H; y += 40) { c.moveTo(0, y + 0.5); c.lineTo(W, y + 0.5) }
  c.stroke()
  c.restore()

  THINGS.forEach(([draw, size], i) => {
    const s = t - (START + i * STEP)
    if (s <= 0 || s > LIFE) return
    const up = settle(clamp(s / 0.4))
    const down = easeIn(clamp((s - (LIFE - 0.34)) / 0.34))
    const k = up * (1 - down)
    if (k <= 0.004) return
    c.save()
    c.translate(CX, BASE)
    c.scale(size, size)
    c.translate(-CX, -BASE)
    draw(k, s)
    c.restore()
  })

  // the line itself, over everything, so that everything stands on it
  c.save()
  c.strokeStyle = A(0.85)
  c.lineWidth = 3
  c.beginPath()
  c.moveTo(0, BASE + 0.5)
  c.lineTo(W, BASE + 0.5)
  c.stroke()
  c.restore()
}

window.film = { width: W, height: H, fps: FPS, duration: DUR, poster: 1.25, seek, ready: Promise.resolve(true) }
