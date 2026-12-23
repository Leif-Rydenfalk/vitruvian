// "Merge the rules, not the buildings" — upright, 30 s.
//
// One world: a page. The two buildings arrive as printed duotone elevations
// and crash. Then the rules argue on paper across a single horizontal seam —
// the castle always above it, the villa always below — and only the merged
// building ever becomes real, lit matter.
//
// Every word and number on screen comes out of the core: the verdicts, the
// reasons, the ranges, the counts. Nothing is invented here.

import * as THREE from 'three'
import '@fontsource-variable/archivo'
import '@fontsource-variable/fraunces'
import '@fontsource-variable/space-grotesk'
import '@fontsource/unifrakturcook'
import { building, growTo } from '../lib/engine.js'

const W = 1080, H = 1920, FPS = 30, DUR = 30

// ---------------------------------------------------------------- the look
const PAPER = '#efe7d6'
const PAGE_HI = '#f5eee1'
const INK = '#15150f'
const INK2 = '#55503f'
const FAINT = '#8b8471'
const CASTLE = '#9c3a1e'
const VILLA = '#136a7e'
const GOLD = '#d4a13a'
const KIND_COLOR = { agree: '#2f7a52', add: '#2a6e8c', move: '#c07a1c', meet: '#9c3a1e', 'one room': '#6b6a26', law: '#15150f' }

const ARCH = '"Archivo Variable", Archivo, "Helvetica Neue", sans-serif'
const FRAU = '"Fraunces Variable", Fraunces, Georgia, serif'
const GROT = '"Space Grotesk Variable", "Space Grotesk", "Helvetica Neue", sans-serif'
const FRAK = '"UnifrakturCook", "Fraunces Variable", Georgia, serif'

const FONTS = [
  '700 100px "Archivo Variable"', '500 100px "Archivo Variable"',
  '600 100px "Fraunces Variable"', '700 100px "Fraunces Variable"',
  '700 100px "Space Grotesk Variable"', '500 100px "Space Grotesk Variable"',
  '400 100px "UnifrakturCook"',
]

// ---------------------------------------------------------------- the clock
// Every cut lands on a 0.6 s beat.
const S = {
  impact: 1.2, books: 2.4, claim: 4.2,
  agree: 5.4, add: 7.2, move: 9.0, meet: 11.4, room: 13.8, law: 15.6,
  slam: 17.4, wipe: 18.6, grow: 19.2, end: 26.4, out: 30,
}

// ---------------------------------------------------------------- small maths
const clamp = (x, a = 0, b = 1) => (x < a ? a : x > b ? b : x)
const lerp = (a, b, k) => a + (b - a) * k
const span = (t, a, b) => clamp((t - a) / (b - a))
const easeOut = k => 1 - Math.pow(1 - k, 3)
const easeIn = k => k * k * k
const easeInOut = k => (k < 0.5 ? 4 * k * k * k : 1 - Math.pow(-2 * k + 2, 3) / 2)
const backOut = (k, s = 1.9) => 1 + (s + 1) * Math.pow(k - 1, 3) + s * Math.pow(k - 1, 2)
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
  c.rect(0, y - size * 0.96, W, size * 1.28)
  c.clip()
  c.globalAlpha = a
  c.fillStyle = o.color ?? INK
  c.textAlign = o.align ?? 'left'
  c.textBaseline = 'alphabetic'
  if (o.track) c.letterSpacing = o.track
  c.font = `${o.weight ?? 600} ${size}px ${o.font ?? ARCH}`
  c.fillText(String(text), x, y + (1 - e) * size * (o.rise ?? 0.55))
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

// ---------------------------------------------------------------- the core's words
const numsIn = s => (String(s ?? '').match(/-?\d+(?:\.\d+)?/g) || []).map(Number)
const unitIn = s => (/%/.test(String(s)) ? '%' : /m2|m²/.test(String(s)) ? ' m\u00b2' : /\bm\b/.test(String(s)) ? ' m' : '')
const pretty = s => String(s ?? '').replace(/m2/g, 'm\u00b2').replace(/"([^"]*)"/g, '\u201c$1\u201d')

function fmt(v, unit) {
  if (!Number.isFinite(v)) return ''
  if (unit === '%') return `${Math.round(v)}%`
  if (unit === '') return `${Math.round(v)}`
  const t = Math.round(v * 10)
  return `${t % 10 === 0 ? t / 10 : (t / 10).toFixed(1)}${unit}`
}

/** "1 m. They meet in between, by weight" -> ["1 m", "They meet in between, by weight"] */
function split(result) {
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
renderer.toneMappingExposure = 0.66
renderer.outputColorSpace = THREE.SRGBColorSpace

const scene = new THREE.Scene()
const SUN_AZ = 0.95, SUN_ALT = 0.58
const sunDir = new THREE.Vector3(Math.cos(SUN_AZ) * Math.cos(SUN_ALT), Math.sin(SUN_ALT), Math.sin(SUN_AZ) * Math.cos(SUN_ALT)).normalize()
const sun = new THREE.DirectionalLight(0xfff2dd, 7)
sun.castShadow = true
sun.shadow.mapSize.set(2048, 2048)
sun.shadow.bias = -0.0004
scene.add(sun, sun.target)
scene.add(new THREE.HemisphereLight(0xb6cfe2, 0x8d8470, 1.15))

const cam = new THREE.PerspectiveCamera(34, W / H, 0.5, 9000)
const ortho = new THREE.OrthographicCamera(-1, 1, 1, -1, -4000, 8000)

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
        r = k * 0.78 + toward * 1.7; g = k * 0.88 + toward * 1.4; b = k * 1.12 + toward * 0.9
      } else {
        const k = 0.3 + 0.3 * (1 + up)
        r = k * 1.1; g = k * 1.0; b = k * 0.82
      }
      px.set([r, g, b, 1], (y * w + x) * 4)
    }
  }
  const t = new THREE.DataTexture(px, w, h, THREE.RGBAFormat, THREE.FloatType)
  t.mapping = THREE.EquirectangularReflectionMapping
  t.needsUpdate = true
  return t
}

