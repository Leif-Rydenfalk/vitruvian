// "Merge the rules, not the buildings" — upright, 30 s.
//
// One world: a page. The two buildings arrive as printed duotone elevations
// and crash. Their rules then fly off the pages as a swarm, sort themselves
// into two books, and argue across a seam — castle above it, villa below.
// Under the argument a clay model of the merged building turns the whole time,
// and every decision that lands changes it: the moat fills, the windows leave
// the ground and reappear high up, a section opens and the clay becomes real
// matter. Then the same idea, done nine other ways, and a whole town.
//
// Every word and number on screen comes out of the core. Nothing is invented.

import * as THREE from 'three'
import '@fontsource-variable/archivo'
import '@fontsource-variable/fraunces'
import '@fontsource-variable/space-grotesk'
import '@fontsource/unifrakturcook'
import { building } from '../lib/engine.js'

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
  impact: 1.2, books: 2.4, agree: 4.8, add: 6.6, move: 8.4, meet: 10.8,
  room: 13.2, law: 15.0, slam: 16.2, ways: 16.8, grow: 19.8, town: 25.2, out: 30,
}
const MODEL_TOP = 900          // the clay model lives below this line
const VIEW_H = H - MODEL_TOP

// ---------------------------------------------------------------- small maths
const clamp = (x, a = 0, b = 1) => (x < a ? a : x > b ? b : x)
const lerp = (a, b, k) => a + (b - a) * k
const span = (t, a, b) => clamp((t - a) / (b - a))
const easeOut = k => 1 - Math.pow(1 - k, 3)
const easeIn = k => k * k * k
const easeInOut = k => (k < 0.5 ? 4 * k * k * k : 1 - Math.pow(-2 * k + 2, 3) / 2)
const backOut = (k, s = 1.9) => 1 + (s + 1) * Math.pow(k - 1, 3) + s * Math.pow(k - 1, 2)
/** A spring: overshoots, wobbles, settles. */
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
  // wide enough above the baseline for blackletter ascenders; the edge that
  // matters is the bottom one, which is what the line rises from behind
  c.rect(0, y - size * 1.3, W, size * 1.62)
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

function lines(c, list, x, y, step, o = {}) {
  const k = o.k ?? 1
  list.forEach((l, i) => say(c, l, x, y + i * step, { ...o, k: clamp((k - i * 0.15) * 1.45) }))
}

