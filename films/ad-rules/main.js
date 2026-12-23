// "Do not mix buildings. Mix their rules." — upright, 15 s.
//
// For people who build worlds. No story, no camera move: a hard graphic cut
// every few frames, locked-off plates, and the engine's own data as the thing
// on screen. Ink, then paper, then one real building in real light.
//
// Everything printed here is read off the core at runtime: each book's own
// rules and how many, every way a rule can settle and how many settled that
// way, the ways two books can be merged in space, the counts and the checks.

import * as THREE from 'three'
import '@fontsource-variable/archivo'
import '@fontsource-variable/fraunces'
import '@fontsource-variable/space-grotesk'
import { building, growTo } from '../lib/engine.js'

const W = 1080, H = 1920, FPS = 30, DUR = 15

// ---------------------------------------------------------------- the look
const PAPER = '#efe7d6'
const INK = '#15150f'
const INK2 = '#55503f'
const FAINT = '#8b8471'
const CASTLE = '#9c3a1e'
const VILLA = '#136a7e'
const KIND_COLOR = { agree: '#2f7a52', add: '#2a6e8c', move: '#c07a1c', meet: '#9c3a1e', 'one room': '#6b6a26', law: '#15150f' }
const KIND_ORDER = ['agree', 'add', 'move', 'meet', 'one room', 'law']

const ARCH = '"Archivo Variable", Archivo, "Helvetica Neue", sans-serif'
const FRAU = '"Fraunces Variable", Fraunces, Georgia, serif'
const GROT = '"Space Grotesk Variable", "Space Grotesk", "Helvetica Neue", sans-serif'

const FONTS = [
  '700 100px "Archivo Variable"', '500 100px "Archivo Variable"',
  '600 100px "Fraunces Variable"', '700 100px "Fraunces Variable"',
  '700 100px "Space Grotesk Variable"', '500 100px "Space Grotesk Variable"',
]

// ---------------------------------------------------------------- the clock
// 150 bpm. Every cut lands on 0.4 s.
const S = {
  title: 0.0, strike: 0.8, flip: 1.2,
  books: 2.0,
  kinds: 3.4, kindsFirst: 4.0, kindsEnd: 6.4,
  ways: 6.4, waysEnd: 9.2,
  real: 9.2, facts: 11.6, end: 12.4, out: DUR,
}

// ---------------------------------------------------------------- small maths
const clamp = (x, a = 0, b = 1) => (x < a ? a : x > b ? b : x)
const lerp = (a, b, k) => a + (b - a) * k
const span = (t, a, b) => clamp((t - a) / (b - a))
const easeOut = k => 1 - Math.pow(1 - k, 3)
const easeInOut = k => (k < 0.5 ? 4 * k * k * k : 1 - Math.pow(-2 * k + 2, 3) / 2)
const settle = k => (k >= 1 ? 1 : k <= 0 ? 0 : 1 - Math.exp(-7 * k) * Math.cos(10 * k))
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
function widthOf(c, text, size, font, weight) {
  c.font = `${weight} ${size}px ${font}`
  return c.measureText(String(text)).width
}