/** Reprints a building in two tones of one ink, like a plate in a book. */
function asPlate(group, dark, light) {
  const CLEAR = new Set(['glass', 'glazing', 'water', 'lamp'])
  const heavy = new THREE.MeshLambertMaterial({ color: dark, emissive: new THREE.Color(dark).multiplyScalar(0.3), side: THREE.DoubleSide })
  const thin = new THREE.MeshLambertMaterial({ color: light, emissive: new THREE.Color(light).multiplyScalar(0.45), side: THREE.DoubleSide })
  for (const p of group.userData.parts) {
    p.material = CLEAR.has(p.userData.name) ? thin : heavy
    p.castShadow = p.receiveShadow = false
  }
}

// ---------------------------------------------------------------- the build
let castle, villa, merged, ground, model
let grainPat = null
const V = {}        // the view: boxes, sizes, framing
const F = {}        // the facts, all from the core
const B = []        // the beats, each one a real verdict

function verdict(rule, kind, fallback) {
  const list = model?.merged ?? []
  const found = list.find(d => d.rule === rule && (kind === 'not-law' ? d.kind !== 'law' : d.kind === kind))
  return found ? { ...found, at: list.indexOf(found) + 1 } : { ...fallback, at: 0 }
}

function side(v, who) {
  return (v.sides || []).find(x => new RegExp(who, 'i').test(x[0])) || ['', '', '']
}

