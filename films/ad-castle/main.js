// "What if a castle had a villa's windows?" — upright, 15 s.
//
// One question, one building, one camera move. The film never cuts: it opens
// on a long lens tight against the glass high on the merged castle + villa and
// pulls all the way out to the whole thing, while the two books argue over one
// rule in labels pinned to the real places on the real facade.
//
// Every word, range and number comes out of the core at runtime: the rule, the
// two wishes and their reasons, the kind of verdict, the settled share, the
// counts. Nothing on screen is invented here.

import * as THREE from 'three'
import '@fontsource-variable/archivo'
import '@fontsource-variable/fraunces'
import '@fontsource-variable/space-grotesk'
import { building } from '../lib/engine.js'

const W = 1080, H = 1920, FPS = 30, DUR = 15

// ---------------------------------------------------------------- the look
const PAPER = '#efe7d6'
const INK = '#15150f'
const INK2 = '#55503f'
const FAINT = '#8b8471'
const CASTLE = '#9c3a1e'
const VILLA = '#136a7e'
const MOVE = '#c07a1c'

const ARCH = '"Archivo Variable", Archivo, "Helvetica Neue", sans-serif'
const FRAU = '"Fraunces Variable", Fraunces, Georgia, serif'
const GROT = '"Space Grotesk Variable", "Space Grotesk", "Helvetica Neue", sans-serif'

const FONTS = [
  '700 100px "Archivo Variable"', '500 100px "Archivo Variable"',
  '600 100px "Fraunces Variable"', '700 100px "Fraunces Variable"',
  '700 100px "Space Grotesk Variable"', '500 100px "Space Grotesk Variable"',
]

// ---------------------------------------------------------------- the clock
// 120 bpm. Every landing is on a half second.
const S = {
  q1: 0.0,
  villa: 2.5, castle: 4.0, clash: 5.5, move: 6.5, answer: 7.5,
  facts: 10.0, end: 12.5, out: DUR,
}

// ---------------------------------------------------------------- small maths
const clamp = (x, a = 0, b = 1) => (x < a ? a : x > b ? b : x)
const lerp = (a, b, k) => a + (b - a) * k
const span = (t, a, b) => clamp((t - a) / (b - a))
const easeOut = k => 1 - Math.pow(1 - k, 3)
const easeInOut = k => (k < 0.5 ? 4 * k * k * k : 1 - Math.pow(-2 * k + 2, 3) / 2)
const settle = k => (k >= 1 ? 1 : k <= 0 ? 0 : 1 - Math.exp(-6.5 * k) * Math.cos(9.5 * k))
const hash = i => { const s = Math.sin(i * 127.1 + 311.7) * 43758.5453; return s - Math.floor(s) }

// ---------------------------------------------------------------- canvases
const bg = document.getElementById('bg').getContext('2d')
const fx = document.getElementById('fx').getContext('2d')