/** One line of type, rising out from behind its own baseline. */
function say(c, text, x, y, o = {}) {
  const size = o.size ?? 56, k = o.k ?? 1
  if (k <= 0 || text == null || text === '') return
  const a = (o.alpha ?? 1) * clamp(k * 3)
  if (a <= 0.005) return
  const e = easeOut(clamp(k))
  c.save()
  c.beginPath()
  c.rect(0, y - size * 1.02, W, size * 1.36)
  c.clip()
  c.globalAlpha = a
  c.fillStyle = o.color ?? INK
  c.textAlign = o.align ?? 'left'
  c.textBaseline = 'alphabetic'
  if (o.track) c.letterSpacing = o.track
  c.font = `${o.weight ?? 700} ${size}px ${o.font ?? ARCH}`
  c.fillText(String(text), x + (o.dx ?? 0), y + (1 - e) * size * (o.rise ?? 0.5))
  if (o.track) c.letterSpacing = '0px'
  c.restore()
}
function lines(c, list, x, y, step, o = {}) {
  const k = o.k ?? 1
  list.forEach((l, i) => say(c, l, x, y + i * step, { ...o, k: clamp((k - i * 0.12) * 1.5) }))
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

/** A full-width band with a soft edge, so type over a building still reads. */
function band(c, y0, y1, k, o = {}) {
  if (k <= 0) return
  const col = o.color ?? PAPER
  const e = easeOut(clamp(k))
  const h = (y1 - y0) * e
  const top = o.from === 'bottom' ? y1 - h : y0
  c.save()
  c.globalAlpha = o.alpha ?? 0.95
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
const SUN_AZ = 1.15, SUN_ALT = 0.55
const sunDir = new THREE.Vector3(Math.cos(SUN_AZ) * Math.cos(SUN_ALT), Math.sin(SUN_ALT), Math.sin(SUN_AZ) * Math.cos(SUN_ALT)).normalize()
const sun = new THREE.DirectionalLight(0xfff2dd, 7)
sun.castShadow = true
sun.shadow.mapSize.set(2048, 2048)
sun.shadow.bias = -0.0004
scene.add(sun, sun.target)
scene.add(new THREE.HemisphereLight(0xb6cfe2, 0x8d8470, 1.1))

const cam = new THREE.PerspectiveCamera(34, W / H, 0.5, 9000)
const ortho = new THREE.OrthographicCamera(-1, 1, 1, -1, -6000, 9000)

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
  const heavy = new THREE.MeshLambertMaterial({ color: dark, emissive: new THREE.Color(dark).multiplyScalar(0.34), side: THREE.DoubleSide })
  const thin = new THREE.MeshLambertMaterial({ color: light, emissive: new THREE.Color(light).multiplyScalar(0.5), side: THREE.DoubleSide })
  for (const p of group.userData.parts) {
    p.material = CLEAR.has(p.userData.name) ? thin : heavy
    p.castShadow = p.receiveShadow = false
  }
}

// ---------------------------------------------------------------- the build
let merged, ground, model
let grainPat = null
const V = {}
const F = {}
const BOOKS = []   // one column per book: its own rules, from the core
const KINDS = []   // every way a rule settled here, with how many and an example
const WAYS = []    // ways two books can be merged in space

// The seven ways, with the core's own words as a fallback if a build throws.
const WAY_SPEC = [
  ['rise', 'One turns into the other on the way up'],
  ['sides', 'Each has its own side'],
  ['strands', 'Wound around each other'],
  ['graft', 'One grows out of the other'],
]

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

  // The one real building, in real light.
  merged = await building({ kind: 'merged', seed: 3, parts: 'castle,villa' }, { shadow: true })
  scene.add(merged)
  model = merged.userData.model

  const fact = n => (model.facts || []).find(f => f[0] === n)?.[1]
  F.title = fact('Merged from') || ''
  F.rooms = fact('Rooms') || ''
  F.decisions = (model.merged || []).length
  F.tested = (model.checks || []).reduce((a, c) => a + c.tested, 0)
  F.failed = (model.checks || []).reduce((a, c) => a + c.failed, 0)

  // Each book on its own: one "add" verdict for every rule it asks for.
  for (const [id, label, color] of [['castle', 'Castle', CASTLE], ['villa', 'Modern villa', VILLA]]) {
    try {
      const one = await building({ kind: 'merged', seed: 3, parts: id }, { shadow: false })
      const own = (one.userData.model.merged || []).filter(d => d.kind === 'add')
      const name = (one.userData.model.facts || []).find(f => f[0] === 'Merged from')?.[1] || label
      BOOKS.push({ name, color, rules: own.map(d => d.rule), n: own.length })
    } catch (e) {
      BOOKS.push({ name: label, color, rules: [], n: 0 })
    }
  }

  // Every way a rule settled in this design, with one of them as the example.
  const list = model.merged || []
  const seen = [...new Set(list.map(d => d.kind))]
  const order = [...KIND_ORDER.filter(k => seen.includes(k)), ...seen.filter(k => !KIND_ORDER.includes(k))]
  for (const kind of order) {
    const of = list.filter(d => d.kind === kind)
    const pick = of[0]
    KINDS.push({
      kind,
      n: of.length,
      color: KIND_COLOR[kind] || INK,
      rule: pretty(pick?.rule || ''),
      got: pick ? split(pick.result)[0] : '',
    })
  }

  // The same two books, merged in space in several ways.
  for (const [way, fallback] of WAY_SPEC) {
    const card = { way, said: fallback, from: '', group: null }
    try {
      const tower = await building({ kind: 'art-tower', seed: 4, parts: 'gherkin,coral', moves: way }, { shadow: false })
      const m = tower.userData.model
      const f = n => (m.facts || []).find(x => x[0] === n)?.[1]
      card.said = f('Way of merging') || fallback
      card.from = f('Merged from') || ''
      // light enough that the diagrid reads: the old dark printed as a black blob
      asPlate(tower, 0x47707a, 0xe8f1ef)
      tower.visible = false
      scene.add(tower)
      const box = tower.userData.box
      card.group = tower
      card.size = box.getSize(new THREE.Vector3())
      card.mid = box.getCenter(new THREE.Vector3())
    } catch (e) {
      card.group = null
    }
    WAYS.push(card)
  }

  // The ground the real building stands on.
  const box = merged.userData.box
  V.box = box
  V.size = box.getSize(new THREE.Vector3())
  V.mid = box.getCenter(new THREE.Vector3())
  V.top = box.max.y
  V.R = Math.hypot(V.size.x, V.size.z) * 0.5

  ground = new THREE.Mesh(
    new THREE.CircleGeometry(Math.max(1200, V.R * 30), 72),
    new THREE.MeshStandardMaterial({ color: 0xc2b9a1, roughness: 0.97, metalness: 0 })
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

  const halfV = ((34 * Math.PI) / 180) / 2
  const halfH = Math.atan(Math.tan(halfV) * (W / H))
  V.fit = Math.max(V.R / Math.tan(halfH), (V.top * 0.62 + V.R * 0.3) / Math.tan(halfV))
  return true
}

// ---------------------------------------------------------------- which card is up
function wayAt(t) {
  const list = WAYS
  if (!list.length) return null
  const each = (S.waysEnd - S.ways) / list.length
  const i = Math.min(list.length - 1, Math.floor((t - S.ways) / each))
  return { card: list[i], i, k: (t - S.ways - i * each) / each, each }
}
function kindAt(t) {
  if (!KINDS.length) return null
  const each = (S.kindsEnd - S.kindsFirst) / KINDS.length
  const i = Math.min(KINDS.length - 1, Math.max(0, Math.floor((t - S.kindsFirst) / each)))
  return { card: KINDS[i], i, k: (t - S.kindsFirst - i * each) / each, each }
}

// ---------------------------------------------------------------- background
function drawBack(t) {
  bg.setTransform(1, 0, 0, 1, 0, 0)
  bg.clearRect(0, 0, W, H)
  if (t < S.books) {
    bg.fillStyle = INK
    bg.fillRect(0, 0, W, H)
  } else if (t < S.real) {
    bg.fillStyle = PAPER
    bg.fillRect(0, 0, W, H)
    if (t >= S.ways) {
      bg.fillStyle = '#e4dac5'
      bg.fillRect(0, 420, W, 1010)
    }
  } else {
    const g = bg.createLinearGradient(0, 0, 0, H)
    g.addColorStop(0, '#6d93b4')
    g.addColorStop(0.38, '#aec4cb')
    g.addColorStop(0.68, '#e5dac2')
    g.addColorStop(1, '#cdbb9b')
    bg.fillStyle = g
    bg.fillRect(0, 0, W, H)
  }
  if (!grainPat) return
  const i = Math.round(t * FPS)
  bg.save()
  bg.globalCompositeOperation = 'overlay'
  bg.globalAlpha = 0.08
  bg.translate(-((i * 37) % 256), -((i * 61) % 256))
  bg.fillStyle = grainPat
  bg.fillRect(0, 0, W + 256, H + 256)
  bg.restore()
}

// ---------------------------------------------------------------- the stage
function drawStage(t) {
  const real = t >= S.real
  const plate = t >= S.ways && t < S.waysEnd
  merged.visible = real
  ground.visible = real
  for (const c of WAYS) if (c.group) c.group.visible = false
  renderer.shadowMap.enabled = real

  // The building grows out of the ground, then the camera settles.
  const grow = span(t, S.real, S.real + 2.2)
  const up = grow < 0.8 ? easeOut(grow / 0.8) * 0.94 : 0.94 + 0.06 * easeOut((grow - 0.8) / 0.2)
  growTo(merged, lerp(-0.3, V.top * 1.03, up))

  if (plate) {
    const at = wayAt(t)
    if (at && at.card.group) {
      const card = at.card
      card.group.visible = true
      // A snap: each plate lands a touch large and settles.
      const pop = 1.06 - 0.06 * settle(clamp(at.k * 3.4))
      const needW = Math.hypot(card.size.x, card.size.z) * 0.6
      const halfH = Math.max(card.size.y * 0.92, needW / (W / H)) * pop
      const halfW = halfH * (W / H)
      ortho.left = -halfW; ortho.right = halfW
      ortho.top = halfH; ortho.bottom = -halfH
      const az = 0.42
      ortho.position.set(card.mid.x + Math.sin(az) * 2000, card.mid.y, card.mid.z + Math.cos(az) * 2000)
      ortho.lookAt(card.mid.x, card.mid.y, card.mid.z)
      ortho.updateProjectionMatrix()
      renderer.render(scene, ortho)
      return
    }
  }
  if (!real) { renderer.render(scene, cam); return }

  const k = easeInOut(span(t, S.real, S.end))
  const s = easeOut(span(t, S.end, S.out))
  const az = lerp(0.52, -0.08, k) - 0.1 * s
  const dist = Math.max(V.R * 1.2, V.fit * (lerp(0.72, 1.0, k) + 0.05 * s))
  const high = lerp(V.top * 0.46, V.top * 0.9, k) + V.top * 0.08 * s
  const look = V.top * lerp(0.34, 0.5, k)
  cam.fov = 34
  cam.position.set(V.mid.x + Math.sin(az) * dist, high, V.mid.z + Math.cos(az) * dist)
  cam.lookAt(V.mid.x, look, V.mid.z)
  cam.updateProjectionMatrix()
  renderer.render(scene, cam)
}

// ---------------------------------------------------------------- shot 1: the claim
function shotTitle(t) {
  const c = fx
  const gone = span(t, S.flip, S.flip + 0.22)
  const L1 = 'Do not mix', L2 = 'buildings.'

  if (gone < 1) {
    const a = 1 - gone
    const dx = -gone * 220
    say(c, L1, 84, 846, { size: 104, weight: 700, color: PAPER, k: span(t, S.title - 0.1, S.title + 0.26), alpha: a, dx, track: '-2px' })
    say(c, L2, 84, 966, { size: 104, weight: 700, color: PAPER, k: span(t, S.title + 0.22, S.title + 0.5), alpha: a, dx, track: '-2px' })
    const sk = span(t, S.strike, S.strike + 0.18)
    if (sk > 0) {
      const w = widthOf(c, L2, 104, ARCH, 700)
      c.save()
      c.globalAlpha = a
      c.fillStyle = CASTLE
      c.fillRect(84 + dx, 932, (w + 10) * easeOut(sk), 12)
      c.restore()
    }
  }
  if (gone > 0) {
    const k = span(t, S.flip, S.flip + 0.4)
    const e = easeOut(clamp(k))
    c.save()
    c.globalAlpha = clamp(k * 4)
    c.fillStyle = PAPER
    c.fillRect(W * (1 - e), 760, W * e, 300)
    c.restore()
    const ws = wrap(c, 'Mix their rules.', 912, 104, ARCH, 700)
    lines(c, ws.slice(0, 2), 84, ws.length > 1 ? 884 : 942, 116,
      { size: 104, weight: 700, color: INK, k: span(t, S.flip + 0.14, S.flip + 0.5), track: '-2px' })
  }
}

// ---------------------------------------------------------------- shot 2: the two books
function shotBooks(t) {
  const c = fx
  const s = t - S.books
  say(c, 'EVERY TYPE IS A BOOK OF RULES', 84, 290, { size: 46, weight: 700, color: INK2, k: span(s, 0.0, 0.3), track: '5px' })
  hair(c, 84, 996, 324, span(s, 0.05, 0.4), INK, 2)

  const cols = [{ x: 84, b: BOOKS[0] }, { x: 572, b: BOOKS[1] }]
  cols.forEach((col, i) => {
    const b = col.b
    if (!b) return
    const from = 0.18 + i * 0.16
    say(c, String(b.n), col.x, 530, { size: 148, weight: 700, font: GROT, color: b.color, k: span(s, from, from + 0.3) })
    say(c, b.n === 1 ? 'rule' : 'rules', col.x, 596, { size: 46, weight: 700, color: b.color, k: span(s, from + 0.08, from + 0.36), track: '2px' })
    lines(c, wrap(c, b.name, 420, 52, FRAU, 600).slice(0, 2), col.x, 686, 60,
      { size: 52, font: FRAU, weight: 600, color: INK, k: span(s, from + 0.12, from + 0.42) })
    hair(c, col.x, col.x + 424, 724, span(s, from + 0.16, from + 0.5), b.color, 3)
    const SHOWN = 6
    b.rules.slice(0, SHOWN).forEach((r, j) => {
      const at = from + 0.34 + j * 0.055
      lines(c, wrap(c, pretty(r), 410, 44, ARCH, 500).slice(0, 2), col.x, 788 + j * 108, 50,
        { size: 44, weight: 500, color: INK2, k: span(s, at, at + 0.22) })
    })
    if (b.rules.length > SHOWN) {
      say(c, `and ${b.rules.length - SHOWN} more`, col.x, 788 + SHOWN * 108,
        { size: 44, weight: 500, color: FAINT, k: span(s, from + 0.72, from + 0.98) })
    }
  })
}

// ---------------------------------------------------------------- shot 3: how a rule settles
function shotKinds(t) {
  const c = fx
  if (t < S.kindsFirst) {
    const s = t - S.kinds
    const head = `${KINDS.length} ways a rule can settle.`
    const ws = wrap(c, head, 900, 96, FRAU, 600).slice(0, 3)
    lines(c, ws, 84, 900, 104, { size: 96, font: FRAU, weight: 600, color: INK, k: span(s, 0, 0.26) })
    say(c, 'IN THIS ONE DESIGN', 84, 900 + ws.length * 104 + 40, { size: 46, weight: 700, color: INK2, k: span(s, 0.14, 0.36), track: '5px' })
    return
  }
  const at = kindAt(t)
  if (!at) return
  const { card, k, i } = at
  const pop = span(k, 0, 0.3)

  c.save()
  c.globalAlpha = clamp(pop * 4)
  c.fillStyle = card.color
  c.fillRect(84, 268, 38, 38)
  c.restore()
  say(c, String(card.kind).toUpperCase(), 140, 302, { size: 58, weight: 700, color: card.color, k: pop, track: '4px' })
  say(c, `${i + 1} / ${KINDS.length}`, 996, 302, { size: 46, weight: 700, color: FAINT, align: 'right', k: pop, font: GROT })
  hair(c, 84, 996, 346, span(k, 0.04, 0.4), card.color, 4)

  say(c, String(card.n), 540, 940, { size: 300, weight: 700, font: GROT, color: card.color, align: 'center', k: pop, rise: 0.25 })
  say(c, card.n === 1 ? 'decision' : 'decisions', 540, 1024, { size: 52, weight: 700, color: INK2, align: 'center', k: span(k, 0.1, 0.4), track: '2px' })

  lines(c, wrap(c, card.rule, 900, 62, FRAU, 600).slice(0, 2), 84, 1230, 72,
    { size: 62, font: FRAU, weight: 600, color: INK, k: span(k, 0.12, 0.44) })
  // What that rule actually settled on, in the core's own words.
  if (card.got) {
    lines(c, wrap(c, card.got, 900, 52, GROT, 700).slice(0, 2), 84, 1400, 60,
      { size: 52, weight: 700, font: GROT, color: card.color, k: span(k, 0.2, 0.5) })
  }

  // where we are in the run
  const seg = 912 / KINDS.length
  c.save()
  for (let j = 0; j < KINDS.length; j++) {
    c.globalAlpha = j <= i ? 0.95 : 0.22
    c.fillStyle = j <= i ? KINDS[j].color : INK2
    c.fillRect(84 + j * seg, 1700, seg - 8, 12)
  }
  c.restore()
}

// ---------------------------------------------------------------- shot 4: ways in space
function shotWays(t) {
  const c = fx
  const at = wayAt(t)
  if (!at) return
  const { card, k, i } = at
  const pop = span(k, 0, 0.26)

  band(c, 150, 420, 1, { alpha: 0.98 })
  band(c, 1430, 1790, 1, { alpha: 0.98 })

  say(c, 'THE SAME TWO BOOKS', 84, 248, { size: 46, weight: 700, color: INK2, k: pop, track: '5px' })
  if (card.from) {
    lines(c, wrap(c, pretty(card.from), 900, 56, FRAU, 600).slice(0, 2), 84, 334, 64,
      { size: 56, font: FRAU, weight: 600, color: INK, k: span(k, 0.06, 0.34) })
  }
  hair(c, 84, 996, 404, 1, INK, 2)

  say(c, card.way, 84, 1560, { size: 104, weight: 700, color: INK, k: pop, track: '-2px' })
  say(c, `${i + 1} / ${WAYS.length}`, 996, 1560, { size: 46, weight: 700, color: FAINT, align: 'right', k: pop, font: GROT })
  lines(c, wrap(c, card.said, 900, 50, ARCH, 500).slice(0, 2), 84, 1648, 58,
    { size: 50, weight: 500, color: INK2, k: span(k, 0.1, 0.4) })

  if (!card.group) {
    say(c, 'merged in space', 540, 950, { size: 62, weight: 700, color: FAINT, align: 'center', k: pop })
  }
}

// ---------------------------------------------------------------- shot 5: the real one
function shotReal(t) {
  const c = fx
  const s = t - S.real

  if (s < 0.5) {
    c.save()
    c.globalAlpha = (1 - span(s, 0, 0.3)) * 0.8
    c.fillStyle = PAPER
    c.fillRect(0, 0, W, H)
    c.restore()
  }

  say(c, 'BUILT FROM THE MERGED RULES', 84, 290, { size: 46, weight: 700, color: INK, k: span(s, 0.2, 0.5), track: '3px', alpha: 1 - span(t, S.end - 0.4, S.end) })

  if (t >= S.facts) {
    const k = span(t, S.facts, S.facts + 0.35)
    band(c, 1390, 1790, k, { from: 'bottom', soft: true, alpha: 0.95 })
    const flip = span(t, S.end, S.end + 0.3)
    if (flip > 0) {
      c.save()
      c.globalAlpha = 0.93 * flip
      c.fillStyle = INK
      c.fillRect(0, 1390, W, 400)
      const g = c.createLinearGradient(0, 1390, 0, 1316)
      g.addColorStop(0, rgba(INK, 1))
      g.addColorStop(1, rgba(INK, 0))
      c.fillStyle = g
      c.fillRect(0, 1316, W, 74)
      c.restore()
    }
    say(c, pretty(F.title), 84, 1482, { size: 56, font: FRAU, weight: 600, color: flip > 0.5 ? PAPER : INK, k: span(t, S.facts + 0.08, S.facts + 0.45) })
    hair(c, 84, 996, 1516, span(t, S.facts + 0.2, S.facts + 0.6), flip > 0.5 ? PAPER : INK, 2)

    if (flip < 1) {
      const stat = (x, big, small, kk, align) => {
        if (!big) return
        say(c, big, x, 1620, { size: 70, weight: 700, font: GROT, color: INK, align, k: kk, alpha: 1 - flip })
        say(c, small, x, 1686, { size: 44, weight: 500, color: '#48422f', align, k: clamp(kk - 0.15), alpha: 1 - flip })
      }
      stat(84, F.rooms, 'rooms', span(t, S.facts + 0.4, S.facts + 0.7), 'left')
      stat(520, String(F.decisions), 'decisions', span(t, S.facts + 0.52, S.facts + 0.82), 'center')
      stat(996, String(F.tested), F.failed === 0 ? 'checks, all pass' : `checks, ${F.failed} fail`, span(t, S.facts + 0.64, S.facts + 0.94), 'right')
    }
    if (flip > 0) {
      say(c, 'Vitruvian. Free and open source.', 84, 1622, { size: 58, weight: 700, color: PAPER, k: span(t, S.end + 0.1, S.end + 0.45) })
      say(c, 'leif-rydenfalk.github.io/vitruvian', 84, 1700, { size: 48, font: GROT, weight: 500, color: '#dccfa0', k: span(t, S.end + 0.22, S.end + 0.58) })
    }
  }
}

// ---------------------------------------------------------------- draw
function drawFx(t) {
  const c = fx
  c.setTransform(1, 0, 0, 1, 0, 0)
  c.clearRect(0, 0, W, H)
  c.letterSpacing = '0px'
  if (t < S.books) shotTitle(t)
  else if (t < S.kinds) shotBooks(t)
  else if (t < S.ways) shotKinds(t)
  else if (t < S.real) shotWays(t)
  else shotReal(t)

  c.save()
  const g = c.createRadialGradient(540, 960, 720, 540, 960, 1260)
  g.addColorStop(0, 'rgba(0,0,0,0)')
  g.addColorStop(1, t < S.books ? 'rgba(0,0,0,0.3)' : 'rgba(18,18,12,0.16)')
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