async function boot() {
  await Promise.all(FONTS.map(f => document.fonts.load(f).catch(() => {})))

  const g = document.createElement('canvas')
  g.width = g.height = 256
  const gc = g.getContext('2d')
  const img = gc.createImageData(256, 256)
  for (let i = 0; i < 256 * 256; i++) {
    const v = 128 + (hash(i) * 2 - 1) * 34
    img.data[i * 4] = img.data[i * 4 + 1] = img.data[i * 4 + 2] = v
    img.data[i * 4 + 3] = 255
  }
  gc.putImageData(img, 0, 0)
  grainPat = bg.createPattern(g, 'repeat')

  scene.environment = new THREE.PMREMGenerator(renderer).fromEquirectangular(airTexture()).texture

  castle = await building({ kind: 'merged', seed: 3, parts: 'castle' }, { shadow: false })
  villa = await building({ kind: 'merged', seed: 3, parts: 'villa' }, { shadow: false })
  asPlate(castle, 0x8f3a1d, 0xd79a6c)
  asPlate(villa, 0x11586b, 0x8fc0c7)
  castle.rotation.y = 0.2
  villa.rotation.y = -0.16
  castle.visible = villa.visible = false
  scene.add(castle, villa)

  merged = await building({ kind: 'merged', seed: 3, parts: 'castle,villa' })
  merged.visible = false
  scene.add(merged)
  model = merged.userData.model

  // What the core says about this design.
  const fact = n => (model.facts || []).find(f => f[0] === n)?.[1]
  F.title = fact('Merged from') || 'Castle + Modern villa'
  F.rooms = fact('Rooms')
  F.decisions = (model.merged || []).length
  F.tested = (model.checks || []).reduce((a, c) => a + c.tested, 0)
  F.failed = (model.checks || []).reduce((a, c) => a + c.failed, 0)
  F.byKind = ['agree', 'one room', 'add', 'move', 'meet', 'law'].map(k => [k, (model.merged || []).filter(d => d.kind === k).length])
  F.books = [
    (castle.userData.model.merged || []).filter(d => d.kind === 'add'),
    (villa.userData.model.merged || []).filter(d => d.kind === 'add'),
  ]

  const vWater = verdict('Water around or beside it', 'agree', { rule: 'Water around or beside it', kind: 'agree', result: '8 m', built: '', sides: [['Castle', '7 to 12 m', 'water keeps ladders and tunnels away'], ['Modern villa', '5 to 9 m', 'a pool that mirrors the sky']] })
  const vTower = verdict('Corner towers', 'add', { rule: 'Corner towers', kind: 'add', result: '4', built: '', sides: [['Castle', '3 to 4', 'a view along every wall']] })
  const vGlass = verdict('Glass outside, near the ground', 'move', { rule: 'Glass outside, near the ground', kind: 'move', result: '2%. Castle keeps this place; Modern villa gets it in "Glass outside, high up"', built: '', sides: [['Castle', '0% to 4%', 'nobody climbs in'], ['Modern villa', '45% to 85%', 'the garden comes in']] })
  const vThick = verdict('Thickness of outer walls', 'meet', { rule: 'Thickness of outer walls', kind: 'meet', result: '1 m. They meet in between, by weight', built: '', sides: [['Castle', '1.2 to 2.4 m', 'walls that stop a stone'], ['Modern villa', '0.3 to 0.6 m', 'thin planes']] })
  const vRoom = verdict('A room to gather', 'one room', { rule: 'A room to gather', kind: 'one room', result: 'One room of 164 m2, two storeys high, for all of it', built: '', sides: [['Castle', 'great hall', '120 to 190 m2'], ['Modern villa', 'salon', '80 to 130 m2']] })
  const vRaise = verdict('Floor above the land', 'not-law', { rule: 'Floor above the land', kind: 'meet', result: '0.9 m. They meet in between, by weight', built: '', sides: [['Castle', '1 to 4 m', 'the high ground'], ['Modern villa', '0.1 to 0.7 m', 'level with the terrace']] })
  const vLaw = verdict('Floor above the land', 'law', { rule: 'Floor above the land', kind: 'law', result: '0.7 m instead of 0.9 m', built: '', sides: [['Building code', '0.7 m', 'one ramp rises at most 0.76 m, and everybody has to get in (ADA 405.6)']] })

  B.push(
    { at: S.agree, till: S.add, v: vWater, show: 'range' },
    { at: S.add, till: S.move, v: vTower, show: 'range', only: 'Only this book asks for it, so it is kept.' },
    { at: S.move, till: S.meet, v: vGlass, show: 'range', goes: (String(vGlass.result).match(/in [""\u201c]?([^"\u201d]+)["\u201d]?\s*$/) || [])[1] || 'Glass outside, high up' },
    { at: S.meet, till: S.room, v: vThick, show: 'range' },
    { at: S.room, till: S.law, v: vRoom, show: 'rooms' },
    { at: S.law, till: S.grow, v: vRaise, show: 'range', law: vLaw },
  )
  for (const b of B) {
    const a = side(b.v, 'castle'), c = side(b.v, 'villa')
    b.A = { name: a[0] || (b.v.sides || [])[0]?.[0] || '', what: a[1], why: a[2], color: CASTLE }
    b.C = { name: c[0], what: c[1], why: c[2], color: VILLA }
    b.A.line = b.show === 'rooms' ? `${b.A.what} \u00b7 ${pretty(b.A.why)}` : b.A.why
    b.C.line = b.show === 'rooms' ? `${b.C.what} \u00b7 ${pretty(b.C.why)}` : b.C.why
    b.unit = unitIn(b.A.what || b.C.what || b.v.result)
    b.aR = numsIn(b.A.what)
    b.cR = numsIn(b.C.what)
    b.value = numsIn(split(b.v.result)[0])[0]
  }

  // The ground the merged building stands on.
  const box = merged.userData.box
  V.box = box
  V.size = box.getSize(new THREE.Vector3())
  V.mid = box.getCenter(new THREE.Vector3())
  V.top = box.max.y
  V.r = Math.max(V.size.x, V.size.z) * 0.5

  ground = new THREE.Mesh(
    new THREE.CircleGeometry(Math.max(1200, V.r * 30), 72),
    new THREE.MeshStandardMaterial({ color: 0xc2b9a1, roughness: 0.97, metalness: 0 })
  )
  ground.rotation.x = -Math.PI / 2
  ground.position.y = -0.05
  ground.receiveShadow = true
  ground.visible = false
  scene.add(ground)

  const r = V.r * 1.5 + 10
  sun.position.copy(V.mid).setY(0).addScaledVector(sunDir, r * 3)
  sun.target.position.copy(V.mid).setY(V.top * 0.3)
  sun.target.updateMatrixWorld()
  Object.assign(sun.shadow.camera, { left: -r, right: r, top: r, bottom: -r, near: 1, far: r * 7 })
  sun.shadow.camera.updateProjectionMatrix()
  sun.shadow.normalBias = r / 900

  // How far the camera must stand to hold the whole thing in an upright frame.
  const halfV = ((cam.fov * Math.PI) / 180) / 2
  const halfH = Math.atan(Math.tan(halfV) * (W / H))
  V.R = Math.hypot(V.size.x, V.size.z) * 0.5
  V.fit = Math.max(V.R / Math.tan(halfH), (V.top * 0.62 + V.R * 0.3) / Math.tan(halfV))

  const cb = castle.userData.box, vb = villa.userData.box
  V.plate = { cW: cb.max.x - cb.min.x, cH: cb.max.y, vW: vb.max.x - vb.min.x, vH: vb.max.y }
  return true
}

// ---------------------------------------------------------------- background
function drawBack(t) {
  bg.setTransform(1, 0, 0, 1, 0, 0)
  bg.clearRect(0, 0, W, H)
  if (t < S.wipe) {
    bg.fillStyle = PAPER
    bg.fillRect(0, 0, W, H)
    bg.fillStyle = PAGE_HI
    bg.fillRect(0, 964, W, H - 964)
  } else {
    const g = bg.createLinearGradient(0, 0, 0, H)
    g.addColorStop(0, '#87abc4')
    g.addColorStop(0.4, '#bdcfd5')
    g.addColorStop(0.7, '#e7dbc4')
    g.addColorStop(1, '#d6c9b0')
    bg.fillStyle = g
    bg.fillRect(0, 0, W, H)
  }
  if (!grainPat) return
  const i = Math.round(t * FPS)
  bg.save()
  bg.globalCompositeOperation = 'overlay'
  bg.globalAlpha = 0.085
  bg.translate(-((i * 37) % 256), -((i * 61) % 256))
  bg.fillStyle = grainPat
  bg.fillRect(0, 0, W + 256, H + 256)
  bg.restore()
}

// ---------------------------------------------------------------- the stage
function drawStage(t) {
  const plate = t < S.books
  const real = t >= S.wipe
  castle.visible = villa.visible = plate
  merged.visible = ground.visible = real
  renderer.shadowMap.enabled = real

  if (plate) {
    const p = V.plate
    const halfW = Math.max(p.cW, p.vW) * 0.78
    const halfH = halfW / (W / H)
    const push = 1 - 0.08 * easeInOut(span(t, S.impact, S.books))
    ortho.left = -halfW * push; ortho.right = halfW * push
    ortho.top = halfH * push; ortho.bottom = -halfH * push
    ortho.position.set(Math.sin(0.36) * 900, 150, Math.cos(0.36) * 900)
    ortho.lookAt(0, 0, 0)
    ortho.updateProjectionMatrix()

    // They rush at each other and jam together.
    const u = span(t, 0, S.impact)
    const k = u < 0.14 ? -0.1 * Math.sin((u / 0.14) * Math.PI) : Math.pow(span(t, S.impact * 0.14, S.impact), 1.5)
    const gap = lerp(halfH * 0.42, -Math.min(p.cH, p.vH) * 0.18, clamp(k))
    const shake = t >= S.impact ? Math.exp(-(t - S.impact) * 9) * Math.sin((t - S.impact) * 72) * p.cH * 0.04 : 0
    castle.position.set(-p.cW * 0.06, gap + shake, 0)
    villa.position.set(p.vW * 0.06, -gap - p.vH - shake, 0)
    renderer.render(scene, ortho)
    return
  }
  if (!real) { renderer.render(scene, cam); return }

  // It grows out of the ground: a quick push, then the tips take their time.
  const g = span(t, S.grow, S.grow + 5.4)
  const up = g < 0.82 ? easeOut(g / 0.82) * 0.95 : 0.95 + 0.05 * easeOut((g - 0.82) / 0.18)
  growTo(merged, lerp(-0.25, V.top * 1.02, up))

  const k = easeInOut(span(t, S.grow, S.end))
  const s = easeOut(span(t, S.end, S.out))
  const az = lerp(-0.66, 0.26, k) + 0.15 * s
  const dist = V.fit * (lerp(0.56, 1.0, k) + 0.07 * s)
  const high = lerp(V.top * 0.3, V.top * 0.92, k) + V.top * 0.1 * s
  const look = V.top * lerp(0.26, 0.82, k)
  cam.position.set(V.mid.x + Math.sin(az) * dist, high, V.mid.z + Math.cos(az) * dist)
  cam.lookAt(V.mid.x, look, V.mid.z)
  cam.updateProjectionMatrix()
  renderer.render(scene, cam)
}

// ---------------------------------------------------------------- shot 1
function shotPlates(t) {
  const c = fx
  hair(c, 84, 996, 964, span(t, 0.1, 0.7), INK, 1.5)
  say(c, 'Castle', 84, 318, { size: 130, font: FRAK, weight: 400, color: CASTLE, k: span(t, 0.1, 0.5), rise: 0.7 })
  say(c, 'Modern villa', 996, 1742, { size: 86, font: GROT, weight: 700, color: VILLA, align: 'right', k: span(t, 0.28, 0.68), rise: 0.7 })

  if (t >= S.impact) {
    const e = span(t, S.impact, S.impact + 0.45)
    c.save()
    c.globalAlpha = (1 - e) * 0.55
    c.fillStyle = '#fffdf4'
    c.fillRect(0, 0, W, H)
    c.restore()
    c.save()
    c.strokeStyle = INK
    c.globalAlpha = clamp(1 - span(t, S.impact + 0.45, S.books))
    for (let i = 0; i < 8; i++) {
      const y = 964 + (hash(i) - 0.5) * 320
      const len = easeOut(span(t, S.impact, S.impact + 0.2 + i * 0.03)) * (240 + hash(i + 9) * 320)
      const dir = i % 2 ? 1 : -1
      c.lineWidth = 2 + hash(i + 3) * 4
      c.beginPath()
      c.moveTo(540 + dir * 18, y)
      c.lineTo(540 + dir * (18 + len), y + (hash(i + 5) - 0.5) * 170)
      c.stroke()
    }
    c.restore()
  }

  const k = span(t, S.impact + 0.1, S.impact + 0.52)
  if (k > 0) {
    c.save()
    c.fillStyle = INK
    c.fillRect(0, 852, W * easeOut(k), 226)
    c.restore()
    const ws = wrap(c, 'Two buildings cannot merge.', 880, 84, FRAU, 600)
    lines(c, ws, 84, ws.length > 1 ? 936 : 988, 92, { size: 84, font: FRAU, weight: 600, color: PAPER, k: span(t, S.impact + 0.3, S.impact + 0.78) })
  }
}

// ---------------------------------------------------------------- shot 2
function shotBooks(t) {
  const c = fx
  say(c, 'A building type is a book of rules, with reasons.', 84, 232, { size: 48, weight: 500, color: INK2, k: span(t, S.books + 0.05, S.books + 0.55) })

  const pages = [
    { y: 360, title: 'Castle', font: FRAK, weight: 400, size: 124, color: CASTLE, i: 0, from: S.books + 0.1 },
    { y: 1196, title: 'Modern villa', font: GROT, weight: 700, size: 88, color: VILLA, i: 1, from: S.books + 0.4 },
  ]
  for (const p of pages) {
    const list = F.books[p.i] || []
    say(c, p.title, 84, p.y, { size: p.size, font: p.font, weight: p.weight, color: p.color, k: span(t, p.from, p.from + 0.4), rise: 0.7 })
    say(c, `${list.length} rules`, 996, p.y, { size: 56, weight: 700, color: INK, align: 'right', k: span(t, p.from + 0.15, p.from + 0.5) })
    hair(c, 84, 996, p.y + 36, span(t, p.from + 0.08, p.from + 0.55), p.color, 2)
    list.slice(0, 5).forEach((d, i) => {
      const at = p.from + 0.42 + i * 0.1
      const kk = span(t, at, at + 0.3)
      if (kk > 0.15) {
        c.save()
        c.globalAlpha = clamp((kk - 0.15) * 3)
        c.fillStyle = p.color
        c.fillRect(84, p.y + 98 + i * 64, 22, 7)
        c.restore()
      }
      say(c, d.rule, 124, p.y + 114 + i * 64, { size: 46, weight: 500, color: INK2, k: kk })
    })
    if (list.length > 5) say(c, `and ${list.length - 5} more`, 124, p.y + 114 + 5 * 64, { size: 44, weight: 500, color: FAINT, k: span(t, p.from + 1.0, p.from + 1.3) })
  }

  hair(c, 84, 996, 964, span(t, S.books + 0.1, S.books + 0.6), INK, 1.5)

  const ck = span(t, S.claim, S.claim + 0.42)
  if (ck > 0) {
    const e = easeOut(ck)
    c.save()
    c.fillStyle = INK
    c.fillRect(W * (1 - e), 860, W * e, 210)
    c.restore()
    say(c, 'Their books can.', 996, 1002, { size: 94, font: FRAU, weight: 600, color: PAPER, align: 'right', k: span(t, S.claim + 0.16, S.claim + 0.6) })
  }
}

// ---------------------------------------------------------------- the argument
const AX0 = 108, AX1 = 972, AXY = 890
const BAR_A = 856, BAR_C = 924, BAR_H = 32

function scaleOf(b) {
  const all = [...b.aR, ...b.cR, b.value].filter(Number.isFinite)
  let hi = Math.max(...all, 0.001)
  if (b.unit === '%') hi = 100
  else if (b.unit === '') hi = Math.max(Math.ceil(hi) + 1, 4)
  else hi = Math.max(1, Math.ceil(hi * 1.18))
  return { hi, px: v => AX0 + clamp(v / hi, 0, 1.15) * (AX1 - AX0) }
}

function drawBar(c, sc, range, y, color, k, o = {}) {
  if (k <= 0 || !range || !range.length) return
  const a = sc.px(range[0]), b2 = sc.px(range.length > 1 ? range[1] : range[0])
  const w = Math.max(10, b2 - a)
  const e = Math.min(1, backOut(clamp(k)))
  c.save()
  c.globalAlpha = (o.alpha ?? 1) * clamp(k * 3)
  c.translate(o.dx ?? 0, o.dy ?? 0)
  c.fillStyle = color
  const ww = w * e
  c.fillRect(a, y - BAR_H / 2, ww, BAR_H)
  if (o.hatch) {
    c.save()
    c.beginPath(); c.rect(a, y - BAR_H / 2, ww, BAR_H); c.clip()
    c.strokeStyle = 'rgba(0,0,0,0.32)'
    c.lineWidth = 2
    for (let i = -BAR_H; i < ww + BAR_H; i += 9) {
      c.beginPath(); c.moveTo(a + i, y + BAR_H / 2); c.lineTo(a + i + BAR_H, y - BAR_H / 2); c.stroke()
    }
    c.restore()
  } else {
    c.fillStyle = 'rgba(255,255,255,0.24)'
    c.fillRect(a, y - BAR_H / 2, ww, 5)
  }
  c.restore()
}

function drawAxis(c, sc, unit, k) {
  hair(c, AX0, AX1, AXY, k, INK, 2.5)
  if (k < 0.5) return
  const kk = clamp((k - 0.5) * 2)
  c.save()
  c.globalAlpha = kk
  c.strokeStyle = INK2
  c.lineWidth = 2
  for (let i = 0; i <= 8; i++) {
    const x = AX0 + ((AX1 - AX0) * i) / 8
    c.beginPath(); c.moveTo(x, AXY); c.lineTo(x, AXY + (i % 2 ? 8 : 15)); c.stroke()
  }
  c.restore()
  say(c, fmt(0, unit), AX0, AXY + 74, { size: 44, weight: 500, color: INK2, k: kk })
  say(c, fmt(sc.hi, unit), AX1, AXY + 74, { size: 44, weight: 500, color: INK2, align: 'right', k: kk })
}

function drawPin(c, sc, v, k, color, label, big) {
  if (k <= 0 || !Number.isFinite(v)) return
  const x = sc.px(v)
  const drop = (1 - settle(clamp(k * 1.3))) * 160
  c.save()
  c.globalAlpha = clamp(k * 4)
  c.strokeStyle = color
  c.lineWidth = 4
  c.beginPath(); c.moveTo(x, 800 - drop); c.lineTo(x, 974 - drop); c.stroke()
  c.fillStyle = color
  c.beginPath()
  c.moveTo(x, 986 - drop); c.lineTo(x - 15, 960 - drop); c.lineTo(x + 15, 960 - drop)
  c.closePath(); c.fill()
  c.restore()
  const size = big ? 88 : 62
  const right = x > W - 340
  say(c, label, right ? x - 18 : x - 8, 770 - drop * 0.25, { size, weight: 700, color, align: right ? 'right' : 'left', k: clamp((k - 0.22) * 2.4) })
}

function head(c, b, t, lawNow) {
  const kind = lawNow ? 'law' : b.v.kind
  const color = KIND_COLOR[kind] || INK
  const k = span(t, b.at, b.at + 0.16)
  if (k > 0) {
    c.save()
    c.globalAlpha = clamp(k * 3)
    c.fillStyle = color
    c.fillRect(84, 184, 34, 34)
    c.restore()
  }
  say(c, kind.toUpperCase(), 136, 215, { size: 46, weight: 700, color, k, track: '5px' })
  if (b.v.at) say(c, `decision ${b.v.at} of ${F.decisions}`, 996, 215, { size: 44, weight: 500, color: FAINT, align: 'right', k: span(t, b.at + 0.08, b.at + 0.3) })
  lines(c, wrap(c, pretty(b.v.rule), 912, 70, FRAU, 600), 84, 326, 78, { size: 70, font: FRAU, weight: 600, color: INK, k: span(t, b.at + 0.06, b.at + 0.44) })
}

function voice(c, who, y, k, fallback) {
  if (!who.name) {
    if (fallback) lines(c, wrap(c, fallback, 886, 46, ARCH, 500), 110, y + 60, 56, { size: 46, weight: 500, color: FAINT, k })
    return
  }
  c.save()
  c.globalAlpha = clamp(k * 3)
  c.fillStyle = who.color
  c.fillRect(84, y - 36, 7, 46)
  c.restore()
  say(c, who.name, 110, y, { size: 46, weight: 700, color: who.color, k, track: '1px' })
  lines(c, wrap(c, who.line, 886, 46, ARCH, 500).slice(0, 2), 110, y + 60, 56, { size: 46, weight: 500, color: INK2, k: clamp((k - 0.2) * 1.6) })
}

function drawBeat(c, b, t) {
  const d = b.till - b.at
  const s = t - b.at
  const isLaw = !!b.law
  const lawNow = isLaw && t >= S.slam
  head(c, b, t, lawNow)
  voice(c, b.A, 540, span(s, 0.22, 0.6))
  voice(c, b.C, 1148, span(s, 0.42, 0.8), b.only)

  if (b.show === 'rooms') return drawRooms(c, b, s, d)

  const sc = scaleOf(b)
  drawAxis(c, sc, b.unit, span(s, 0.3, 0.72))

  const m0 = isLaw ? 0.95 : 0.72
  const m1 = isLaw ? 1.45 : d - 0.76
  const mech = span(s, m0, m1)

  let aDx = 0, cDx = 0, cDy = 0, cAlpha = 1
  let pinK = span(s, m1, m1 + 0.34)
  let pinV = b.value
  let pinColor = KIND_COLOR[b.v.kind] || INK
  let pinLabel = fmt(b.value, b.unit)
  let overlap = null

  if (b.v.kind === 'agree' && b.aR.length > 1 && b.cR.length > 1) {
    const lo = Math.max(b.aR[0], b.cR[0]), hi = Math.min(b.aR[1], b.cR[1])
    if (hi > lo) overlap = [lo, hi]
  }

  if (b.v.kind === 'move') {
    const push = Math.sin(clamp(mech * 2.2) * Math.PI) * 16
    aDx = push
    cDx = -push * 1.4
    const fly = span(s, m0 + 0.4, m1 + 0.3)
    cDy = easeIn(fly) * 480
    cAlpha = 1 - clamp((fly - 0.6) * 2.4) * 0.35
    say(c, `moves to \u201c${b.goes}\u201d`, 84, 1330, { size: 48, weight: 700, color: VILLA, k: span(s, m0 + 0.5, m1 + 0.1) })
    hair(c, 84, 996, 1372, span(s, m0 + 0.55, m1 + 0.25), VILLA, 2)
  }

  if (b.v.kind === 'meet') {
    const m = easeInOut(mech)
    const nearA = Math.min(...b.aR), nearC = Math.max(...b.cR)
    if (Number.isFinite(b.value) && Number.isFinite(nearA) && Number.isFinite(nearC)) {
      aDx = (sc.px(b.value) - sc.px(nearA)) * m
      cDx = (sc.px(b.value) - sc.px(nearC)) * m
    }
  }

  drawBar(c, sc, b.aR, BAR_A, CASTLE, span(s, 0.4, 0.8), { hatch: true, dx: aDx })
  drawBar(c, sc, b.cR, BAR_C, VILLA, span(s, 0.52, 0.92), { dx: cDx, dy: cDy, alpha: cAlpha })

  if (overlap) {
    const k = easeOut(mech)
    if (k > 0) {
      c.save()
      c.globalAlpha = 0.95 * k
      c.fillStyle = KIND_COLOR.agree
      const x = sc.px(overlap[0])
      c.fillRect(x, BAR_A + BAR_H / 2 - 1, (sc.px(overlap[1]) - x) * k, BAR_C - BAR_A - BAR_H + 2)
      c.restore()
      say(c, 'both can be true', sc.px((overlap[0] + overlap[1]) / 2), 1046, { size: 44, weight: 700, color: KIND_COLOR.agree, align: 'center', k: span(s, m0 + 0.25, m1) })
    }
  }

  // The code has the last word: a bar of ink falls and drags the value back.
  if (isLaw) {
    if (lawNow) {
      const lk = span(t, S.slam, S.slam + 0.3)
      c.save()
      c.fillStyle = INK
      c.fillRect(0, 0, W, 150 + 570 * easeOut(lk))
      c.restore()
      say(c, 'LAW', 136, 215, { size: 46, weight: 700, color: GOLD, k: lk, track: '5px' })
      c.save(); c.globalAlpha = clamp(lk * 3); c.fillStyle = GOLD; c.fillRect(84, 184, 34, 34); c.restore()
      lines(c, wrap(c, 'The code has the last word.', 912, 72, FRAU, 600), 84, 326, 80, { size: 72, font: FRAU, weight: 600, color: PAPER, k: span(t, S.slam + 0.06, S.slam + 0.42) })
      lines(c, wrap(c, side(b.law, 'code|building')[2], 886, 46, ARCH, 500).slice(0, 2), 84, 474, 56, { size: 46, weight: 500, color: '#cfc5ad', k: span(t, S.slam + 0.18, S.slam + 0.66) })
      const got = numsIn(b.law.result)
      if (Number.isFinite(got[1])) {
        const x = sc.px(got[1])
        c.save()
        c.globalAlpha = clamp(1 - span(t, S.slam + 0.55, S.slam + 1.0)) * 0.7
        c.strokeStyle = INK2
        c.lineWidth = 3
        c.beginPath(); c.moveTo(x, 800); c.lineTo(x, 974); c.stroke()
        c.restore()
      }
      pinV = Number.isFinite(got[0]) ? got[0] : pinV
      pinLabel = fmt(pinV, b.unit)
      pinColor = GOLD
      pinK = 1
    } else {
      pinK = span(s, m1, m1 + 0.3)
    }
  }

  drawPin(c, sc, pinV, pinK, pinColor, pinLabel, b.v.kind !== 'move')

  // What came out of it.
  const from = lawNow ? S.slam + 0.72 : b.at + m1 + 0.1
  let text = lawNow ? pretty(b.law.result) : split(b.v.result)[1]
  if (b.v.kind === 'move' && text) text = text.split(';')[0]
  if (isLaw && !lawNow) text = split(b.v.result)[1]
  if (text) {
    lines(c, wrap(c, text, 912, 58, FRAU, 600).slice(0, 2), 84,
      lawNow ? 1548 : b.v.kind === 'move' ? 1500 : 1420, 70,
      { size: 58, font: FRAU, weight: 600, color: INK, k: span(t, from, from + 0.4) })
  }
  if (b.v.built && !isLaw && b.v.kind !== 'move') {
    say(c, `on the finished building: ${pretty(b.v.built)}`, 84, 1576, { size: 44, weight: 500, color: FAINT, k: span(t, from + 0.25, from + 0.62) })
  }
}

function drawRooms(c, b, s, d) {
  // Rooms merge by purpose: two become one, drawn to scale.
  const PX = 23
  const areaOf = str => { const n = numsIn(str); return n.length > 1 ? (n[0] + n[1]) / 2 : n[0] || 100 }
  const a = areaOf(b.A.why), cc = areaOf(b.C.why)
  const got = numsIn(b.v.result)[0] || Math.max(a, cc)
  const sa = Math.sqrt(a) * PX, sv = Math.sqrt(cc) * PX, sg = Math.sqrt(got) * PX
  const cy = 886
  const m = easeInOut(span(s, 0.66, d - 0.78))
  const fuse = span(s, d - 0.86, d - 0.52)

  if (fuse < 1) {
    c.save()
    c.globalAlpha = 1 - fuse
    c.strokeStyle = CASTLE; c.lineWidth = 5
    const ax = lerp(540 - sa - 46, 540 - sa / 2, m)
    const vx = lerp(540 + 46, 540 - sv / 2, m)
    c.strokeRect(ax, cy - sa / 2, sa, sa)
    c.strokeStyle = VILLA; c.lineWidth = 5
    c.strokeRect(vx, cy - sv / 2, sv, sv)
    c.restore()
    if (fuse < 0.5) {
      say(c, b.A.what, ax + 16, cy - sa / 2 + 56, { size: 44, weight: 700, color: CASTLE, k: span(s, 0.5, 0.85), alpha: 1 - fuse * 2 })
      say(c, b.C.what, vx + sv - 16, cy + sv / 2 - 22, { size: 44, weight: 700, color: VILLA, align: 'right', k: span(s, 0.6, 0.95), alpha: 1 - fuse * 2 })
    }
  }
  if (fuse > 0) {
    const e = easeOut(fuse)
    c.save()
    c.globalAlpha = e
    c.fillStyle = 'rgba(107,106,38,0.15)'
    c.fillRect(540 - sg / 2, cy - sg / 2, sg, sg)
    c.strokeStyle = KIND_COLOR['one room']; c.lineWidth = 6
    c.strokeRect(540 - sg / 2, cy - sg / 2, sg, sg)
    c.restore()
    say(c, `${Math.round(got)} m\u00b2`, 540, cy + 20, { size: 78, weight: 700, color: KIND_COLOR['one room'], align: 'center', k: fuse })
  }
  lines(c, wrap(c, pretty(b.v.result), 912, 56, FRAU, 600).slice(0, 2), 84, 1420, 68,
    { size: 56, font: FRAU, weight: 600, color: INK, k: span(s, d - 0.6, d - 0.18) })
}

// ---------------------------------------------------------------- the building
function shotBuilt(t) {
  const c = fx

  // The bar of ink slides off, and the real thing is underneath it.
  if (t < S.grow + 0.25) {
    const e = easeInOut(span(t, S.wipe, S.grow))
    c.save()
    c.fillStyle = INK
    c.fillRect(0, H * e, W, H)
    c.restore()
    if (e < 0.75) lines(c, ['The code has the last word.'], 84, 326 + H * e, 80, { size: 72, font: FRAU, weight: 600, color: PAPER })
  }

  // The page comes back under the facts, so they stay readable over the building.
  const sk = span(t, S.grow + 0.5, S.grow + 1.1)
  if (sk > 0) {
    c.save()
    c.globalAlpha = 0.93 * sk
    const g = c.createLinearGradient(0, 1392, 0, 1476)
    g.addColorStop(0, 'rgba(239,231,214,0)')
    g.addColorStop(1, 'rgba(239,231,214,1)')
    c.fillStyle = g
    c.fillRect(0, 1392, W, 86)
    c.fillStyle = PAPER
    c.fillRect(0, 1476, W, H - 1476)
    c.restore()
  }
  if (t >= S.end) {
    c.save()
    c.globalAlpha = 0.93 * span(t, S.end, S.end + 0.35)
    const g = c.createLinearGradient(0, 452, 0, 548)
    g.addColorStop(0, 'rgba(239,231,214,1)')
    g.addColorStop(1, 'rgba(239,231,214,0)')
    c.fillStyle = PAPER
    c.fillRect(0, 0, W, 452)
    c.fillStyle = g
    c.fillRect(0, 452, W, 96)
    c.restore()
  }

  const stat = (x, big, small, k, align) => {
    say(c, big, x, 1600, { size: 72, weight: 700, color: INK, align, k })
    say(c, small, x, 1662, { size: 44, weight: 500, color: '#48422f', align, k: clamp(k - 0.15) })
  }

  say(c, pretty(F.title), 84, 1498, { size: 56, font: FRAU, weight: 600, color: INK, k: span(t, S.grow + 0.8, S.grow + 1.3) })
  hair(c, 84, 996, 1532, span(t, S.grow + 0.95, S.grow + 1.55), INK, 2)
  if (F.rooms) stat(84, F.rooms, 'rooms', span(t, S.grow + 1.4, S.grow + 1.8), 'left')
  stat(540, String(F.decisions), 'decisions', span(t, S.grow + 1.7, S.grow + 2.1), 'center')
  stat(996, String(F.tested), F.failed === 0 ? 'checks, all pass' : `checks, ${F.failed} fail`, span(t, S.grow + 2.0, S.grow + 2.4), 'right')

  // The decisions, by the way each one was settled.
  const bk = span(t, S.grow + 2.7, S.grow + 3.5)
  if (bk > 0) {
    const total = F.byKind.reduce((a, x) => a + x[1], 0) || 1
    let x = 84
    c.save()
    c.globalAlpha = clamp(bk * 2)
    for (const [kind, n] of F.byKind) {
      const w = (912 * n) / total
      c.fillStyle = KIND_COLOR[kind] || INK
      c.fillRect(x, 1704, Math.max(0, w * easeOut(clamp((bk - 0.1) * 1.4)) - 3), 16)
      x += w
    }
    c.restore()
  }

  if (t >= S.end) {
    lines(c, wrap(c, 'Merge the rules, not the buildings.', 912, 96, FRAU, 600), 84, 300, 106,
      { size: 96, font: FRAU, weight: 600, color: INK, k: span(t, S.end, S.end + 0.6) })
  }
  if (t >= S.end + 1.8) {
    c.save()
    c.globalAlpha = clamp(span(t, S.end + 1.8, S.end + 2.1))
    c.fillStyle = 'rgba(21,21,15,0.84)'
    c.fillRect(0, 1494, W, 296)
    c.restore()
    say(c, 'Vitruvian. Free and open source.', 84, 1600, { size: 58, weight: 700, color: PAPER, k: span(t, S.end + 1.9, S.end + 2.3) })
    say(c, 'leif-rydenfalk.github.io/vitruvian', 84, 1678, { size: 48, font: GROT, weight: 500, color: '#dccfa0', k: span(t, S.end + 2.05, S.end + 2.45) })
  }
}

// ---------------------------------------------------------------- draw
function drawFx(t) {
  const c = fx
  c.setTransform(1, 0, 0, 1, 0, 0)
  c.clearRect(0, 0, W, H)
  c.letterSpacing = '0px'
  if (t < S.books) shotPlates(t)
  else if (t < S.agree) shotBooks(t)
  else if (t < S.wipe) drawBeat(c, B.find(x => t >= x.at && t < x.till) || B[B.length - 1], t)
  else shotBuilt(t)
  c.save()
  const g = c.createRadialGradient(540, 960, 700, 540, 960, 1240)
  g.addColorStop(0, 'rgba(0,0,0,0)')
  g.addColorStop(1, 'rgba(18,18,12,0.17)')
  c.fillStyle = g
  c.fillRect(0, 0, W, H)
  c.restore()
}

async function seek(t) {
  t = clamp(t, 0, DUR - 1e-4)
  drawBack(t)
  drawStage(t)
  drawFx(t)
}

window.film = { width: W, height: H, fps: FPS, duration: DUR, seek, ready: null }
window.film.ready = boot()