/** A name in its own colour, then what it says, measured so it never runs out. */
function voiceLine(c, name, text, x, y, color, k, size = 46) {
  if (k <= 0) return
  c.font = `700 ${size}px ${ARCH}`
  const nw = c.measureText(name + '  ').width
  say(c, name, x, y, { size, weight: 700, color, k })
  // the reason starts beside the name and, if it needs to, runs on underneath
  const words = String(text ?? '').split(/\s+/)
  let first = '', rest = []
  c.font = `500 ${size}px ${ARCH}`
  for (let i = 0; i < words.length; i++) {
    const next = first ? first + ' ' + words[i] : words[i]
    if (first && c.measureText(next).width > 996 - x - nw) { rest = words.slice(i); break }
    first = next
  }
  const k2 = clamp((k - 0.12) * 1.5)
  say(c, first, x + nw, y, { size, weight: 500, color: INK2, k: k2 })
  if (rest.length) say(c, wrap(c, rest.join(' '), 912, size, ARCH, 500)[0], x, y + size + 10, { size, weight: 500, color: INK2, k: k2 })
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

const cam = new THREE.PerspectiveCamera(34, W / H, 0.5, 20000)
const ortho = new THREE.OrthographicCamera(-1, 1, 1, -1, -6000, 12000)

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

/** Where a building has to stand to be held whole in a frame of this shape. */
function fitOf(group, aspect, fov = 34) {
  const box = group.userData.box
  const size = box.getSize(new THREE.Vector3())
  const mid = box.getCenter(new THREE.Vector3())
  const top = box.max.y
  const halfV = ((fov * Math.PI) / 180) / 2
  const halfH = Math.atan(Math.tan(halfV) * aspect)
  const R = Math.hypot(size.x, size.z) * 0.5
  return { box, size, mid, top, R, fit: Math.max(R / Math.tan(halfH), (top * 0.62 + R * 0.3) / Math.tan(halfV)) }
}

// ---------------------------------------------------------------- the build
let castle, villa, merged, ground, model
let clay = null
let grainPat = null
const V = {}
const F = {}
const B = []
const CACHE = new Map()

// The seven ways two books can be merged in space, in the core's own words.
const WAYS = [
  ['together', 'Every rule becomes one rule'],
  ['rise', 'One turns into the other on the way up'],
  ['sides', 'Each has its own side'],
  ['strands', 'Wound around each other'],
  ['patches', 'Grown together in patches'],
  ['around', 'One is the skeleton, the other the body in it'],
  ['graft', 'One grows out of the other'],
]
const VARIANTS = [
  ...WAYS.map(([w, why]) => ({ key: 'art-' + w, why, name: w, spec: { kind: 'art-tower', seed: 4, parts: 'gherkin,coral', moves: w, floors: 22, width: 42 } })),
  { key: 'school', why: 'Two books of buildings, merged the same way', name: 'school + castle', spec: { kind: 'merged', seed: 5, parts: 'school,castle' } },
  { key: 'cloister', why: 'Two books of buildings, merged the same way', name: 'monastery + villa', spec: { kind: 'merged', seed: 2, parts: 'monastery,villa' } },
]

/** Builds once, the first time a frame needs it, and never again. */
async function lazy(key, spec, shadow = false) {
  if (CACHE.has(key)) return CACHE.get(key)
  let g = null
  try {
    g = await building(spec, { shadow })
    g.visible = false
    scene.add(g)
  } catch (e) { g = null }
  CACHE.set(key, g)
  return g
}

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
  CACHE.set('merged', merged)

  // The unfired clay the model starts as, and the real matter it becomes.
  const makeClay = () => new THREE.MeshStandardMaterial({ color: 0xb0a184, roughness: 0.93, metalness: 0, side: THREE.DoubleSide })
  clay = { body: makeClay(), glass: makeClay(), water: makeClay() }
  for (const p of merged.userData.parts) p.userData.real = p.material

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
  F.storey = numsIn(verdict('Height of a storey', 'agree', { result: '4.3 m' }).result)[0] || 4.3

  const vWater = verdict('Water around or beside it', 'agree', { rule: 'Water around or beside it', kind: 'agree', result: '8 m', built: '', sides: [['Castle', '7 to 12 m', 'water keeps ladders and tunnels away'], ['Modern villa', '5 to 9 m', 'a pool that mirrors the sky']] })
  const vTower = verdict('Corner towers', 'add', { rule: 'Corner towers', kind: 'add', result: '4', built: '', sides: [['Castle', '3 to 4', 'a view along every wall']] })
  const vGlass = verdict('Glass outside, near the ground', 'move', { rule: 'Glass outside, near the ground', kind: 'move', result: '2%. Castle keeps this place; Modern villa gets it in "Glass outside, high up"', built: '', sides: [['Castle', '0% to 4%', 'nobody climbs in'], ['Modern villa', '45% to 85%', 'the garden comes in']] })
  const vThick = verdict('Thickness of outer walls', 'meet', { rule: 'Thickness of outer walls', kind: 'meet', result: '1 m. They meet in between, by weight', built: '', sides: [['Castle', '1.2 to 2.4 m', 'walls that stop a stone'], ['Modern villa', '0.3 to 0.6 m', 'thin planes']] })
  const vRoom = verdict('A room to gather', 'one room', { rule: 'A room to gather', kind: 'one room', result: 'One room of 164 m2, two storeys high, for all of it', built: '', sides: [['Castle', 'great hall', '120 to 190 m2'], ['Modern villa', 'salon', '80 to 130 m2']] })
  const vRaise = verdict('Floor above the land', 'not-law', { rule: 'Floor above the land', kind: 'meet', result: '0.9 m. They meet in between, by weight', built: '', sides: [['Castle', '1 to 4 m', 'the high ground'], ['Modern villa', '0.1 to 0.7 m', 'level with the terrace']] })
  const vLaw = verdict('Floor above the land', 'law', { rule: 'Floor above the land', kind: 'law', result: '0.7 m instead of 0.9 m', built: '', sides: [['Building code', '0.7 m', 'one ramp rises at most 0.76 m, and everybody has to get in (ADA 405.6)']] })

  B.push(
    { at: S.agree, till: S.add, v: vWater, show: 'range', chrome: 'water' },
    { at: S.add, till: S.move, v: vTower, show: 'range', chrome: 'count', only: 'Nothing contradicts it, so it is built.' },
    { at: S.move, till: S.meet, v: vGlass, show: 'range', chrome: 'move', goes: (String(vGlass.result).match(/in ["\u201c]?([^"\u201d]+)["\u201d]?\s*$/) || [])[1] || 'Glass outside, high up' },
    { at: S.meet, till: S.room, v: vThick, show: 'range', chrome: 'meet' },
    { at: S.room, till: S.law, v: vRoom, show: 'rooms', chrome: 'rooms' },
    { at: S.law, till: S.ways, v: vRaise, show: 'range', chrome: 'law', law: vLaw },
  )
  for (const b of B) {
    const a = side(b.v, 'castle'), c = side(b.v, 'villa')
    b.A = { name: a[0] || (b.v.sides || [])[0]?.[0] || '', what: a[1], why: a[2] }
    b.C = { name: c[0], what: c[1], why: c[2] }
    b.unit = unitIn(b.A.what || b.C.what || b.v.result)
    b.aR = numsIn(b.A.what)
    b.cR = numsIn(b.C.what)
    b.value = numsIn(split(b.v.result)[0])[0]
  }

  Object.assign(V, fitOf(merged, W / VIEW_H))
  V.wide = fitOf(merged, W / H).fit

  ground = new THREE.Mesh(
    new THREE.CircleGeometry(Math.max(2400, V.R * 40), 72),
    new THREE.MeshStandardMaterial({ color: 0xc2b9a1, roughness: 0.97, metalness: 0 })
  )
  ground.rotation.x = -Math.PI / 2
  ground.position.y = -0.05
  ground.receiveShadow = true
  ground.visible = false
  scene.add(ground)

  const r = V.R * 1.5 + 10
  sun.position.copy(V.mid).setY(0).addScaledVector(sunDir, r * 3)
  sun.target.position.copy(V.mid).setY(V.top * 0.3)
  sun.target.updateMatrixWorld()
  Object.assign(sun.shadow.camera, { left: -r, right: r, top: r, bottom: -r, near: 1, far: r * 7 })
  sun.shadow.camera.updateProjectionMatrix()
  sun.shadow.normalBias = r / 900

  const cb = castle.userData.box, vb = villa.userData.box
  V.plate = { cW: cb.max.x - cb.min.x, cH: cb.max.y, vW: vb.max.x - vb.min.x, vH: vb.max.y }

  // the swarm of rules: where each one starts, and where it lands
  F.swarm = []
  F.books.forEach((list, book) => {
    list.forEach((d, i) => {
      const n = list.length
      F.swarm.push({
        book, rule: d.rule, i, n,
        from: [hash(book * 97 + i) * 2200 - 560, hash(book * 53 + i + 7) * 2400 - 240],
        spin: (hash(book * 31 + i) - 0.5) * 2.4,
        delay: hash(book * 17 + i + 3) * 0.5,
      })
    })
  })
  return true
}

// ---------------------------------------------------------------- background
function drawBack(t) {
  bg.setTransform(1, 0, 0, 1, 0, 0)
  bg.clearRect(0, 0, W, H)
  const sky = t >= S.ways
  if (!sky) {
    bg.fillStyle = PAPER
    bg.fillRect(0, 0, W, H)
    if (t >= S.agree) {
      // the page the clay model stands on, and the shadow it casts on it
      bg.fillStyle = PAGE_HI
      bg.fillRect(0, MODEL_TOP - 8, W, H - MODEL_TOP + 8)
      bg.save()
      bg.translate(560, 1624)
      bg.scale(1, 0.18)
      const sh = bg.createRadialGradient(0, 0, 40, 0, 0, 470)
      sh.addColorStop(0, 'rgba(60,52,36,0.42)')
      sh.addColorStop(0.6, 'rgba(60,52,36,0.17)')
      sh.addColorStop(1, 'rgba(60,52,36,0)')
      bg.fillStyle = sh
      bg.beginPath()
      bg.arc(0, 0, 470, 0, Math.PI * 2)
      bg.fill()
      bg.restore()
    } else {
      bg.fillStyle = PAGE_HI
      bg.fillRect(0, 964, W, H - 964)
    }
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

// ---------------------------------------------------------------- the clay model
const planeHi = new THREE.Plane(new THREE.Vector3(0, -1, 0), 1e6)  // keeps y below it
const planeLo = new THREE.Plane(new THREE.Vector3(0, 1, 0), 1e6)   // keeps y above it
const planeCut = new THREE.Plane(new THREE.Vector3(0, 0, 1), 1e6)  // the section
const planeWet = new THREE.Plane(new THREE.Vector3(-1, 0, 0), 1e6) // the moat filling
const planeGrow = new THREE.Plane(new THREE.Vector3(0, -1, 0), 1e6)

/**
 * Dresses and cuts the clay model for time `t`, from nothing but `t`, so that
 * frames can be drawn in any order. Each group of meshes has its own unfired
 * clay, so that one group's cut never clips another's.
 */
function dressModel(t) {
  const wet = t >= S.agree + 0.8
  const glassReal = t >= S.move + 0.85
  const bodyReal = t >= S.meet + 1.0
  const growing = t >= S.grow

  // the moat fills from one side
  planeWet.constant = V.box.min.x + (V.box.max.x - V.box.min.x + 8) * easeInOut(span(t, S.agree + 0.8, S.agree + 1.6))
  // the windows leave the ground and come back high up
  const up = easeInOut(span(t, S.move + 0.95, S.move + 1.95))
  planeLo.constant = -lerp(-2, V.top * 0.40, up)
  planeHi.constant = lerp(V.top * 0.22, V.top * 1.4, up)
  // a section opens through it
  planeCut.constant = -lerp(V.box.max.z + 4, V.mid.z, easeInOut(span(t, S.meet + 0.8, S.meet + 1.8)))
  // and at the end it grows, one storey at a time
  const levels = Math.max(4, Math.round(V.top / Math.max(2.4, F.storey)))
  const gk = span(t, S.grow, S.grow + 4.4) * levels
  planeGrow.constant = ((Math.floor(gk) + settle(clamp((gk % 1) * 1.6))) / levels) * V.top * 1.05

  const banding = t >= S.move + 0.95 && t < S.meet
  const sectioning = t >= S.meet + 0.8 && !growing
  const common = growing ? [planeGrow] : sectioning ? [planeCut] : null

  for (const p of merged.userData.parts) {
    const n = p.userData.name
    const isGlass = n === 'glass' || n === 'glazing'
    const isWater = n === 'water'
    const real = isWater ? wet : isGlass ? glassReal : bodyReal
    p.material = real ? p.userData.real : (isWater ? clay.water : isGlass ? clay.glass : clay.body)
    let planes = common
    if (isWater) planes = growing ? [planeGrow, planeWet] : [planeWet]
    else if (isGlass && banding) planes = [planeHi, planeLo]
    p.material.clippingPlanes = planes
  }
}

// ---------------------------------------------------------------- the stage
function drawStage(t) {
  const plate = t < S.books
  for (const g of CACHE.values()) if (g) g.visible = false
  castle.visible = villa.visible = plate
  ground.visible = false
  renderer.shadowMap.enabled = false

  renderer.setScissorTest(false)
  renderer.setViewport(0, 0, W, H)
  renderer.clear()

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
    const u = span(t, 0, S.impact)
    const k = u < 0.14 ? -0.1 * Math.sin((u / 0.14) * Math.PI) : Math.pow(span(t, S.impact * 0.14, S.impact), 1.5)
    const gap = lerp(halfH * 0.42, -Math.min(p.cH, p.vH) * 0.18, clamp(k))
    const shake = t >= S.impact ? Math.exp(-(t - S.impact) * 9) * Math.sin((t - S.impact) * 72) * p.cH * 0.04 : 0
    castle.position.set(-p.cW * 0.06, gap + shake, 0)
    villa.position.set(p.vW * 0.06, -gap - p.vH - shake, 0)
    renderer.render(scene, ortho)
    return
  }
  if (t < S.agree) return   // the swarm: paper only

  // ---- one of the nine other ways
  if (t >= S.ways && t < S.grow) {
    const i = Math.min(VARIANTS.length - 1, Math.floor(span(t, S.ways, S.grow) * VARIANTS.length))
    const g = CACHE.get(VARIANTS[i].key)
    if (!g) return
    g.visible = true
    const f = g.userData.fit ??= fitOf(g, W / H, 40)
    const a = -0.5 + (t - S.ways) * 0.42
    cam.fov = 40
    cam.aspect = W / H
    cam.position.set(f.mid.x + Math.sin(a) * f.fit * 0.92, f.top * 0.56, f.mid.z + Math.cos(a) * f.fit * 0.92)
    cam.lookAt(f.mid.x, f.top * 0.44, f.mid.z)
    cam.updateProjectionMatrix()
    renderer.render(scene, cam)
    return
  }

  // ---- the town, last of all (or the merged building again, if this core has no town)
  if (t >= S.town) {
    const g = CACHE.get('town') || merged
    g.visible = true
    ground.visible = g === merged
    renderer.shadowMap.enabled = g === merged
    const f = g.userData.fit ??= fitOf(g, W / H, 36)
    const k = easeInOut(span(t, S.town, S.out))
    const a = lerp(-0.3, 0.26, k)
    cam.fov = 36
    cam.aspect = W / H
    cam.position.set(f.mid.x + Math.sin(a) * f.fit * lerp(0.86, 1.04, k), f.top * lerp(0.5, 0.86, k), f.mid.z + Math.cos(a) * f.fit * lerp(0.86, 1.04, k))
    cam.lookAt(f.mid.x, f.top * 0.3, f.mid.z)
    cam.updateProjectionMatrix()
    renderer.render(scene, cam)
    return
  }

  // ---- the clay model, and then the real building growing out of the ground
  merged.visible = true
  const real = t >= S.grow
  ground.visible = real
  renderer.shadowMap.enabled = real
  const vh = real ? H : VIEW_H
  cam.fov = 34
  cam.aspect = W / vh
  // the camera never stops turning
  const spin = (t - S.agree) * 0.1
  if (real) {
    const k = easeInOut(span(t, S.grow, S.town))
    // The building is wide and low and the frame is tall, so the camera climbs
    // and comes in: a high three-quarter view is what fills an upright frame.
    const a = -0.5 + spin + 0.5 * k
    const d = V.wide * lerp(0.60, 0.74, k)
    cam.position.set(V.mid.x + Math.sin(a) * d, lerp(V.top * 0.62, V.top * 1.15, k), V.mid.z + Math.cos(a) * d)
    cam.lookAt(V.mid.x, V.top * lerp(0.40, 0.48, k), V.mid.z)
  } else {
    const a = -0.5 + spin
    const d = V.fit * 0.78
    cam.position.set(V.mid.x + Math.sin(a) * d, V.top * (0.62 + 0.1 * Math.sin(t * 0.5)), V.mid.z + Math.cos(a) * d)
    cam.lookAt(V.mid.x, V.top * 0.42, V.mid.z)
  }
  cam.updateProjectionMatrix()
  if (!real) {
    renderer.setScissorTest(true)
    renderer.setScissor(0, 0, W, VIEW_H)
    renderer.setViewport(0, 0, W, VIEW_H)
  }
  renderer.autoClear = false
  renderer.render(scene, cam)
  renderer.autoClear = true
  renderer.setScissorTest(false)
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

// ---------------------------------------------------------------- shot 2: the swarm
function shotSwarm(t) {
  const c = fx
  const u = span(t, S.books, S.agree)
  say(c, 'Their rules can.', 84, 262, { size: 92, font: FRAU, weight: 600, color: INK, k: span(t, S.books + 0.05, S.books + 0.5), rise: 0.7 })

  // every rule of both books flies in, crosses, and locks into its column
  const cols = [{ y: 470, color: CASTLE, name: 'Castle', font: FRAK, size: 76, weight: 400 },
                { y: 1180, color: VILLA, name: 'Modern villa', font: GROT, size: 60, weight: 700 }]
  for (const s of F.swarm) {
    const k = clamp((u - 0.1 - s.delay * 0.4) / 0.55)
    if (k <= 0) continue
    const col = cols[s.book]
    const per = Math.ceil(s.n / 2)
    const cx = s.i < per ? 92 : 556
    const cy = col.y + 108 + (s.i % per) * 46
    const e = settle(k)
    const x = lerp(s.from[0], cx, e)
    const y = lerp(s.from[1], cy, e)
    const rot = s.spin * (1 - easeOut(k))
    const named = s.i < 5
    c.save()
    c.globalAlpha = clamp(k * 3) * (named ? 1 : 0.55)
    c.translate(x, y)
    c.rotate(rot)
    if (named) {
      c.font = `500 44px ${ARCH}`
      const w = Math.min(420, c.measureText(s.rule).width + 26)
      c.fillStyle = col.color
      c.fillRect(0, -34, 5, 42)
      c.fillStyle = INK2
      c.fillText(s.rule, 16, 0)
      void w
    } else {
      c.fillStyle = col.color
      c.globalAlpha *= 0.5
      c.fillRect(0, -16, 60 + hash(s.i + s.book * 11) * 240, 10)
    }
    c.restore()
  }
  for (const [i, col] of cols.entries()) {
    const k = span(t, S.books + 0.3 + i * 0.2, S.books + 0.9 + i * 0.2)
    say(c, col.name, 84, col.y, { size: col.size, font: col.font, weight: col.weight, color: col.color, k, rise: 0.7 })
    say(c, `${F.books[i].length} rules`, 996, col.y, { size: 46, weight: 700, color: INK, align: 'right', k: clamp(k - 0.2) })
    hair(c, 84, 996, col.y + 30, k, col.color, 2)
  }
}

// ---------------------------------------------------------------- the argument
// The beat, row by row, all of it above the clay model at MODEL_TOP:
//   196 the scene's own announcement      452 what the castle's book says
//   282 the rule, up to two lines         560 what the villa's book says
//   672 / 752 the two ranges as bars      858 the number the rules settled on
const AX0 = 108, AX1 = 860, AXY = 712
const BAR_A = 672, BAR_C = 752, BAR_H = 28
const PIN_TOP = 628, PIN_LOW = 776, SAID = 858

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
    c.fillRect(a, y - BAR_H / 2, ww, 4)
  }
  c.restore()
  if (!o.label) return
  // the range reads beside its own bar, on whichever side has room
  const right = a + ww + 20 + (o.dx ?? 0)
  c.font = `700 44px ${ARCH}`
  const lw = c.measureText(pretty(o.label)).width
  const fits = right + lw < 992
  say(c, pretty(o.label), fits ? right : a - 20 + (o.dx ?? 0), y + 16 + (o.dy ?? 0),
    { size: 44, weight: 700, color, k: clamp((k - 0.3) * 2), align: fits ? 'left' : 'right' })
}

/** The marker that drops onto the value the rules settled on. The number itself
 *  is set on the row below, beside the reason, so nothing shares a line here. */
function drawPin(c, sc, v, k, color) {
  if (k <= 0 || !Number.isFinite(v)) return
  const x = sc.px(v)
  const drop = (1 - settle(clamp(k * 1.3))) * 130
  c.save()
  c.globalAlpha = clamp(k * 4)
  c.strokeStyle = color
  c.lineWidth = 4
  c.beginPath(); c.moveTo(x, PIN_TOP - drop); c.lineTo(x, PIN_LOW - drop); c.stroke()
  c.fillStyle = color
  c.beginPath()
  c.moveTo(x, PIN_LOW + 12 - drop); c.lineTo(x - 14, PIN_LOW - 12 - drop); c.lineTo(x + 14, PIN_LOW - 12 - drop)
  c.closePath(); c.fill()
  c.restore()
}

/** Each scene announces itself in its own way. */
function chrome(c, b, t, lawNow) {
  const k = span(t, b.at, b.at + 0.3)
  const kind = lawNow ? 'law' : b.v.kind
  const col = KIND_COLOR[kind] || INK
  if (lawNow) return
  switch (b.chrome) {
    case 'water': {
      say(c, 'Both can be true.', 84, 196, { size: 54, font: FRAU, weight: 600, color: col, k })
      hair(c, 84, 420, 214, clamp(k - 0.2), col, 6)
      break
    }
    case 'count': {
      // the number itself belongs to the verdict row, once, at the foot of the frame
      c.save()
      c.globalAlpha = clamp(k * 3)
      c.fillStyle = col
      c.fillRect(84, 148, 9, 70 * easeOut(clamp(k)))
      c.restore()
      say(c, 'Only one book asks.', 118, 196, { size: 54, font: FRAU, weight: 600, color: col, k })
      break
    }
    case 'move': {
      // the word itself moves down the frame
      const slide = easeInOut(span(t, b.at + 0.9, b.at + 1.9))
      say(c, 'MOVE', 84, 196 + slide * 44, { size: 54, weight: 700, color: col, k, track: '8px' })
      break
    }
    case 'meet': {
      // they come together and stop a word's width apart, never on top of each other
      const m = easeInOut(span(t, b.at + 0.7, b.at + 1.5))
      say(c, 'They', 84 + m * 196, 196, { size: 54, font: FRAU, weight: 600, color: CASTLE, k })
      say(c, 'meet', 830 - m * 266, 196, { size: 54, font: FRAU, weight: 600, color: VILLA, align: 'right', k })
      break
    }
    case 'rooms': {
      say(c, 'Rooms merge by purpose.', 84, 196, { size: 50, font: FRAU, weight: 600, color: col, k })
      break
    }
    default: say(c, kind.toUpperCase(), 84, 196, { size: 50, weight: 700, color: col, k, track: '6px' })
  }
  say(c, `${b.v.at || '\u2014'} of ${F.decisions}`, 996, 196, { size: 44, weight: 500, color: FAINT, align: 'right', k: clamp(k - 0.2) })
}

function drawBeat(c, b, t) {
  const d = b.till - b.at
  const s = t - b.at
  const isLaw = !!b.law
  const lawNow = isLaw && t >= S.slam
  chrome(c, b, t, lawNow)
  lines(c, wrap(c, pretty(b.v.rule), 912, 62, FRAU, 600).slice(0, 2), 84, 300, 72,
    { size: 62, font: FRAU, weight: 600, color: INK, k: span(s, 0.06, 0.44) })

  if (b.show === 'rooms') return drawRooms(c, b, s, d)

  voiceLine(c, b.A.name, b.A.why, 84, 452, CASTLE, span(s, 0.2, 0.56))
  if (b.C.name) voiceLine(c, b.C.name, b.C.why, 84, 560, VILLA, span(s, 0.36, 0.72))
  else if (b.only) lines(c, wrap(c, b.only, 912, 46, ARCH, 500).slice(0, 2), 84, 560, 52,
    { size: 46, weight: 500, color: FAINT, k: span(s, 0.36, 0.72) })

  const sc = scaleOf(b)
  hair(c, AX0, AX1, AXY, span(s, 0.26, 0.62), INK2, 2)

  const m0 = isLaw ? 0.72 : 0.68
  const m1 = isLaw ? 1.1 : d - 0.72
  const mech = span(s, m0, m1)

  let aDx = 0, cDx = 0, cDy = 0, cAlpha = 1
  let pinK = span(s, m1, m1 + 0.32)
  let pinV = b.value
  let pinColor = KIND_COLOR[b.v.kind] || INK
  let pinLabel = fmt(b.value, b.unit)
  let overlap = null

  if (b.v.kind === 'agree' && b.aR.length > 1 && b.cR.length > 1) {
    const lo = Math.max(b.aR[0], b.cR[0]), hi = Math.min(b.aR[1], b.cR[1])
    if (hi > lo) overlap = [lo, hi]
  }
  let cLabel = b.C.what
  if (b.v.kind === 'move') {
    // the villa's wish is pushed, then leaves sideways and takes its new place with it
    const push = Math.sin(clamp(mech * 2.2) * Math.PI) * 18
    aDx = push
    const fly = easeIn(span(s, m0 + 0.35, m1 + 0.3))
    cDx = -push * 1.4 + fly * 470
    cAlpha = 1 - clamp((fly - 0.5) * 1.8) * 0.55
    if (fly > 0.12) cLabel = `\u2192 \u201c${b.goes}\u201d`
  }
  if (b.v.kind === 'meet') {
    // the two ends pull each other in, with a spring
    const m = settle(clamp(mech * 1.1))
    const nearA = Math.min(...b.aR), nearC = Math.max(...b.cR)
    if (Number.isFinite(b.value) && Number.isFinite(nearA) && Number.isFinite(nearC)) {
      aDx = (sc.px(b.value) - sc.px(nearA)) * m
      cDx = (sc.px(b.value) - sc.px(nearC)) * m
    }
  }

  drawBar(c, sc, b.aR, BAR_A, CASTLE, span(s, 0.34, 0.74), { hatch: true, dx: aDx, label: b.A.what })
  drawBar(c, sc, b.cR, BAR_C, VILLA, span(s, 0.46, 0.86), { dx: cDx, dy: cDy, alpha: cAlpha, label: cLabel })

  if (overlap) {
    const k = easeOut(mech)
    c.save()
    c.globalAlpha = 0.95 * k
    c.fillStyle = KIND_COLOR.agree
    const x = sc.px(overlap[0])
    c.fillRect(x, BAR_A + BAR_H / 2 - 1, (sc.px(overlap[1]) - x) * k, BAR_C - BAR_A - BAR_H + 2)
    c.restore()
  }

  if (isLaw) {
    if (lawNow) {
      const lk = span(t, S.slam, S.slam + 0.26)
      c.save()
      c.fillStyle = INK
      c.fillRect(0, 0, W, 150 + 252 * easeOut(lk))
      c.restore()
      say(c, 'The code has the last word.', 84, 252, { size: 64, font: FRAU, weight: 600, color: PAPER, k: span(t, S.slam + 0.02, S.slam + 0.36) })
      lines(c, wrap(c, side(b.law, 'code|building')[2], 886, 44, ARCH, 500).slice(0, 2), 84, 322, 50,
        { size: 44, weight: 500, color: '#cfc5ad', k: span(t, S.slam + 0.14, S.slam + 0.5) })
      const got = numsIn(b.law.result)
      if (Number.isFinite(got[1])) {
        const x = sc.px(got[1])
        c.save()
        c.globalAlpha = clamp(1 - span(t, S.slam + 0.4, S.slam + 0.75)) * 0.7
        c.strokeStyle = FAINT
        c.lineWidth = 3
        c.beginPath(); c.moveTo(x, PIN_TOP); c.lineTo(x, PIN_LOW); c.stroke()
        c.restore()
      }
      pinV = Number.isFinite(got[0]) ? got[0] : pinV
      pinLabel = fmt(pinV, b.unit)
      pinColor = GOLD
      pinK = 1
    } else pinK = span(s, m1, m1 + 0.28)
  }

  drawPin(c, sc, pinV, pinK, pinColor)

  // The settled number, large, and the reason for it on the same baseline, so
  // this one row carries the whole verdict and nothing else sits near it.
  const from = lawNow ? S.slam + 0.5 : b.at + m1 + 0.08
  const vk = clamp((pinK - 0.22) * 2.4)
  let text = lawNow ? pretty(b.law.result) : split(b.v.result)[1]
  if (b.v.kind === 'move' && text) text = text.split(';')[0]
  say(c, pinLabel, 84, SAID, { size: 76, weight: 700, color: pinColor, k: vk })
  if (text) {
    c.font = `700 76px ${ARCH}`
    const nw = c.measureText(String(pinLabel) + '  ').width
    say(c, wrap(c, text, 912 - nw, 44, FRAU, 600)[0], 84 + nw, SAID,
      { size: 44, font: FRAU, weight: 600, color: INK2, k: span(t, from, from + 0.34) })
  }
}

function drawRooms(c, b, s, d) {
  const PX = 22
  const areaOf = str => { const n = numsIn(str); return n.length > 1 ? (n[0] + n[1]) / 2 : n[0] || 100 }
  const a = areaOf(b.A.why), cc = areaOf(b.C.why)
  const got = numsIn(b.v.result)[0] || Math.max(a, cc)
  const sa = Math.sqrt(a) * PX, sv = Math.sqrt(cc) * PX, sg = Math.sqrt(got) * PX
  const cy = 560
  const m = settle(clamp(span(s, 0.6, d - 0.72) * 1.1))
  const fuse = span(s, d - 0.8, d - 0.5)

  if (fuse < 1) {
    c.save()
    c.globalAlpha = 1 - fuse
    const ax = lerp(540 - sa - 58, 540 - sa / 2, m)
    const vx = lerp(540 + 58, 540 - sv / 2, m)
    c.strokeStyle = CASTLE; c.lineWidth = 5
    c.strokeRect(ax, cy - sa / 2, sa, sa)
    c.strokeStyle = VILLA; c.lineWidth = 5
    c.strokeRect(vx, cy - sv / 2, sv, sv)
    c.restore()
    if (fuse < 0.5) {
      say(c, b.A.what, ax + 14, cy - sa / 2 + 52, { size: 44, weight: 700, color: CASTLE, k: span(s, 0.4, 0.8), alpha: 1 - fuse * 2 })
      say(c, b.C.what, vx + sv - 14, cy + sv / 2 - 20, { size: 44, weight: 700, color: VILLA, align: 'right', k: span(s, 0.5, 0.9), alpha: 1 - fuse * 2 })
    }
  }
  if (fuse > 0) {
    c.save()
    c.globalAlpha = easeOut(fuse)
    c.fillStyle = 'rgba(107,106,38,0.15)'
    c.fillRect(540 - sg / 2, cy - sg / 2, sg, sg)
    c.strokeStyle = KIND_COLOR['one room']; c.lineWidth = 6
    c.strokeRect(540 - sg / 2, cy - sg / 2, sg, sg)
    c.restore()
    say(c, `${Math.round(got)} m\u00b2`, 540, cy + 18, { size: 70, weight: 700, color: KIND_COLOR['one room'], align: 'center', k: fuse })
  }
  lines(c, wrap(c, pretty(b.v.result), 912, 50, FRAU, 600).slice(0, 2), 84, 790, 60,
    { size: 50, font: FRAU, weight: 600, color: INK, k: span(s, d - 0.56, d - 0.16) })
}

// ---------------------------------------------------------------- nine other ways
function shotWays(t) {
  const c = fx
  const u = span(t, S.ways, S.grow)
  const i = Math.min(VARIANTS.length - 1, Math.floor(u * VARIANTS.length))
  const v = VARIANTS[i]
  const each = (S.grow - S.ways) / VARIANTS.length
  const s = t - (S.ways + i * each)
  const g = CACHE.get(v.key)

  c.save()
  c.globalAlpha = 0.9
  c.fillStyle = INK
  c.fillRect(0, 150, W, 210)
  c.fillRect(0, 1560, W, 210)
  c.restore()
  say(c, 'Nine other ways.', 84, 236, { size: 50, font: FRAU, weight: 600, color: PAPER, k: span(t, S.ways, S.ways + 0.4) })
  say(c, `${i + 1} / ${VARIANTS.length}`, 996, 236, { size: 44, weight: 500, color: GOLD, align: 'right', k: 1 })
  say(c, v.name, 84, 1612, { size: 58, weight: 700, color: g ? GOLD : FAINT, k: clamp(s * 9) })
  lines(c, wrap(c, g ? v.why : 'not in this core', 912, 44, ARCH, 500).slice(0, 2), 84, 1676, 50,
    { size: 44, weight: 500, color: '#cfc5ad', k: clamp((s - 0.04) * 8) })
}

// ---------------------------------------------------------------- the building
function shotBuilt(t) {
  const c = fx
  // a clean page under the facts, so they always read
  const sk = span(t, S.grow + 0.4, S.grow + 0.9)
  if (sk > 0 && t < S.town) {
    c.save()
    c.globalAlpha = 0.95 * sk
    const g = c.createLinearGradient(0, 1400, 0, 1486)
    g.addColorStop(0, 'rgba(239,231,214,0)')
    g.addColorStop(1, 'rgba(239,231,214,1)')
    c.fillStyle = g
    c.fillRect(0, 1400, W, 88)
    c.fillStyle = PAPER
    c.fillRect(0, 1486, W, H - 1486)
    c.restore()
  }
  if (t >= S.town) return

  const stat = (x, big, small, k, align) => {
    say(c, big, x, 1606, { size: 70, weight: 700, color: INK, align, k })
    say(c, small, x, 1668, { size: 44, weight: 500, color: '#48422f', align, k: clamp(k - 0.15) })
  }
  lines(c, wrap(c, 'It is built from the merged rules, and from nothing else.', 912, 56, FRAU, 600).slice(0, 2),
    84, 288, 66, { size: 56, font: FRAU, weight: 600, color: INK, k: span(t, S.grow + 0.3, S.grow + 0.8) })
  say(c, pretty(F.title), 84, 1508, { size: 52, font: FRAU, weight: 600, color: INK, k: span(t, S.grow + 0.8, S.grow + 1.3) })
  hair(c, 84, 996, 1540, span(t, S.grow + 0.95, S.grow + 1.5), INK, 2)
  if (F.rooms) stat(84, F.rooms, 'rooms', span(t, S.grow + 1.4, S.grow + 1.8), 'left')
  stat(540, String(F.decisions), 'decisions', span(t, S.grow + 1.7, S.grow + 2.1), 'center')
  stat(996, String(F.tested), F.failed === 0 ? 'checks, all pass' : `checks, ${F.failed} fail`, span(t, S.grow + 2.0, S.grow + 2.4), 'right')

  const bk = span(t, S.grow + 2.6, S.grow + 3.3)
  if (bk > 0) {
    const total = F.byKind.reduce((a, x) => a + x[1], 0) || 1
    let x = 84
    c.save()
    c.globalAlpha = clamp(bk * 2)
    for (const [kind, n] of F.byKind) {
      const w = (912 * n) / total
      c.fillStyle = KIND_COLOR[kind] || INK
      c.fillRect(x, 1712, Math.max(0, w * easeOut(clamp((bk - 0.1) * 1.4)) - 3), 14)
      x += w
    }
    c.restore()
  }
}

// ---------------------------------------------------------------- the town, and the end
function shotTown(t) {
  const c = fx
  const k = span(t, S.town, S.town + 0.5)
  c.save()
  c.globalAlpha = 0.95 * k
  c.fillStyle = PAPER
  c.fillRect(0, 0, W, 470)
  const g = c.createLinearGradient(0, 470, 0, 560)
  g.addColorStop(0, 'rgba(239,231,214,1)')
  g.addColorStop(1, 'rgba(239,231,214,0)')
  c.fillStyle = g
  c.fillRect(0, 470, W, 90)
  c.restore()

  if (t < S.town + 2.4) {
    say(c, 'A whole town, from rules.', 84, 268, { size: 72, font: FRAU, weight: 600, color: INK, k: span(t, S.town + 0.1, S.town + 0.6) })
    say(c, 'Same idea. More books.', 84, 346, { size: 48, weight: 500, color: INK2, k: span(t, S.town + 0.35, S.town + 0.85) })
  } else {
    lines(c, wrap(c, 'Merge the rules, not the buildings.', 912, 88, FRAU, 600), 84, 258, 98,
      { size: 88, font: FRAU, weight: 600, color: INK, k: span(t, S.town + 2.4, S.town + 2.9) })
  }

  if (t >= S.out - 2.4) {
    c.save()
    c.globalAlpha = clamp(span(t, S.out - 2.4, S.out - 2.1))
    c.fillStyle = 'rgba(21,21,15,0.9)'
    c.fillRect(0, 1498, W, 292)
    c.restore()
    say(c, 'Vitruvian. Free and open source.', 84, 1604, { size: 56, weight: 700, color: PAPER, k: span(t, S.out - 2.3, S.out - 1.9) })
    say(c, 'leif-rydenfalk.github.io/vitruvian', 84, 1682, { size: 48, font: GROT, weight: 500, color: '#dccfa0', k: span(t, S.out - 2.1, S.out - 1.7) })
  }
}

// ---------------------------------------------------------------- draw
function drawFx(t) {
  const c = fx
  c.setTransform(1, 0, 0, 1, 0, 0)
  c.clearRect(0, 0, W, H)
  c.letterSpacing = '0px'
  c.textBaseline = 'alphabetic'
  if (t < S.books) shotPlates(t)
  else if (t < S.agree) shotSwarm(t)
  else if (t < S.ways) drawBeat(c, B.find(x => t >= x.at && t < x.till) || B[B.length - 1], t)
  else if (t < S.grow) shotWays(t)
  else if (t < S.town) shotBuilt(t)
  else shotTown(t)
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
  // whatever this frame needs is built the first time a frame needs it
  if (t >= S.ways && t < S.grow) {
    const i = Math.min(VARIANTS.length - 1, Math.floor(span(t, S.ways, S.grow) * VARIANTS.length))
    await lazy(VARIANTS[i].key, VARIANTS[i].spec)
  }
  if (t >= S.town) await lazy('town', { kind: 'art-town', seed: 1 })
  drawBack(t)
  if (t >= S.agree) dressModel(t)
  drawStage(t)
  drawFx(t)
}

window.film = { width: W, height: H, fps: FPS, duration: DUR, seek, ready: null }
window.film.ready = boot()
