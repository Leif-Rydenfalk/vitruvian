// The ce-net design system, and the craft every film on this branch shares.
// Dark ground, one amber accent, three typefaces, no gradients for their own sake.
import * as THREE from 'three'

// ---------------------------------------------------------------- the tokens
export const GROUND = '#070807'
export const INK = '#f2f3ef'
export const INK2 = '#8a8f87'
export const AMBER = '#f5a524'
export const LINE = '#161813'     // the faint ruling of the drafting table

export const DISPLAY = '"Michroma", "Geist Variable", Geist, sans-serif'
export const TEXT = '"Geist Variable", Geist, "Helvetica Neue", sans-serif'
export const MONO = '"JetBrains Mono Variable", "JetBrains Mono", ui-monospace, monospace'

const FACES = [
  '400 100px "Michroma"',
  '400 100px "Geist Variable"', '500 100px "Geist Variable"', '600 100px "Geist Variable"',
  '400 100px "JetBrains Mono Variable"', '500 100px "JetBrains Mono Variable"', '700 100px "JetBrains Mono Variable"',
]
export const loadFonts = () => Promise.all(FACES.map(f => document.fonts.load(f).catch(() => {})))

// ---------------------------------------------------------------- small maths
export const clamp = (x, a = 0, b = 1) => (x < a ? a : x > b ? b : x)
export const lerp = (a, b, k) => a + (b - a) * k
export const span = (t, a, b) => clamp((t - a) / (b - a))
export const easeOut = k => 1 - Math.pow(1 - k, 3)
export const easeIn = k => k * k * k
export const easeInOut = k => (k < 0.5 ? 4 * k * k * k : 1 - Math.pow(-2 * k + 2, 3) / 2)
export const backOut = (k, s = 1.7) => 1 + (s + 1) * Math.pow(k - 1, 3) + s * Math.pow(k - 1, 2)
/** A spring: overshoots, wobbles, settles. */
export const settle = k => (k >= 1 ? 1 : k <= 0 ? 0 : 1 - Math.exp(-6.5 * k) * Math.cos(9.5 * k))
export const hash = i => { const s = Math.sin(i * 127.1 + 311.7) * 43758.5453; return s - Math.floor(s) }
/** Fades a colour towards the ground, which on this ground is the same as alpha. */
export const dim = (hex, k) => {
  const n = parseInt(hex.slice(1), 16), g = parseInt(GROUND.slice(1), 16)
  const mix = s => Math.round(lerp((g >> s) & 255, (n >> s) & 255, clamp(k)))
  return `rgb(${mix(16)},${mix(8)},${mix(0)})`
}

// ---------------------------------------------------------------- type
export function wrap(c, text, maxW, size, font, weight) {
  c.font = `${weight} ${size}px ${font}`
  const out = []
  let line = ''
  for (const word of String(text).split(/\s+/)) {
    const next = line ? line + ' ' + word : word
    if (line && c.measureText(next).width > maxW) { out.push(line); line = word } else line = next
  }
  if (line) out.push(line)
  return out
}

/** One line of type, rising out from behind its own baseline. */
export function say(c, text, x, y, o = {}) {
  const size = o.size ?? 48, k = o.k ?? 1
  if (k <= 0 || text == null || text === '') return
  const a = (o.alpha ?? 1) * clamp(k * 2.6)
  if (a <= 0.004) return
  const e = easeOut(clamp(k))
  c.save()
  c.beginPath()
  c.rect(0, y - size * 1.25, c.canvas.width, size * 1.55)
  c.clip()
  c.globalAlpha = a
  c.fillStyle = o.color ?? INK
  c.textAlign = o.align ?? 'left'
  c.textBaseline = 'alphabetic'
  if (o.track) c.letterSpacing = o.track
  c.font = `${o.weight ?? 500} ${size}px ${o.font ?? TEXT}`
  c.fillText(String(text), x, y + (1 - e) * size * (o.rise ?? 0.5))
  if (o.track) c.letterSpacing = '0px'
  c.restore()
}

export function lines(c, list, x, y, step, o = {}) {
  const k = o.k ?? 1
  list.forEach((l, i) => say(c, l, x, y + i * step, { ...o, k: clamp((k - i * 0.16) * 1.5) }))
}

/** A ruled line that draws itself from one end. */
export function hair(c, x0, x1, y, k, color = AMBER, w = 2) {
  if (k <= 0) return
  c.save()
  c.strokeStyle = color
  c.lineWidth = w
  c.lineCap = 'butt'
  c.beginPath()
  c.moveTo(x0, y)
  c.lineTo(x0 + (x1 - x0) * easeOut(clamp(k)), y)
  c.stroke()
  c.restore()
}