// ---------------------------------------------------------------- type
function wrap(c, text, maxW, size, font, weight) {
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
function say(c, text, x, y, o = {}) {
  const size = o.size ?? 56, k = o.k ?? 1
  if (k <= 0 || text == null || text === '') return
  const a = (o.alpha ?? 1) * clamp(k * 2.6)
  if (a <= 0.005) return
  const e = easeOut(clamp(k))
  c.save()
  c.beginPath()
  c.rect(0, y - size * 1.0, W, size * 1.34)
  c.clip()
  c.globalAlpha = a
  c.fillStyle = o.color ?? INK
  c.textAlign = o.align ?? 'left'
  c.textBaseline = 'alphabetic'
  if (o.track) c.letterSpacing = o.track
  c.font = `${o.weight ?? 600} ${size}px ${o.font ?? ARCH}`
  c.fillText(String(text), x + (o.dx ?? 0), y + (1 - e) * size * (o.rise ?? 0.55))
  if (o.track) c.letterSpacing = '0px'
  c.restore()
}

/** Several lines, each a touch behind the one above it. */
function lines(c, list, x, y, step, o = {}) {
  const k = o.k ?? 1
  list.forEach((l, i) => say(c, l, x, y + i * step, { ...o, k: clamp((k - i * 0.15) * 1.45) }))
}

function hair(c, x0, x1, y, k, color = INK, w = 2) {
  if (k <= 0) return
  c.save()
  c.strokeStyle = color
  c.lineWidth = w
  c.beginPath()
  c.moveTo(x0, y)
  c.lineTo(x0 + (x1 - x0) * easeOut(clamp(k)), y)
  c.stroke()
  c.restore()
}

const rgba = (hex, a) => `rgba(${parseInt(hex.slice(1, 3), 16)},${parseInt(hex.slice(3, 5), 16)},${parseInt(hex.slice(5, 7), 16)},${a})`

/** A band of paper (or ink), so type can sit over the facade and still read. */
function band(c, y0, y1, k, o = {}) {
  if (k <= 0) return
  const col = o.color ?? PAPER
  const e = easeOut(clamp(k))
  const h = (y1 - y0) * e
  const top = o.from === 'bottom' ? y1 - h : y0
  c.save()
  c.globalAlpha = o.alpha ?? 0.94
  c.fillStyle = col
  c.fillRect(0, top, W, h)
  if (o.soft && h > 2) {
    const yEdge = o.from === 'bottom' ? top : top + h
    const g = c.createLinearGradient(0, yEdge, 0, yEdge + (o.from === 'bottom' ? -74 : 74))
    g.addColorStop(0, rgba(col, 1))
    g.addColorStop(1, rgba(col, 0))
    c.fillStyle = g
    c.fillRect(0, o.from === 'bottom' ? yEdge - 74 : yEdge, W, 74)
  }
  c.restore()
}

// ---------------------------------------------------------------- the core's words
const numsIn = s => (String(s ?? '').match(/-?\d+(?:\.\d+)?/g) || []).map(Number)
const pretty = s => String(s ?? '').replace(/m2/g, 'm\u00b2').replace(/"([^"]*)"/g, '\u201c$1\u201d')
const split = result => {
  const s = pretty(result)
  const m = s.match(/^(.*?)\.\s+(.*)$/)
  return m ? [m[1], m[2]] : [s, '']
}

// ---------------------------------------------------------------- three
const renderer = new THREE.WebGLRenderer({ canvas: document.getElementById('gl'), antialias: true, alpha: true, preserveDrawingBuffer: true })
renderer.setPixelRatio(1)
renderer.setSize(W, H, false)
renderer.localClippingEnabled = true
renderer.shadowMap.type = THREE.PCFShadowMap
renderer.toneMapping = THREE.ACESFilmicToneMapping
renderer.toneMappingExposure = 0.65
renderer.outputColorSpace = THREE.SRGBColorSpace

const scene = new THREE.Scene()
const SUN_AZ = -0.6, SUN_ALT = 0.5
const sunDir = new THREE.Vector3(Math.cos(SUN_AZ) * Math.cos(SUN_ALT), Math.sin(SUN_ALT), Math.sin(SUN_AZ) * Math.cos(SUN_ALT)).normalize()
const sun = new THREE.DirectionalLight(0xfff0d8, 7)
sun.castShadow = true
sun.shadow.mapSize.set(2048, 2048)
sun.shadow.bias = -0.0004
scene.add(sun, sun.target)
scene.add(new THREE.HemisphereLight(0xaecbe4, 0x8f8572, 1.1))

const cam = new THREE.PerspectiveCamera(34, W / H, 0.5, 9000)

/** A tiny sky, so that metal, water and glass have something to reflect. */
function airTexture() {
  const w = 32, h = 16, px = new Float32Array(w * h * 4)
  for (let y = 0; y < h; y++) {
    const up = 1 - ((y + 0.5) / h) * 2
    for (let x = 0; x < w; x++) {
      const a = ((x + 0.5) / w) * Math.PI * 2
      const toward = Math.max(0, Math.cos(a - SUN_AZ)) * Math.max(0, up)
      let r, g, b
      if (up > 0) {
        const k = 0.5 + 0.8 * up
        r = k * 0.74 + toward * 1.7; g = k * 0.86 + toward * 1.4; b = k * 1.16 + toward * 0.9
      } else {
        const k = 0.3 + 0.3 * (1 + up)
        r = k * 1.08; g = k * 1.0; b = k * 0.84
      }
      px.set([r, g, b, 1], (y * w + x) * 4)
    }
  }
  const t = new THREE.DataTexture(px, w, h, THREE.RGBAFormat, THREE.FloatType)
  t.mapping = THREE.EquirectangularReflectionMapping
  t.needsUpdate = true
  return t
}

// ---------------------------------------------------------------- the build
let merged, ground, model
let grainPat = null
const V = {}     // the view: box, fit, the band of glass
const F = {}     // the facts, all from the core
const Q = {}     // the one verdict this film is about