/** The witness tick at the end of a dimension. */
export function tick(c, x, y, h, k, color = AMBER, w = 2) {
  if (k <= 0) return
  c.save()
  c.globalAlpha = clamp(k * 2)
  c.strokeStyle = color
  c.lineWidth = w
  c.beginPath()
  c.moveTo(x, y - h / 2)
  c.lineTo(x, y + h / 2)
  c.stroke()
  c.restore()
}

// ---------------------------------------------------------------- the core's words
export const numsIn = s => (String(s ?? '').match(/-?\d+(?:\.\d+)?/g) || []).map(Number)
export const pretty = s => String(s ?? '').replace(/m2/g, 'm\u00b2').replace(/"([^"]*)"/g, '\u201c$1\u201d')
/** The figure a decision settled on, exactly as the core writes it. */
export function figureOf(result) {
  const head = pretty(result).split(/\.\s/)[0]
  const m = head.match(/-?\d+(?:\.\d+)?\s*(?:%|m\u00b2|m\b)?/)
  return m ? m[0].replace(/\s+/g, ' ').trim() : ''
}

// ---------------------------------------------------------------- the stage
/** Where a building has to stand to be held whole in a frame of this shape. */
export function fitOf(group, aspect, fov = 30) {
  const box = group.userData.box
  const size = box.getSize(new THREE.Vector3())
  const mid = box.getCenter(new THREE.Vector3())
  const top = Math.max(box.max.y, 1)
  const halfV = ((fov * Math.PI) / 180) / 2
  const halfH = Math.atan(Math.tan(halfV) * aspect)
  const R = Math.hypot(size.x, size.z) * 0.5
  return { box, size, mid, top, R, fit: Math.max(R / Math.tan(halfH), (top * 0.62 + R * 0.3) / Math.tan(halfV)) }
}

/**
 * Puts the camera on a ball around a building. `pitch` is in radians from the
 * ground: pi/2 looks straight down, 0.3 is a low three-quarter view.
 */
export function orbit(cam, f, { turn, pitch, dist, look = 0.34, fov = 30, aspect }) {
  cam.fov = fov
  cam.aspect = aspect
  const h = Math.sin(pitch), r = Math.cos(pitch)
  cam.position.set(f.mid.x + Math.sin(turn) * r * dist, f.top * 0.02 + h * dist, f.mid.z + Math.cos(turn) * r * dist)
  cam.lookAt(f.mid.x, f.top * look, f.mid.z)
  cam.updateProjectionMatrix()
}

/** A small dusk sky, for the little light that a dark building reflects. */
export function duskEnvironment(renderer) {
  const w = 24, h = 12, px = new Float32Array(w * h * 4)
  for (let y = 0; y < h; y++) {
    const up = 1 - ((y + 0.5) / h) * 2
    for (let x = 0; x < w; x++) {
      const a = ((x + 0.5) / w) * Math.PI * 2
      const toward = Math.max(0, Math.cos(a - 1.15)) * Math.max(0, up + 0.3)
      let r, g, b
      if (up > 0) {
        const k = 0.05 + 0.1 * up
        r = k * 0.6 + toward * 0.5; g = k * 0.72 + toward * 0.33; b = k * 1.1 + toward * 0.15
      } else {
        const k = 0.03 + 0.03 * (1 + up)
        r = k * 1.0; g = k * 0.95; b = k * 0.85
      }
      px.set([r, g, b, 1], (y * w + x) * 4)
    }
  }
  const t = new THREE.DataTexture(px, w, h, THREE.RGBAFormat, THREE.FloatType)
  t.mapping = THREE.EquirectangularReflectionMapping
  t.needsUpdate = true
  const env = new THREE.PMREMGenerator(renderer).fromEquirectangular(t).texture
  t.dispose()
  return env
}

// ---------------------------------------------------------------- the plan
const SEG = /<path d="M(-?[\d.]+) (-?[\d.]+)L(-?[\d.]+) (-?[\d.]+)" stroke-width="(-?[\d.]+)" stroke="(#[0-9a-f]{6})"\/>/g
/**
 * The core's own plan of a storey, read back out of its SVG and put where the
 * building stands: metres, x to the east and z to the south, as the top-down
 * view of a building whose y is up. Walls keep the thickness they were drawn
 * with, so the drawing has the weight the building has.
 */
export function planOf(svg) {
  const segs = []
  for (const m of String(svg).matchAll(SEG)) {
    const [, ax, ay, bx, by, sw, stroke] = m
    const w = +sw / 20
    const wall = stroke === '#1b2730' && w >= 0.1
    const glass = stroke === '#3f7f9c'
    segs.push({
      a: [+ax / 20, +ay / 20], b: [+bx / 20, +by / 20],
      t: wall ? Math.max(w, 0.18) : glass ? 0.2 : 0.14,
      tone: wall ? 1 : glass ? 0.9 : 0.42,
      glass,
    })
  }
  if (!segs.length) return null
  let x0 = 1e9, z0 = 1e9, x1 = -1e9, z1 = -1e9
  for (const s of segs) for (const p of [s.a, s.b]) {
    x0 = Math.min(x0, p[0]); x1 = Math.max(x1, p[0])
    z0 = Math.min(z0, p[1]); z1 = Math.max(z1, p[1])
  }
  const cx = (x0 + x1) / 2, cz = (z0 + z1) / 2
  for (const s of segs) { s.a[0] -= cx; s.a[1] -= cz; s.b[0] -= cx; s.b[1] -= cz }
  // The order the drawing is made in: a sweep across the plan, so that the
  // hand seems to move over the paper instead of the walls popping at random.
  for (const s of segs) {
    const u = ((s.a[0] + s.b[0]) / 2 - (x0 - cx)) / Math.max(1, x1 - x0)
    const v = ((s.a[1] + s.b[1]) / 2 - (z0 - cz)) / Math.max(1, z1 - z0)
    s.ord = clamp(u * 0.72 + v * 0.28)
    s.len = Math.hypot(s.b[0] - s.a[0], s.b[1] - s.a[1])
  }
  segs.sort((p, q) => p.ord - q.ord)
  return { segs, width: x1 - x0, depth: z1 - z0, radius: Math.hypot(x1 - x0, z1 - z0) / 2 }
}

/**
 * The plan as flat ribbons on the ground, rebuilt every frame so that a frame
 * is drawn from nothing but its own time. `draw(reveal, alpha)` lets the
 * drawing grow: each wall runs out from one end, and glows while it is wet.
 */
export function planRibbons(plan, { y = 0.05, max = 1400 } = {}) {
  const segs = plan.segs.slice(0, max)
  const geo = new THREE.BufferGeometry()
  const pos = new Float32Array(segs.length * 18)
  const col = new Float32Array(segs.length * 18)
  geo.setAttribute('position', new THREE.BufferAttribute(pos, 3))
  geo.setAttribute('color', new THREE.BufferAttribute(col, 3))
  const mat = new THREE.MeshBasicMaterial({ vertexColors: true, side: THREE.DoubleSide, toneMapped: false, depthWrite: false })
  const mesh = new THREE.Mesh(geo, mat)
  mesh.renderOrder = 2
  mesh.frustumCulled = false
  const amber = new THREE.Color(AMBER), ink = new THREE.Color(INK), ground = new THREE.Color(GROUND)
  const c = new THREE.Color()
  const draw = (reveal, alpha = 1) => {
    let n = 0
    if (alpha > 0.004) for (const s of segs) {
      const k = clamp((reveal - s.ord * 0.92) / 0.075)
      if (k <= 0) continue
      const e = easeOut(k)
      const ex = lerp(s.a[0], s.b[0], e), ez = lerp(s.a[1], s.b[1], e)
      const dx = (s.b[0] - s.a[0]) / Math.max(s.len, 1e-4), dz = (s.b[1] - s.a[1]) / Math.max(s.len, 1e-4)
      const w = s.t / 2
      const nx = -dz * w, nz = dx * w
      // the end that is still being drawn is hot, the dry line is the token amber
      c.copy(s.glass ? ink : amber).lerp(ink, k < 1 ? 0.55 * (1 - k * 0.4) : 0)
      c.lerp(ground, 1 - clamp(alpha * s.tone * (k < 1 ? 1 : 0.92)))
      const p = [
        s.a[0] + nx, s.a[1] + nz, s.a[0] - nx, s.a[1] - nz,
        ex - nx, ez - nz, s.a[0] + nx, s.a[1] + nz,
        ex - nx, ez - nz, ex + nx, ez + nz,
      ]
      for (let i = 0; i < 6; i++) {
        pos[n * 3] = p[i * 2]; pos[n * 3 + 1] = y; pos[n * 3 + 2] = p[i * 2 + 1]
        col[n * 3] = c.r; col[n * 3 + 1] = c.g; col[n * 3 + 2] = c.b
        n++
      }
    }
    geo.setDrawRange(0, n)
    geo.attributes.position.needsUpdate = true
    geo.attributes.color.needsUpdate = true
    mesh.visible = n > 0
  }
  draw(0, 0)
  return { mesh, draw, segs }
}