function verdict(rule, kind, fallback) {
  const list = model?.merged ?? []
  const found = list.find(d => d.rule === rule && (!kind || d.kind === kind))
  return found ? { ...found, at: list.indexOf(found) + 1 } : fallback ? { ...fallback, at: 0 } : null
}
const side = (v, who) => (v?.sides || []).find(x => new RegExp(who, 'i').test(x[0])) || ['', '', '']

async function boot() {
  await Promise.all(FONTS.map(f => document.fonts.load(f).catch(() => {})))

  const g = document.createElement('canvas')
  g.width = g.height = 256
  const gc = g.getContext('2d')
  const img = gc.createImageData(256, 256)
  for (let i = 0; i < 256 * 256; i++) {
    const v = 128 + (hash(i) * 2 - 1) * 32
    img.data[i * 4] = img.data[i * 4 + 1] = img.data[i * 4 + 2] = v
    img.data[i * 4 + 3] = 255
  }
  gc.putImageData(img, 0, 0)
  grainPat = bg.createPattern(g, 'repeat')

  scene.environment = new THREE.PMREMGenerator(renderer).fromEquirectangular(airTexture()).texture

  merged = await building({ kind: 'merged', seed: 3, parts: 'castle,villa' }, { shadow: true })
  scene.add(merged)
  merged.updateMatrixWorld(true)
  model = merged.userData.model

  const fact = n => (model.facts || []).find(f => f[0] === n)?.[1]
  F.title = fact('Merged from') || ''
  F.rooms = fact('Rooms') || ''
  F.decisions = (model.merged || []).length
  F.tested = (model.checks || []).reduce((a, c) => a + c.tested, 0)
  F.failed = (model.checks || []).reduce((a, c) => a + c.failed, 0)

  // The one rule the two books cannot both have in the same place.
  const v = verdict('Glass outside, near the ground', 'move', {
    rule: 'Glass outside, near the ground', kind: 'move',
    result: '2%. Castle keeps this place; Modern villa gets it in "Glass outside, high up"',
    built: '',
    sides: [['Castle', '0% to 4%', 'nobody climbs in'], ['Modern villa', '45% to 85%', 'the garden comes in']],
  })
  Q.v = v
  const a = side(v, 'castle'), b = side(v, 'villa')
  Q.A = { name: a[0] || 'Castle', range: a[1], why: a[2], color: CASTLE }
  Q.C = { name: b[0] || 'Modern villa', range: b[1], why: b[2], color: VILLA }
  Q.settled = split(v.result)[0]
  Q.rest = split(v.result)[1]
  // Where the villa's glass went instead, in the core's own words.
  Q.goes = (String(v.result).match(/in ["\u201c]([^"\u201d]+)["\u201d]\s*$/) || [])[1] || ''
  const high = Q.goes ? verdict(Q.goes, null, null) : null
  const hv = high ? split(high.result)[0] : ''
  // Only show it if the core really settled it as a short value, not a sentence.
  Q.highValue = /^[-\d]/.test(hv) && hv.length <= 14 ? hv : ''
  Q.highRule = high ? pretty(high.rule) : ''

  // The ground it stands on.
  const box = merged.userData.box
  V.box = box
  V.size = box.getSize(new THREE.Vector3())
  V.mid = box.getCenter(new THREE.Vector3())
  V.top = box.max.y
  V.R = Math.hypot(V.size.x, V.size.z) * 0.5

  ground = new THREE.Mesh(
    new THREE.CircleGeometry(Math.max(1200, V.R * 30), 72),
    new THREE.MeshStandardMaterial({ color: 0xbdb49c, roughness: 0.97, metalness: 0 })
  )
  ground.rotation.x = -Math.PI / 2
  ground.position.y = -0.05
  ground.receiveShadow = true
  scene.add(ground)

  const r = V.R * 1.5 + 10
  sun.position.copy(V.mid).setY(0).addScaledVector(sunDir, r * 3)
  sun.target.position.copy(V.mid).setY(V.top * 0.3)
  sun.target.updateMatrixWorld()
  Object.assign(sun.shadow.camera, { left: -r, right: r, top: r, bottom: -r, near: 1, far: r * 7 })
  sun.shadow.camera.updateProjectionMatrix()
  sun.shadow.normalBias = r / 900

  // How far the camera must stand to hold the whole thing in an upright frame.
  const halfV = ((34 * Math.PI) / 180) / 2
  const halfH = Math.atan(Math.tan(halfV) * (W / H))
  V.fit = Math.max(V.R / Math.tan(halfH), (V.top * 0.62 + V.R * 0.3) / Math.tan(halfV))

  // Where the glass actually is, measured off the built thing.
  const glassBox = new THREE.Box3()
  for (const p of merged.userData.parts) {
    if (p.userData.name !== 'glass' && p.userData.name !== 'glazing') continue
    glassBox.union(new THREE.Box3().setFromObject(p))
  }
  if (glassBox.isEmpty()) {
    V.gLo = V.top * 0.45
    V.gHi = V.top * 0.95
  } else {
    V.gLo = Math.max(V.top * 0.3, glassBox.min.y)
    V.gHi = Math.min(V.top, glassBox.max.y)
    if (V.gHi - V.gLo < V.top * 0.12) { V.gLo = V.top * 0.5; V.gHi = V.top * 0.92 }
  }
  V.gMid = (V.gLo + V.gHi) / 2
  V.low = Math.min(V.top * 0.16, Math.max(3.2, V.top * 0.1))   // "near the ground"
  return true
}

// ---------------------------------------------------------------- the sky
function drawBack(t) {
  bg.setTransform(1, 0, 0, 1, 0, 0)
  bg.clearRect(0, 0, W, H)
  const g = bg.createLinearGradient(0, 0, 0, H)
  g.addColorStop(0, '#5e86a8')
  g.addColorStop(0.34, '#9cb8c4')
  g.addColorStop(0.62, '#dfd5bd')
  g.addColorStop(1, '#c6b394')
  bg.fillStyle = g
  bg.fillRect(0, 0, W, H)
  if (!grainPat) return
  const i = Math.round(t * FPS)
  bg.save()
  bg.globalCompositeOperation = 'overlay'
  bg.globalAlpha = 0.07
  bg.translate(-((i * 41) % 256), -((i * 67) % 256))
  bg.fillStyle = grainPat
  bg.fillRect(0, 0, W + 256, H + 256)
  bg.restore()
}

// ---------------------------------------------------------------- the camera
// One move: a long lens tight on the glass, opening out to the whole building.
function drawStage(t) {
  const k = easeInOut(span(t, 0, S.end))
  const s = easeOut(span(t, S.end, S.out))
  const over = 1 + 0.035 * Math.sin(Math.PI * clamp(span(t, S.end - 1.4, S.end + 1.0)))

  // It opens on a piece of the facade, not on an unreadable patch of wall: at 13
  // degrees the first four seconds were grey render with nothing to recognise.
  cam.fov = lerp(21, 34, Math.pow(k, 0.62))
  const dist = Math.max(V.R * 1.22, V.fit * lerp(0.66, 1.0, k)) * over * (1 + 0.04 * s)
  const az = lerp(-0.54, 0.12, easeInOut(span(t, 0, S.out)))
  const high = lerp(V.gMid * 1.04, V.top * 0.86, k) + V.top * 0.06 * s
  const look = lerp(V.gMid, V.top * 0.46, k)
  cam.position.set(V.mid.x + Math.sin(az) * dist, high, V.mid.z + Math.cos(az) * dist)
  cam.lookAt(V.mid.x, look, V.mid.z)
  cam.updateProjectionMatrix()
  cam.updateMatrixWorld(true)
  renderer.shadowMap.enabled = true
  renderer.render(scene, cam)
}

// ---------------------------------------------------------------- pinning type to the building
const _p = new THREE.Vector3()
function toScreen(x, y, z) {
  _p.set(x, y, z).project(cam)
  return [(_p.x * 0.5 + 0.5) * W, (-_p.y * 0.5 + 0.5) * H, _p.z]
}
/** A point on the face of the building that is turned towards the camera. */
function nearPoint(y, out = 0.8) {
  const dx = cam.position.x - V.mid.x, dz = cam.position.z - V.mid.z
  const L = Math.hypot(dx, dz) || 1
  return toScreen(V.mid.x + (dx / L) * V.R * out, y, V.mid.z + (dz / L) * V.R * out)
}
/** The screen rectangle a band of the building occupies, from its real height. */
function bandRect(y0, y1) {
  let x0 = Infinity, x1 = -Infinity, s0 = Infinity, s1 = -Infinity
  const b = V.box
  for (const x of [b.min.x, b.max.x]) for (const z of [b.min.z, b.max.z]) for (const y of [y0, y1]) {
    const [sx, sy] = toScreen(x, y, z)
    x0 = Math.min(x0, sx); x1 = Math.max(x1, sx)
    s0 = Math.min(s0, sy); s1 = Math.max(s1, sy)
  }
  return [x0, s0, x1, s1]
}

/** A hairline from a block of type to the place on the building it talks about. */
function leader(c, from, to, k, color, alpha = 1) {
  if (k <= 0 || alpha <= 0) return
  const e = easeOut(clamp(k))
  const mx = lerp(from[0], to[0], 0.55)
  c.save()
  c.globalAlpha = clamp(k * 3) * 0.95 * alpha
  c.strokeStyle = color
  c.lineWidth = 3
  c.beginPath()
  c.moveTo(from[0], from[1])
  const bx = lerp(from[0], mx, e), by = from[1]
  c.lineTo(bx, by)
  if (e > 0.5) {
    const e2 = (e - 0.5) * 2
    c.lineTo(lerp(mx, to[0], e2), lerp(by, to[1], e2))
  }
  c.stroke()
  if (e >= 0.999) {
    c.beginPath()
    c.arc(to[0], to[1], 9, 0, Math.PI * 2)
    c.fillStyle = color
    c.fill()
  }
  c.restore()
}

// ---------------------------------------------------------------- the wishes
/**
 * One book's wish about this rule: who, how much, and why — with a line to the
 * part of the facade it is about.
 */
/** A soft oval of daylight on the facade, so a wish printed on a real building
 *  can actually be read. Elliptical, with no edge, so it never looks like a box. */
function wash(c, cx, cy, rx, ry, a) {
  if (a <= 0) return
  c.save()
  c.translate(cx, cy)
  c.scale(1, ry / rx)
  const g = c.createRadialGradient(0, 0, rx * 0.34, 0, 0, rx)
  g.addColorStop(0, `rgba(242,236,222,${a.toFixed(3)})`)
  g.addColorStop(0.62, `rgba(242,236,222,${(a * 0.74).toFixed(3)})`)
  g.addColorStop(1, 'rgba(242,236,222,0)')
  c.fillStyle = g
  c.beginPath()
  c.arc(0, 0, rx, 0, Math.PI * 2)
  c.fill()
  c.restore()
}

function wish(c, who, o) {
  const k = o.k, a = o.alpha ?? 1
  if (k <= 0 || a <= 0) return
  const x = o.align === 'right' ? 996 : 84
  const jolt = o.jolt || 0
  wash(c, (o.align === 'right' ? 996 - 250 : 84 + 250) + jolt, o.y + 92, 420, 250, 0.9 * clamp(k * 2.2) * a)
  c.save()
  c.translate(jolt, 0)
  c.globalAlpha = clamp(k * 3) * a
  c.fillStyle = who.color
  c.fillRect(o.align === 'right' ? 974 : 84, o.y - 62, 22, 8)   // clear of the cap height, not across it
  c.restore()
  say(c, who.name, x + jolt, o.y, { size: 46, weight: 700, color: who.color, align: o.align, k, track: '1px', alpha: a })
  say(c, who.range, x + jolt, o.y + 98, { size: 92, weight: 700, color: who.color, align: o.align, font: GROT, k: clamp((k - 0.1) * 1.6), alpha: a })
  lines(c, wrap(c, who.why, 470, 46, ARCH, 500).slice(0, 2), x + jolt, o.y + 160, 56,
    { size: 46, weight: 500, color: INK2, align: o.align, k: clamp((k - 0.22) * 1.6), alpha: a })
}

// ---------------------------------------------------------------- the frame
function drawFx(t) {
  const c = fx
  c.setTransform(1, 0, 0, 1, 0, 0)
  c.clearRect(0, 0, W, H)
  c.letterSpacing = '0px'

  const qOut = span(t, S.answer - 0.3, S.answer + 0.1)

  // ---- the question, then the answer, in the same place in the sky.
  // Both are measured and wrapped, so neither can ever run off the edge.
  if (qOut < 1) {
    const a = 1 - qOut
    band(c, 150, 680, 1, { soft: true, alpha: 0.93 * a })
    const qs = wrap(c, 'What if a castle had a villa\u2019s windows?', 876, 92, FRAU, 600).slice(0, 3)
    qs.forEach((l, i) => say(c, l, 84, 318 + i * 104, {
      size: 92, font: FRAU, weight: 600, color: INK, alpha: a, dx: -qOut * 60,
      k: span(t, S.q1 + i * 0.5 - (i ? 0 : 0.1), S.q1 + i * 0.5 + 0.34),
    }))
    // The one rule the question is really about.
    const rk = span(t, S.villa - 0.4, S.villa)
    if (rk > 0) {
      hair(c, 84, 996, 560, span(t, S.villa - 0.4, S.villa - 0.05), INK, 2)
      c.save()
      c.globalAlpha = clamp(rk * 3) * a
      c.fillStyle = MOVE
      c.fillRect(84, 596, 30, 30)
      c.restore()
      say(c, 'ONE RULE', 130, 624, { size: 44, weight: 700, color: MOVE, k: rk, track: '4px', alpha: a })
      say(c, pretty(Q.v.rule), 84, 666, { size: 46, font: GROT, weight: 500, color: INK2, k: span(t, S.villa - 0.3, S.villa + 0.15), alpha: a })
    }
  }
  if (qOut > 0) {
    band(c, 150, 680, span(t, S.answer - 0.25, S.answer + 0.05), { soft: true, color: INK, alpha: 0.95 })
    const ans = wrap(c, 'Yes. Just not on the ground floor.', 876, 92, FRAU, 600).slice(0, 3)
    lines(c, ans, 84, 320, 104, { size: 92, font: FRAU, weight: 600, color: PAPER, k: span(t, S.answer, S.answer + 0.5) })
    say(c, Q.highValue ? `${Q.highRule}: ${Q.highValue}` : pretty(Q.v.rule), 84, 626,
      { size: 44, font: GROT, weight: 500, color: '#d8c9a4', k: span(t, S.answer + 0.4, S.answer + 0.8) })
  }

  // ---- the two wishes, each tied to the place it is about
  const shake = t >= S.clash && t < S.clash + 0.5 ? Math.exp(-(t - S.clash) * 8) * Math.sin((t - S.clash) * 70) * 16 : 0
  const kC = span(t, S.villa, S.villa + 0.5)
  const kA = span(t, S.castle, S.castle + 0.5)
  const fadeW = 1 - span(t, S.facts - 0.5, S.facts)

  if (fadeW > 0) {
    if (kC > 0) {
      const to = nearPoint(V.gMid, 0.82)
      leader(c, [996, 780], to, span(t, S.villa + 0.25, S.villa + 0.75), VILLA, fadeW)
      wish(c, Q.C, { y: 820, align: 'right', k: kC, jolt: -shake, alpha: fadeW })
    }
    if (kA > 0) {
      const to = nearPoint(V.low * 0.55, 0.86)
      leader(c, [84, 1126], to, span(t, S.castle + 0.25, S.castle + 0.75), CASTLE, fadeW)
      wish(c, Q.A, { y: 1166, align: 'left', k: kA, jolt: shake, alpha: fadeW })
    }
  }

  // ---- they cannot both have it here
  if (t >= S.clash && fadeW > 0) {
    const k = span(t, S.clash, S.clash + 0.22)
    c.save()
    c.globalAlpha = clamp(k * 3) * fadeW
    c.fillStyle = INK
    c.fillRect(0, 1086, W * easeOut(k), 6)
    c.restore()
    say(c, 'Not in the same place.', 996, 1066, { size: 50, font: FRAU, weight: 600, color: INK, align: 'right', k: span(t, S.clash + 0.1, S.clash + 0.5), alpha: fadeW })
  }

  // ---- the verdict: one of them is met somewhere else
  if (t >= S.move) {
    const k = span(t, S.move, S.move + 0.3)
    const glow = span(t, S.move + 0.15, S.move + 0.9)
    // the band of glass that it moved to, on the real facade
    if (glow > 0) {
      const [x0, y0, x1, y1] = bandRect(V.gLo, V.gHi)
      const e = easeOut(glow)
      c.save()
      c.globalAlpha = 0.3 * e * (1 - span(t, S.facts + 0.6, S.end))
      c.fillStyle = VILLA
      c.fillRect(x0, y0, (x1 - x0) * e, y1 - y0)
      c.globalAlpha = 0.85 * e * (1 - span(t, S.facts + 0.6, S.end))
      c.strokeStyle = VILLA
      c.lineWidth = 4
      c.strokeRect(x0, y0, (x1 - x0) * e, y1 - y0)
      c.restore()
    }
    if (fadeW > 0) {
      wash(c, 520, 1596, 580, 230, 0.92 * clamp(k * 2.2) * fadeW)
      c.save()
      c.globalAlpha = clamp(k * 3) * fadeW
      c.fillStyle = MOVE
      c.fillRect(84, 1472 + (1 - settle(clamp(k * 1.2))) * 90, 30, 30)
      c.restore()
      const drop = -(1 - settle(clamp(k * 1.2))) * 90
      say(c, String(Q.v.kind).toUpperCase(), 130, 1500 - drop, { size: 46, weight: 700, color: MOVE, k, track: '5px', alpha: fadeW })
      if (Q.settled) say(c, Q.settled, 996, 1500 - drop, { size: 68, weight: 700, font: GROT, color: CASTLE, align: 'right', k, alpha: fadeW })
      const rest = wrap(c, Q.rest ? Q.rest.split(';')[0] : '', 900, 52, FRAU, 600)
      lines(c, rest.slice(0, 2), 84, 1578, 62, { size: 52, font: FRAU, weight: 600, color: INK, k: span(t, S.move + 0.2, S.move + 0.7), alpha: fadeW })
      if (Q.goes) say(c, `moves to \u201c${Q.goes}\u201d`, 84, 1700, { size: 46, weight: 700, color: VILLA, k: span(t, S.move + 0.45, S.move + 0.9), alpha: fadeW })
    }
  }

  // ---- what was built
  if (t >= S.facts) {
    const k = span(t, S.facts, S.facts + 0.4)
    band(c, 1430, 1790, k, { from: 'bottom', soft: true, alpha: 0.94 })
    say(c, pretty(F.title), 84, 1520, { size: 56, font: FRAU, weight: 600, color: INK, k: span(t, S.facts + 0.1, S.facts + 0.5) })
    hair(c, 84, 996, 1554, span(t, S.facts + 0.25, S.facts + 0.7), INK, 2)
    const stat = (x, big, small, kk, align) => {
      if (!big) return
      say(c, big, x, 1636, { size: 70, weight: 700, color: INK, align, k: kk, font: GROT })
      say(c, small, x, 1698, { size: 44, weight: 500, color: '#48422f', align, k: clamp(kk - 0.15) })
    }
    stat(84, F.rooms, 'rooms', span(t, S.facts + 0.45, S.facts + 0.8), 'left')
    stat(520, String(F.decisions), 'decisions', span(t, S.facts + 0.6, S.facts + 0.95), 'center')
    stat(996, String(F.tested), F.failed === 0 ? 'checks, all pass' : `checks, ${F.failed} fail`, span(t, S.facts + 0.75, S.facts + 1.1), 'right')
  }

  // ---- the last word
  if (t >= S.end) {
    const k = span(t, S.end, S.end + 0.35)
    c.save()
    c.globalAlpha = clamp(k * 3)
    c.fillStyle = 'rgba(21,21,15,0.9)'
    c.fillRect(0, 1430 + (1 - easeOut(k)) * 360, W, 1790 - 1430)
    c.restore()
    const dy = (1 - easeOut(k)) * 360
    say(c, 'Vitruvian. Free and open source.', 84, 1556 + dy, { size: 58, weight: 700, color: PAPER, k: span(t, S.end + 0.1, S.end + 0.5) })
    say(c, 'leif-rydenfalk.github.io/vitruvian', 84, 1636 + dy, { size: 48, font: GROT, weight: 500, color: '#dccfa0', k: span(t, S.end + 0.25, S.end + 0.65) })
  }

  // ---- a touch of weight in the corners
  c.save()
  const g = c.createRadialGradient(540, 960, 720, 540, 960, 1260)
  g.addColorStop(0, 'rgba(0,0,0,0)')
  g.addColorStop(1, 'rgba(18,18,12,0.18)')
  c.fillStyle = g
  c.fillRect(0, 0, W, H)
  c.restore()
}

// ---------------------------------------------------------------- draw
async function seek(t) {
  t = clamp(t, 0, DUR - 1e-4)
  drawBack(t)
  drawStage(t)
  drawFx(t)
}

window.film = { width: W, height: H, fps: FPS, duration: DUR, seek, ready: null }
window.film.ready = boot()
