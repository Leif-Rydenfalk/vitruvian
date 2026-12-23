// "A book of rules" — the long explainer, 1920x1080, 153 s.
//
// The film is a reference book opened flat. Matter and print trade places:
// a real building from the engine drains into a two-tone plate, the rules
// argue on paper, and only what the rules settled is ever built again.
//
// Ten chapters, each with one way of moving:
//   A  print          type lands line by line on a still plate
//   B  collision      two columns of rules converge down the middle
//   C  filmstrip      five panels slide sideways; bars slide inside them
//   D  areas to scale two rooms translate and fuse, drawn to a scale bar
//   E  growth         the building rises out of the ground, camera orbits
//   F  tally          249 cells fill on the beat; nothing else moves
//   G  lateral dolly  the camera tracks sideways; the building match-cuts
//   H  crane          the camera climbs three towers
//   I  stillness      nothing moves but the type
//   J  last rise
//
// Every word and number on screen is read out of the core at runtime: the
// verdicts, their reasons and ranges, the facts, the checks, the rule texts
// and their sources, the names of the seven ways to merge in space. Nothing
// is invented here, and the limits are stated in the film.

import * as THREE from 'three'
import '@fontsource-variable/archivo'
import '@fontsource-variable/fraunces'
import '@fontsource-variable/space-grotesk'
import '@fontsource/unifrakturcook'
import { building, growTo, open } from '../lib/engine.js'

const W = 1920, H = 1080, FPS = 30, DUR = 153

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
  '700 100px "Archivo Variable"', '600 100px "Archivo Variable"', '500 100px "Archivo Variable"',
  '600 100px "Fraunces Variable"', '700 100px "Fraunces Variable"',
  '700 100px "Space Grotesk Variable"', '500 100px "Space Grotesk Variable"',
  '400 100px "UnifrakturCook"',
]

// ---------------------------------------------------------------- the clock
// 100 bpm. Every cut lands on a 0.6 s beat.
const S = {
  open: 0, plate: 4.2, castleBook: 4.8, villaBook: 11.4, claim: 17.4,
  collide: 19.2,
  ways: 25.2, wayStep: 7.2,            // five panels: 25.2 32.4 39.6 46.8 54.0
  rooms: 61.2, fuse: 64.8, many: 69.0,
  grow: 73.2,
  checks: 86.4,
  others: 97.2, other2: 106.2,
  space: 115.2, tower1: 117.0, towerStep: 6.0,
  limits: 135.0,
  end: 145.2,
  out: DUR,
}
const WAY_AT = i => S.ways + i * S.wayStep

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
  for (const word of String(text ?? '').split(/\s+/)) {
    if (!word) continue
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
  c.rect(-40, y - size * 0.98, W + 80, size * 1.3)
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
  list.forEach((l, i) => say(c, l, x, y + i * step, { ...o, k: clamp((k - i * 0.14) * 1.4) }))
}

/** Wrapped type, measured against an explicit width and clamped in height. */
function block(c, text, x, y, maxW, o = {}) {
  const size = o.size ?? 48
  const step = o.step ?? Math.round(size * 1.22)
  const rows = wrap(c, text, maxW, size, o.font ?? ARCH, o.weight ?? 500).slice(0, o.max ?? 3)
  lines(c, rows, x, y, step, o)
  return y + (rows.length - 1) * step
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

function chip(c, x, y, color, k, s = 32) {
  if (k <= 0) return
  c.save()
  c.globalAlpha = clamp(k * 3)
  c.fillStyle = color
  c.fillRect(x, y, s * easeOut(clamp(k)), s)
  c.restore()
}

function veil(c, a, color = PAPER) {
  if (a <= 0) return
  c.save()
  c.globalAlpha = clamp(a)
  c.fillStyle = color
  c.fillRect(0, 0, W, H)
  c.restore()
}

/** A soft wash of ink, so that pale type stays readable over the sky. */
function scrim(c, x, y, w, h, a, from = 'top') {
  if (a <= 0) return
  const g = from === 'top' ? c.createLinearGradient(0, y, 0, y + h) : c.createLinearGradient(0, y + h, 0, y)
  g.addColorStop(0, `rgba(18,18,12,${(a).toFixed(3)})`)
  g.addColorStop(1, 'rgba(18,18,12,0)')
  c.save()
  c.fillStyle = g
  c.fillRect(x, y, w, h)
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

const num = n => String(n).replace(/\B(?=(\d{3})+(?!\d))/g, '\u2009')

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
const SUN_AZ = 0.95, SUN_ALT = 0.56
const sunDir = new THREE.Vector3(Math.cos(SUN_AZ) * Math.cos(SUN_ALT), Math.sin(SUN_ALT), Math.sin(SUN_AZ) * Math.cos(SUN_ALT)).normalize()
const sun = new THREE.DirectionalLight(0xfff2dd, 7)
sun.castShadow = true
sun.shadow.mapSize.set(1536, 1536)   // 2048 cost a third of the frame for no visible gain
sun.shadow.bias = -0.0004
scene.add(sun, sun.target)
scene.add(new THREE.HemisphereLight(0xb6cfe2, 0x8d8470, 1.1))

const cam = new THREE.PerspectiveCamera(32, W / H, 0.5, 14000)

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

const THIN = new Set(['glass', 'glazing', 'water', 'lamp'])

/** Gives every part a second material: the same building, reprinted in one ink. */
function duotone(group, dark, light) {
  for (const p of group.userData.parts) {
    p.userData.real = p.material
    const col = THIN.has(p.userData.name) ? light : dark
    p.userData.plate = new THREE.MeshStandardMaterial({
      color: col, emissive: new THREE.Color(col).multiplyScalar(0.42),
      roughness: 1, metalness: 0, side: THREE.DoubleSide,
    })
  }
}

/** Matter or print. */
function wear(group, plate) {
  for (const p of group.userData.parts) {
    const m = plate ? p.userData.plate : p.userData.real
    if (m && p.material !== m) p.material = m
    p.castShadow = !plate && !THIN.has(p.userData.name)
    p.receiveShadow = !plate
  }
}

// ---------------------------------------------------------------- the build
const G = {}          // the groups, by name
const V = {}          // the views: box, size, top, reach
const F = {}          // the facts, all from the core
const B = []          // the five ways, each one a real verdict of this design
const T = []          // the towers whose books merged in space
let ground = null, grainPat = null, model = null, cat = null

const viewOf = g => {
  const box = g.userData.box
  const size = box.getSize(new THREE.Vector3())
  const mid = box.getCenter(new THREE.Vector3())
  return { g, box, size, mid, top: box.max.y, R: Math.hypot(size.x, size.z) * 0.5 }
}

/** The distance that actually holds the thing, and how far to slide the frame. */
function framing(v, leftCover = 0, rightCover = 0, lift = 0.62) {
  const visW = W - leftCover - rightCover
  const halfV = ((cam.fov * Math.PI) / 180) / 2
  const halfH = Math.atan(Math.tan(halfV) * (visW / H))
  const fit = Math.max(v.R / Math.tan(halfH), (v.top * lift + v.R * 0.3) / Math.tan(halfV))
  return { fit, slide: leftCover + visW / 2 - W / 2 }
}

function aimSun(v) {
  const r = v.R * 1.5 + 12
  sun.position.copy(v.mid).setY(0).addScaledVector(sunDir, r * 3)
  sun.target.position.copy(v.mid).setY(v.top * 0.3)
  sun.target.updateMatrixWorld()
  Object.assign(sun.shadow.camera, { left: -r, right: r, top: r, bottom: -r, near: 1, far: r * 7 })
  sun.shadow.camera.updateProjectionMatrix()
  sun.shadow.normalBias = r / 900
}

function factsOf(g) {
  const list = g?.userData?.model?.facts ?? []
  return n => list.find(f => f[0] === n)?.[1]
}

/**
 * The real verdict for a rule. If this design settled that rule some other way,
 * the first verdict of the same kind stands in, so the chapter still shows a
 * true example of that kind and never an empty panel.
 */
function verdict(list, rule, kind) {
  const l = list || []
  const found = l.find(d => d.rule === rule && d.kind === kind) || l.find(d => d.kind === kind)
  return found ? { ...found, at: l.indexOf(found) + 1 } : { rule, kind, result: '', built: '', sides: [], at: 0 }
}

const named = (v, who) => (v.sides || []).find(x => new RegExp(who, 'i').test(x[0]))
/** The two sides of a verdict: by name where the names are known, else in order. */
function twoSides(v) {
  const s = v.sides || []
  const a = named(v, 'castle|school|monastery') || s[0] || ['', '', '']
  const b = named(v, 'villa|modern') || (s[1] !== a ? s[1] : null) || ['', '', '']
  return [a, b]
}
const sideOf = (v, who) => named(v, who) || ['', '', '']

async function tryBuild(spec, opts) {
  try {
    return await building(spec, opts)
  } catch (e) {
    console.warn('could not build', JSON.stringify(spec), String(e && e.message || e))
    return null
  }
}

async function boot() {
  await Promise.all(FONTS.map(f => document.fonts.load(f).catch(() => {})))

  // paper grain
  const gc0 = document.createElement('canvas')
  gc0.width = gc0.height = 256
  const gc = gc0.getContext('2d')
  const img = gc.createImageData(256, 256)
  for (let i = 0; i < 256 * 256; i++) {
    const v = 128 + (hash(i) * 2 - 1) * 34
    img.data[i * 4] = img.data[i * 4 + 1] = img.data[i * 4 + 2] = v
    img.data[i * 4 + 3] = 255
  }
  gc.putImageData(img, 0, 0)
  grainPat = bg.createPattern(gc0, 'repeat')

  scene.environment = new THREE.PMREMGenerator(renderer).fromEquirectangular(airTexture()).texture

  cat = (await open()).catalogue

  G.castle = await building({ kind: 'merged', seed: 3, parts: 'castle' })
  G.villa = await building({ kind: 'merged', seed: 3, parts: 'villa' })
  G.merged = await building({ kind: 'merged', seed: 3, parts: 'castle,villa' })
  G.school = await tryBuild({ kind: 'merged', seed: 5, parts: 'school,castle' })
  G.monastery = await tryBuild({ kind: 'merged', seed: 2, parts: 'monastery,villa' })

  // Three books of art, merged in space three different ways. Two works each,
  // so that both books really have an opinion and the verdicts are real.
  const wantTowers = [
    { parts: 'rose-window,coral', moves: 'strands', seed: 4 },
    { parts: 'great-wave,circuit', moves: 'around', seed: 6 },
    { parts: 'arabesque,nautilus', moves: 'graft', seed: 2 },
  ]
  for (const w of wantTowers) {
    const g = await tryBuild({ kind: 'art-tower', seed: w.seed, parts: w.parts, moves: w.moves, floors: 26, width: 40 })
    if (!g) continue
    const f = factsOf(g)
    T.push({
      g, v: viewOf(g), want: w.moves,
      from: f('Merged from') || '',
      how: f('Way of merging') || '',
      counted: f('Rules merged') || '',
      height: f('Height') || '',
      kept: (g.userData.model.merged || []).find(d => d.kind === 'move') || null,
    })
  }

  duotone(G.castle, 0x8f3a1d, 0xd79a6c)
  duotone(G.villa, 0x11586b, 0x8fc0c7)
  duotone(G.merged, 0x3a382c, 0x9aa39c)
  G.castle.rotation.y = 0.24
  G.villa.rotation.y = -0.18

  for (const k of Object.keys(G)) if (G[k]) { G[k].visible = false; scene.add(G[k]) }
  for (const x of T) { x.g.visible = false; scene.add(x.g) }

  model = G.merged.userData.model
  const fact = factsOf(G.merged)

  // ---- what the core says about this design
  F.title = pretty(fact('Merged from') || 'Castle + Modern villa')
  F.rooms = fact('Rooms')
  F.height = fact('Height')
  F.area = pretty(fact('Net floor area') || '')
  F.counted = fact('Rules merged') || ''
  F.decisions = (model.merged || []).length
  F.tested = (model.checks || []).reduce((a, c) => a + c.tested, 0)
  F.failed = (model.checks || []).reduce((a, c) => a + c.failed, 0)
  F.byKind = ['agree', 'one room', 'add', 'move', 'meet', 'law']
    .map(k => [k, (model.merged || []).filter(d => d.kind === k).length]).filter(x => x[1] > 0)

  // Each book on its own: one `add` verdict per wish it asks for.
  const ownRules = g => (g.userData.model.merged || []).filter(d => d.kind === 'add')
  F.books = [
    { title: 'Castle', font: FRAK, weight: 400, size: 138, color: CASTLE, rules: ownRules(G.castle) },
    { title: 'Modern villa', font: GROT, weight: 700, size: 92, color: VILLA, rules: ownRules(G.villa) },
  ]
  // Which rule names the two books share, and which belong to one of them.
  const nameA = new Set(F.books[0].rules.map(d => d.rule))
  const nameC = new Set(F.books[1].rules.map(d => d.rule))
  F.shared = [...nameA].filter(n => nameC.has(n))
  F.onlyA = [...nameA].filter(n => !nameC.has(n))
  F.onlyC = [...nameC].filter(n => !nameA.has(n))

  // ---- the checks, joined to the real rule texts and their sources
  const ruleById = Object.fromEntries((cat.rules || []).map(r => [r.id, r]))
  F.checked = (model.checks || []).map(c => ({ ...c, def: ruleById[c.rule] || null }))
  const topics = new Map()
  for (const c of F.checked) {
    const key = c.def?.topic || 'Other'
    const e = topics.get(key) || { name: key, tested: 0, failed: 0 }
    e.tested += c.tested; e.failed += c.failed
    topics.set(key, e)
  }
  F.topics = [...topics.values()].sort((a, b) => b.tested - a.tested)
  // Three real rules to name, the most measured ones that carry a source.
  F.named = F.checked.filter(c => c.def && c.def.text && c.def.source)
    .sort((a, b) => b.tested - a.tested).slice(0, 3)
  F.conventions = F.checked.filter(c => c.def && c.def.use === 'convention').reduce((a, c) => a + c.tested, 0)
  F.sources = [...new Set(F.checked.filter(c => c.def?.source).map(c => c.def.source.split(/[,;]/)[0].trim()))].slice(0, 3)

  // ---- the five ways, each a real verdict of castle + modern villa
  const m = model.merged || []
  const vWater = verdict(m, 'Water around or beside it', 'agree')
  const vTower = verdict(m, 'Corner towers', 'add')
  const vGlass = verdict(m, 'Glass outside, near the ground', 'move')
  const vThick = verdict(m, 'Thickness of outer walls', 'meet')
  // The fifth way is whichever rule the code actually overruled on this design,
  // and the verdict the two books had reached for that same rule.
  const vLaw = m.find(d => d.kind === 'law') || null
  const before = vLaw ? m.find(d => d.rule === vLaw.rule && d.kind !== 'law') : null
  const vRaise = before ? { ...before, at: m.indexOf(before) + 1 } : verdict(m, 'Floor above the land', 'meet')

  B.push(
    { v: vWater },
    { v: vTower, only: 'Only one book has an opinion here. Nothing contradicts it, so it is kept.' },
    { v: vGlass, goes: (String(vGlass.result).match(/in [\u201c"]?([^"\u201d]+)["\u201d]?\s*$/) || [])[1] || '' },
    { v: vThick },
    { v: vRaise, law: vLaw ? { ...vLaw, at: m.indexOf(vLaw) + 1 } : null },
  )
  B.forEach((b, i) => {
    b.at = WAY_AT(i)
    b.till = b.at + S.wayStep
    const [a, q] = twoSides(b.v)
    b.A = { name: a[0], what: a[1], why: a[2], color: CASTLE }
    b.C = { name: q[0], what: q[1], why: q[2], color: VILLA }
    b.unit = unitIn(b.A.what || b.C.what || b.v.result)
    b.aR = numsIn(b.A.what)
    b.cR = numsIn(b.C.what)
    b.value = numsIn(split(b.v.result)[0])[0]
  })

  // ---- the rooms that became one room, by purpose
  F.oneRoom = m.filter(d => d.kind === 'one room')
  F.manyRooms = m.filter(d => d.kind === 'add' && /^Rooms to /.test(d.rule))
  F.room = F.oneRoom[0] ? { ...F.oneRoom[0] } : null
  if (F.room) {
    const [a, q] = twoSides(F.room)
    F.room.A = { name: a[0], what: a[1], why: a[2] }
    F.room.C = { name: q[0], what: q[1], why: q[2] }
  }

  // ---- the seven ways to merge in space, as the core names them
  F.ways = (cat.ways || []).map(w => ({ id: w[0], name: w[1], both: w[2] }))

  // ---- views and the ground they stand on
  V.castle = viewOf(G.castle)
  V.villa = viewOf(G.villa)
  V.m = viewOf(G.merged)
  if (G.school) V.school = viewOf(G.school)
  if (G.monastery) V.monastery = viewOf(G.monastery)

  let reach = Math.max(V.m.R, V.castle.R, V.villa.R)
  for (const x of T) reach = Math.max(reach, x.v.R)
  ground = new THREE.Mesh(
    new THREE.CircleGeometry(Math.max(1600, reach * 26), 72),
    new THREE.MeshStandardMaterial({ color: 0xc2b9a1, roughness: 0.97, metalness: 0 })
  )
  ground.rotation.x = -Math.PI / 2
  ground.position.y = -0.06
  ground.receiveShadow = true
  ground.visible = false
  scene.add(ground)
  return true
}

// ---------------------------------------------------------------- stage
const SKY = t => t < S.plate || (t >= S.grow && t < S.checks) || (t >= S.others && t < S.limits) || t >= S.end

function paintSky() {
  const g = bg.createLinearGradient(0, 0, 0, H)
  g.addColorStop(0, '#7ea4c0')
  g.addColorStop(0.42, '#b9ccd4')
  g.addColorStop(0.74, '#e7dbc4')
  g.addColorStop(1, '#d4c7ae')
  bg.fillStyle = g
  bg.fillRect(0, 0, W, H)
}

function drawBack(t) {
  bg.setTransform(1, 0, 0, 1, 0, 0)
  bg.clearRect(0, 0, W, H)
  if (SKY(t)) paintSky()
  else {
    bg.fillStyle = PAPER
    bg.fillRect(0, 0, W, H)
    bg.fillStyle = PAGE_HI
    bg.fillRect(0, 0, W, 148)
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

/** Puts one building on the stage and nothing else. */
function only(group) {
  for (const k of Object.keys(G)) if (G[k]) G[k].visible = G[k] === group
  for (const x of T) x.g.visible = x.g === group
}

function place(v, { az, dist, high, look, leftCover = 0, rightCover = 0, lift = 0.62 }) {
  const f = framing(v, leftCover, rightCover, lift)
  const d = f.fit * dist
  cam.position.set(v.mid.x + Math.sin(az) * d, high, v.mid.z + Math.cos(az) * d)
  cam.lookAt(v.mid.x, look, v.mid.z)
  cam.setViewOffset(W, H, -f.slide, 0, W, H)
  cam.updateProjectionMatrix()
}

function drawStage(t) {
  let shadows = false

  if (t < S.plate) {                                   // A1 — the castle, as matter
    only(G.castle); wear(G.castle, false); shadows = true
    aimSun(V.castle)
    const k = easeInOut(span(t, 0, S.plate))
    place(V.castle, { az: lerp(-0.52, -0.28, k), dist: lerp(0.70, 0.90, k), high: lerp(V.castle.top * 0.22, V.castle.top * 0.52, k), look: V.castle.top * lerp(0.3, 0.44, k), lift: 0.58 })
  } else if (t < S.villaBook) {                        // A2 — the same castle, reprinted
    only(G.castle); wear(G.castle, true)
    aimSun(V.castle)
    const k = easeOut(span(t, S.plate, S.claim))
    place(V.castle, { az: lerp(-0.28, -0.2, k), dist: lerp(1.0, 1.08, k), high: V.castle.top * lerp(0.52, 0.56, k), look: V.castle.top * 0.44, leftCover: 1100, lift: 0.58 })
  } else if (t < S.collide) {                          // A3 — the villa's plate
    only(G.villa); wear(G.villa, true)
    aimSun(V.villa)
    const k = easeOut(span(t, S.villaBook, S.collide))
    place(V.villa, { az: lerp(0.5, 0.34, k), dist: lerp(1.02, 1.12, k), high: V.villa.top * lerp(0.6, 0.74, k), look: V.villa.top * 0.4, rightCover: 1100, lift: 0.52 })
  } else if (t < S.grow) {                             // B, C, D — paper only
    only(null)
  } else if (t < S.checks) {                           // E — it grows, the camera orbits
    only(G.merged); wear(G.merged, false); shadows = true
    aimSun(V.m)
    const g = span(t, S.grow, S.grow + 7.2)
    const up = g < 0.8 ? easeOut(g / 0.8) * 0.94 : 0.94 + 0.06 * easeOut((g - 0.8) / 0.2)
    growTo(G.merged, lerp(-0.3, V.m.top * 1.02, up))
    const k = easeInOut(span(t, S.grow, S.checks))
    place(V.m, { az: lerp(-0.78, 0.34, k), dist: lerp(0.66, 1.02, k), high: lerp(V.m.top * 0.26, V.m.top * 0.88, k), look: V.m.top * lerp(0.22, 0.6, k), lift: 0.66 })
  } else if (t < S.others) {                           // F — a ghost of it under the tally
    only(G.merged); wear(G.merged, true)
    aimSun(V.m)
    growTo(G.merged, V.m.top * 1.02)
    const k = easeInOut(span(t, S.checks, S.others))
    place(V.m, { az: lerp(0.34, 0.5, k), dist: lerp(1.02, 1.08, k), high: V.m.top * 0.9, look: V.m.top * 0.5, lift: 0.66 })
  } else if (t < S.space) {                            // G — two other books, one dolly
    const second = t >= S.other2
    const g = second ? G.monastery : G.school
    const v = second ? V.monastery : V.school
    if (!g || !v) { only(null) } else {
      only(g); wear(g, false); shadows = true
      aimSun(v)
      const k = span(t, second ? S.other2 : S.others, second ? S.space : S.other2)
      const e = easeInOut(k)
      place(v, { az: lerp(-0.62, 0.1, e), dist: lerp(1.08, 1.0, e), high: v.top * lerp(0.46, 0.62, e), look: v.top * 0.4, leftCover: 760, lift: 0.6 })
    }
  } else if (t < S.limits) {                           // H — the crane up three towers
    const slot = Math.floor((t - S.tower1) / S.towerStep)
    const x = T[Math.min(Math.max(slot, 0), T.length - 1)]
    if (!x || t < S.tower1) { only(null) } else {
      only(x.g); wear(x.g, false); shadows = true
      aimSun(x.v)
      const k = span(t, S.tower1 + slot * S.towerStep, S.tower1 + (slot + 1) * S.towerStep)
      const e = easeInOut(k)
      place(x.v, { az: 0.42 + 0.5 * k, dist: lerp(1.0, 1.12, e), high: lerp(x.v.top * 0.1, x.v.top * 1.0, e), look: x.v.top * lerp(0.18, 0.74, e), leftCover: 700, lift: 0.78 })
    }
  } else if (t < S.end) {                              // I — a still plate behind still words
    only(G.merged); wear(G.merged, true)
    aimSun(V.m)
    growTo(G.merged, V.m.top * 1.02)
    place(V.m, { az: 0.5, dist: 1.08, high: V.m.top * 0.9, look: V.m.top * 0.5, lift: 0.66 })
  } else {                                             // J — the last rise
    only(G.merged); wear(G.merged, false); shadows = true
    aimSun(V.m)
    growTo(G.merged, V.m.top * 1.02)
    const k = easeInOut(span(t, S.end, DUR))
    place(V.m, { az: lerp(0.5, 0.86, k), dist: lerp(1.0, 1.14, k), high: lerp(V.m.top * 0.62, V.m.top * 1.0, k), look: V.m.top * lerp(0.46, 0.62, k), lift: 0.68 })
  }

  ground.visible = shadows
  renderer.shadowMap.enabled = shadows
  renderer.render(scene, cam)
}

// ---------------------------------------------------------------- A: the books
function chapterBooks(t) {
  const c = fx

  // A1 — matter, and the claim
  if (t < S.plate) {
    scrim(c, 0, H - 340, W, 340, 0.55, "bottom")
    say(c, "Castle", 120, 980, { size: 150, font: FRAK, weight: 400, color: '#f6efdd', k: span(t, 0.35, 0.95), rise: 0.6 })
    const k = span(t, 1.8, 2.3)
    if (k > 0) {
      c.save()
      c.globalAlpha = clamp(k * 2.4) * 0.9
      c.fillStyle = INK
      c.fillRect(0, 160, W * easeOut(k), 148)
      c.restore()
      lines(c, ['A building type is not a shape.'], 120, 262, 100,
        { size: 86, font: FRAU, weight: 600, color: PAPER, k: span(t, 2.0, 2.6) })
    }
    return
  }

  // A2 / A3 — the plate holds still; the book prints beside it
  const villa = t >= S.villaBook
  const b = F.books[villa ? 1 : 0]
  const from = villa ? S.villaBook : S.castleBook
  const x = villa ? 880 : 120
  const colW = villa ? 920 : 940

  // the page the type sits on
  const pk = span(t, from, from + 0.3)
  if (pk > 0) {
    c.save()
    c.globalAlpha = 0.97 * clamp(pk * 2)
    c.fillStyle = PAGE_HI
    c.fillRect(villa ? 840 : 0, 0, 1080, H * easeOut(pk))
    c.restore()
  }

  say(c, `${b.rules.length} rules`, x + colW, 170,
    { size: 48, weight: 700, color: INK2, align: 'right', k: span(t, from + 0.3, from + 0.7) })
  say(c, b.title, x, 240, { size: b.size, font: b.font, weight: b.weight, color: b.color, k: span(t, from + 0.1, from + 0.5), rise: 0.6 })
  hair(c, x, x + colW, 276, span(t, from + 0.2, from + 0.8), b.color, 3)

  const n = villa ? 3 : 4
  const gap = villa ? 0.85 : 0.9
  b.rules.slice(0, n).forEach((d, i) => {
    const at = from + 0.6 + i * gap
    const k = span(t, at, at + 0.34)
    const y = 330 + i * 146
    chip(c, x, y - 22, b.color, k, 18)
    block(c, pretty(d.rule), x + 36, y, colW - 36, { size: 52, weight: 600, color: INK, max: 1, k })
    block(c, pretty(d.sides?.[0]?.[2] || ""), x + 36, y + 50, colW - 36,
      { size: 44, weight: 500, color: INK2, max: 2, step: 50, k: clamp((k - 0.25) * 1.8) })
  })
  if (b.rules.length > n) {
    say(c, `and ${b.rules.length - n} more, each with its reason`, x + 36, 330 + n * 146,
      { size: 46, weight: 500, color: FAINT, k: span(t, from + 0.6 + n * gap, from + 1.1 + n * gap) })
  }

  // A3 — the pages dim and the claim is all that is left
  if (t >= S.claim) {
    // the page goes fully blank first, so the claim never prints over the rules
    veil(c, easeOut(span(t, S.claim, S.claim + 0.36)))
    lines(c, wrap(c, 'It is a book of rules, with reasons.', 1680, 104, FRAU, 600), 120, 480, 116,
      { size: 104, font: FRAU, weight: 600, color: INK, k: span(t, S.claim + 0.34, S.claim + 0.88) })
    say(c, 'Every rule says what it wants, and why it wants it.', 120, 690,
      { size: 52, weight: 500, color: INK2, k: span(t, S.claim + 0.64, S.claim + 1.14) })
  }
}

// ---------------------------------------------------------------- B: collision
function chapterCollide(t) {
  const c = fx
  const s = t - S.collide
  const k = easeInOut(span(s, 0.5, 2.6))

  say(c, 'Merge the books, not the buildings.', 120, 220,
    { size: 92, font: FRAU, weight: 600, color: INK, k: span(s, 0.0, 0.5) })
  hair(c, 120, 1800, 266, span(s, 0.2, 0.9), INK, 3)

  const shown = F.shared.slice(0, 6)
  const yOf = i => 356 + i * 82

  // Each book's name for a shared rule slides in from its own side and lands on one line.
  shown.forEach((name, i) => {
    const kk = clamp((k - i * 0.055) * 1.5)
    const e = easeOut(kk)
    const mid = 960
    const ax = lerp(-520, mid - 24, e)
    const cx = lerp(W + 520, mid + 24, e)
    // the two arrivals are gone before the merged one prints, so no frame has all three
    const fade = clamp(kk * 2) * (1 - clamp((kk - 0.62) * 3.85))
    say(c, pretty(name), ax, yOf(i), { size: 52, weight: 600, color: CASTLE, align: 'right', k: kk > 0.02 ? 1 : 0, alpha: fade, rise: 0 })
    say(c, pretty(name), cx, yOf(i), { size: 52, weight: 600, color: VILLA, align: 'left', k: kk > 0.02 ? 1 : 0, alpha: fade, rise: 0 })
    const lk = clamp((kk - 0.88) * 8.4)
    if (lk > 0) say(c, pretty(name), mid, yOf(i), { size: 52, weight: 700, color: INK, align: 'center', k: lk, rise: 0.3 })
  })
  if (F.shared.length > shown.length) {
    say(c, `and ${F.shared.length - shown.length} more rules that both books have an opinion on`, 960, 826,
      { size: 46, weight: 500, color: FAINT, align: 'center', k: span(s, 2.6, 3.1) })
  }
  say(c, 'castle', 936, 300, { size: 44, weight: 700, color: CASTLE, align: 'right', k: span(s, 0.4, 0.9), track: '4px' })
  say(c, 'modern villa', 984, 300, { size: 44, weight: 700, color: VILLA, k: span(s, 0.5, 1.0), track: '4px' })
  say(c, `${F.onlyA.length} rules only the castle has`, 120, 300,
    { size: 44, weight: 500, color: FAINT, k: span(s, 2.4, 2.9) })
  say(c, `${F.onlyC.length} only the villa`, 1800, 300,
    { size: 44, weight: 500, color: FAINT, align: 'right', k: span(s, 2.6, 3.1) })

  const dk = span(s, 3.6, 4.2)
  if (dk > 0) {
    c.save()
    c.fillStyle = INK
    c.fillRect(0, 876, W * easeOut(dk), H - 876)
    c.restore()
    say(c, `${F.decisions} decisions`, 120, 972, { size: 86, weight: 700, color: PAPER, k: span(s, 3.8, 4.3) })
    block(c, pretty(F.counted), 740, 948, 1060, { size: 46, weight: 500, color: '#cdc3ab', max: 2, step: 56, k: span(s, 4.1, 4.7) })
  }
}

// ---------------------------------------------------------------- C: five ways
const AX0 = 160, AX1 = 1760, AXY = 772
const BAR_A = 660, BAR_C = 716, BAR_H = 38

function scaleOf(b) {
  const all = [...b.aR, ...b.cR, b.value].filter(Number.isFinite)
  let hi = Math.max(...all, 0.001)
  if (b.unit === '%') hi = 100
  else if (b.unit === '') hi = Math.max(Math.ceil(hi) + 1, 4)
  else hi = Math.max(1, Math.ceil(hi * 1.18))
  return { hi, px: v => AX0 + clamp(v / hi, 0, 1.12) * (AX1 - AX0) }
}

function drawBar(c, sc, range, y, color, k, o = {}) {
  if (k <= 0 || !range || !range.length) return
  const a = sc.px(range[0]), b2 = sc.px(range.length > 1 ? range[1] : range[0])
  const w = Math.max(12, b2 - a)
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
    for (let i = -BAR_H; i < ww + BAR_H; i += 10) {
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
  hair(c, AX0, AX1, AXY, k, INK, 3)
  if (k < 0.5) return
  const kk = clamp((k - 0.5) * 2)
  c.save()
  c.globalAlpha = kk
  c.strokeStyle = INK2
  c.lineWidth = 2
  for (let i = 0; i <= 10; i++) {
    const x = AX0 + ((AX1 - AX0) * i) / 10
    c.beginPath(); c.moveTo(x, AXY); c.lineTo(x, AXY + (i % 2 ? 9 : 17)); c.stroke()
  }
  c.restore()
  say(c, fmt(0, unit), AX0, AXY + 48, { size: 44, weight: 500, color: INK2, k: kk })
  say(c, fmt(sc.hi, unit), AX1, AXY + 48, { size: 44, weight: 500, color: INK2, align: 'right', k: kk })
}

function drawPin(c, sc, v, k, color, label) {
  if (k <= 0 || !Number.isFinite(v)) return
  const x = sc.px(v)
  const drop = (1 - settle(clamp(k * 1.3))) * 150
  c.save()
  c.globalAlpha = clamp(k * 4)
  c.strokeStyle = color
  c.lineWidth = 5
  c.beginPath(); c.moveTo(x, 614 - drop); c.lineTo(x, 756 - drop); c.stroke()
  c.fillStyle = color
  c.beginPath()
  c.moveTo(x, 770 - drop); c.lineTo(x - 16, 742 - drop); c.lineTo(x + 16, 742 - drop)
  c.closePath(); c.fill()
  c.restore()
  const right = x > W - 420
  say(c, label, right ? x - 20 : x + 20, 606 - drop * 0.25,
    { size: 72, weight: 700, color, align: right ? 'right' : 'left', k: clamp((k - 0.2) * 2.4) })
}

function voiceOf(c, who, x, w, y, k, fallback) {
  if (!who.name) {
    if (fallback) block(c, fallback, x + 30, y + 58, w - 30, { size: 46, weight: 500, color: FAINT, max: 3, k })
    return
  }
  c.save()
  c.globalAlpha = clamp(k * 3)
  c.fillStyle = who.color
  c.fillRect(x, y - 40, 8, 52)
  c.restore()
  say(c, who.name, x + 30, y, { size: 48, weight: 700, color: who.color, k, track: '1px' })
  if (who.what) say(c, pretty(who.what), x + w, y, { size: 62, weight: 700, color: who.color, align: 'right', k: clamp((k - 0.1) * 1.6) })
  block(c, pretty(who.why), x + 30, y + 58, w - 40, { size: 46, weight: 500, color: INK2, max: 2, k: clamp((k - 0.2) * 1.6) })
}

function drawWay(c, b, t, i) {
  const s = t - b.at
  const isLaw = !!(b.law && b.law.at)
  const lawAt = b.at + 4.2
  const lawNow = isLaw && t >= lawAt
  const kind = lawNow ? 'law' : b.v.kind
  const color = KIND_COLOR[kind] || INK

  chip(c, 120, 112, color, span(s, 0, 0.18), 34)
  say(c, String(kind).toUpperCase(), 176, 142, { size: 48, weight: 700, color, k: span(s, 0, 0.18), track: '6px' })
  say(c, `way ${i + 1} of 5${b.v.at ? ` \u00b7 decision ${b.v.at} of ${F.decisions}` : ''}`, 1800, 142,
    { size: 44, weight: 500, color: FAINT, align: 'right', k: span(s, 0.1, 0.35) })
  lines(c, wrap(c, pretty(b.v.rule), 1500, 82, FRAU, 600), 120, 252, 92,
    { size: 82, font: FRAU, weight: 600, color: lawNow ? PAPER : INK, k: span(s, 0.06, 0.46) })

  voiceOf(c, b.A, 120, 800, 418, span(s, 0.24, 0.62))
  voiceOf(c, b.C, 1010, 790, 418, span(s, 0.42, 0.8), b.only)

  const sc = scaleOf(b)
  drawAxis(c, sc, b.unit, span(s, 0.34, 0.76))

  const m0 = isLaw ? 0.9 : 0.78
  const m1 = isLaw ? 2.3 : 2.6
  const mech = span(s, m0, m1)

  let aDx = 0, cDx = 0, cDy = 0, cAlpha = 1
  let pinK = span(s, m1, m1 + 0.36)
  let pinV = b.value
  let pinColor = KIND_COLOR[b.v.kind] || INK
  let pinLabel = fmt(b.value, b.unit)
  let overlap = null

  if (b.v.kind === 'agree' && b.aR.length > 1 && b.cR.length > 1) {
    const lo = Math.max(b.aR[0], b.cR[0]), hi = Math.min(b.aR[1], b.cR[1])
    if (hi > lo) overlap = [lo, hi]
  }

  if (b.v.kind === 'move') {
    const push = Math.sin(clamp(mech * 2.2) * Math.PI) * 18
    aDx = push
    cDx = -push * 1.4
    const fly = span(s, m0 + 0.4, m1 + 0.3)
    cDy = easeIn(fly) * 420
    cAlpha = 1 - clamp((fly - 0.6) * 2.4) * 0.4
  }

  if (b.v.kind === 'meet') {
    const mm = easeInOut(mech)
    const nearA = Math.min(...b.aR), nearC = Math.max(...b.cR)
    if (Number.isFinite(b.value) && Number.isFinite(nearA) && Number.isFinite(nearC)) {
      aDx = (sc.px(b.value) - sc.px(nearA)) * mm
      cDx = (sc.px(b.value) - sc.px(nearC)) * mm
    }
  }

  drawBar(c, sc, b.aR, BAR_A, CASTLE, span(s, 0.44, 0.86), { hatch: true, dx: aDx })
  drawBar(c, sc, b.cR, BAR_C, VILLA, span(s, 0.56, 0.98), { dx: cDx, dy: cDy, alpha: cAlpha })

  if (overlap) {
    const k = easeOut(mech)
    if (k > 0) {
      c.save()
      c.globalAlpha = 0.95 * k
      c.fillStyle = KIND_COLOR.agree
      const x = sc.px(overlap[0])
      c.fillRect(x, BAR_A + BAR_H / 2 - 1, (sc.px(overlap[1]) - x) * k, BAR_C - BAR_A - BAR_H + 2)
      c.restore()
    }
  }

  // one note slot, in the colour of whatever happened on the line above it
  if (overlap) {
    say(c, 'both ranges can be true at once', 120, 880,
      { size: 48, weight: 700, color: KIND_COLOR.agree, k: span(s, m0 + 0.25, m1) })
  } else if (b.v.kind === 'move' && b.goes) {
    block(c, `it leaves this rule and takes \u201c${pretty(b.goes)}\u201d`, 120, 880, 1680,
      { size: 48, weight: 700, color: VILLA, max: 1, k: span(s, m0 + 0.5, m1 + 0.1) })
  } else if (b.v.kind === 'add') {
    say(c, 'nothing contradicts it, so it is built', 120, 880,
      { size: 48, weight: 700, color: KIND_COLOR.add, k: span(s, m0 + 0.3, m1) })
  }

  // The code has the last word: a band of ink falls and drags the value back.
  if (isLaw) {
    if (lawNow) {
      const lk = span(t, lawAt, lawAt + 0.34)
      c.save()
      c.fillStyle = INK
      c.fillRect(0, 0, W, 540 * easeOut(lk))
      c.restore()
      chip(c, 120, 112, GOLD, lk, 34)
      say(c, 'LAW', 176, 142, { size: 48, weight: 700, color: GOLD, k: lk, track: '6px' })
      lines(c, wrap(c, pretty(b.v.rule), 1500, 82, FRAU, 600), 120, 252, 92,
        { size: 82, font: FRAU, weight: 600, color: PAPER, k: 1 })
      const law = sideOf(b.law, 'code|building')
      say(c, pretty(law[0] || "Building code"), 120, 404, { size: 48, weight: 700, color: GOLD, k: span(t, lawAt + 0.1, lawAt + 0.5) })
      if (law[1]) say(c, pretty(law[1]), 1800, 404, { size: 56, weight: 700, color: GOLD, align: 'right', k: span(t, lawAt + 0.16, lawAt + 0.56) })
      block(c, pretty(law[2]), 120, 466, 1560, { size: 46, weight: 500, color: "#cdc3ab", max: 2, step: 52, k: span(t, lawAt + 0.2, lawAt + 0.66) })
      const got = numsIn(b.law.result)
      if (Number.isFinite(got[1])) {
        const x = sc.px(got[1])
        c.save()
        c.globalAlpha = clamp(1 - span(t, lawAt + 0.6, lawAt + 1.1)) * 0.65
        c.strokeStyle = INK2
        c.lineWidth = 3
        c.beginPath(); c.moveTo(x, 614); c.lineTo(x, 756); c.stroke()
        c.restore()
      }
      pinV = Number.isFinite(got[0]) ? got[0] : pinV
      pinLabel = fmt(pinV, b.unit)
      pinColor = GOLD
      pinK = 1
    } else {
      pinK = span(s, m1, m1 + 0.32)
    }
  }

  drawPin(c, sc, pinV, pinK, pinColor, pinLabel)

  // What came out of it, in the core's own words.
  const from = lawNow ? lawAt + 0.74 : b.at + m1 + 0.14
  const k = span(t, from, from + 0.4)
  const text = pretty(lawNow ? b.law.result : b.v.result)
  if (text) {
    hair(c, 120, 1800, 912, k, INK2, 2)
    block(c, text, 120, 972, 1680, { size: 52, font: FRAU, weight: 600, color: INK, max: 2, step: 58, k: clamp((k - 0.1) * 1.6) })
  }
  if (b.v.built && !isLaw && b.v.kind !== 'move') {
    say(c, `on the finished building: ${pretty(b.v.built)}`, 1800, 880,
      { size: 44, weight: 500, color: FAINT, align: 'right', k: span(t, from + 0.3, from + 0.66) })
  }
}

function chapterWays(t) {
  const c = fx
  // The five panels run on one strip; each cut slides it sideways by one frame.
  let cur = 0
  for (let i = 0; i < B.length; i++) if (t >= WAY_AT(i)) cur = i
  const pos = cur === 0 ? 0 : cur - 1 + easeOut(span(t, WAY_AT(cur), WAY_AT(cur) + 0.52))
  for (let i = Math.max(0, Math.floor(pos)); i <= Math.min(B.length - 1, Math.ceil(pos)); i++) {
    const ox = Math.round((i - pos) * W)
    if (Math.abs(ox) >= W) continue
    c.save()
    c.translate(ox, 0)
    drawWay(c, B[i], clamp(t, B[i].at, B[i].till - 0.001), i)
    c.restore()
  }
}

// ---------------------------------------------------------------- D: rooms
function chapterRooms(t) {
  const c = fx
  const s = t - S.rooms

  say(c, 'Rooms merge by purpose.', 120, 224, { size: 92, font: FRAU, weight: 600, color: INK, k: span(s, 0.1, 0.6) })
  hair(c, 120, 1800, 270, span(s, 0.3, 1.0), INK, 3)
  say(c, 'Two names, one job. One room that answers both books.', 120, 336,
    { size: 50, weight: 500, color: INK2, k: span(s, 0.7, 1.2) })

  if (!F.room) return
  const r = F.room
  const areaOf = str => { const n = numsIn(str); return n.length > 1 ? (n[0] + n[1]) / 2 : n[0] || 100 }
  const a = areaOf(r.A.why), q = areaOf(r.C.why)
  const got = numsIn(r.result)[0] || Math.max(a, q)
  const PX = 24                                  // pixels to the metre
  const sa = Math.sqrt(a) * PX, sv = Math.sqrt(q) * PX, sg = Math.sqrt(got) * PX
  const cy = 672
  const m = easeInOut(span(s, 3.6, 6.4))
  const fuse = span(s, 6.6, 7.4)

  // a scale bar, so the sizes on the page are honest
  const bk = span(s, 3.0, 3.6)
  hair(c, 120, 120 + 10 * PX, 948, bk, INK2, 3)
  say(c, '10 m', 120 + 10 * PX + 20, 960, { size: 44, weight: 500, color: INK2, k: bk })

  if (fuse < 1) {
    const ax = lerp(960 - sa - 90, 960 - sa / 2, m)
    const vx = lerp(960 + 90, 960 - sv / 2, m)
    c.save()
    c.globalAlpha = 1 - fuse
    c.strokeStyle = CASTLE; c.lineWidth = 6
    c.strokeRect(ax, cy - sa / 2, sa, sa)
    c.strokeStyle = VILLA; c.lineWidth = 6
    c.strokeRect(vx, cy - sv / 2, sv, sv)
    c.restore()
    if (fuse < 0.5) {
      const al = 1 - fuse * 2
      say(c, pretty(r.A.what), ax, cy - sa / 2 - 62, { size: 48, weight: 700, color: CASTLE, k: span(s, 2.2, 2.8), alpha: al })
      say(c, pretty(r.A.why), ax, cy - sa / 2 - 16, { size: 44, weight: 500, color: CASTLE, k: span(s, 2.5, 3.1), alpha: al })
      say(c, pretty(r.C.what), vx + sv, cy + sv / 2 + 60, { size: 48, weight: 700, color: VILLA, align: 'right', k: span(s, 2.6, 3.2), alpha: al })
      say(c, pretty(r.C.why), vx + sv, cy + sv / 2 + 106, { size: 44, weight: 500, color: VILLA, align: 'right', k: span(s, 2.9, 3.5), alpha: al })
    }
  }
  if (fuse > 0) {
    const e = easeOut(fuse)
    c.save()
    c.globalAlpha = e
    c.fillStyle = 'rgba(107,106,38,0.16)'
    c.fillRect(960 - sg / 2, cy - sg / 2, sg, sg)
    c.strokeStyle = KIND_COLOR['one room']; c.lineWidth = 7
    c.strokeRect(960 - sg / 2, cy - sg / 2, sg, sg)
    c.restore()
    say(c, `${Math.round(got)} m\u00b2`, 960, 884, { size: 86, weight: 700, color: KIND_COLOR['one room'], align: 'center', k: fuse })
  }
  block(c, pretty(r.result), 120, 1030, 1560, { size: 58, font: FRAU, weight: 600, color: INK, max: 1, k: span(s, 7.2, 7.7) })

  // The counterpoint: same purpose, but many rooms stay many.
  const from = S.many - S.rooms
  const mk = span(s, from, from + 0.6)
  if (mk > 0 && F.manyRooms.length) {
    c.save()
    c.globalAlpha = 0.95 * clamp(mk * 2)
    c.fillStyle = PAGE_HI
    c.fillRect(1180, 380, 620, 480)
    c.fillStyle = 'rgba(21,21,15,0.12)'
    c.fillRect(1180, 380, 620, 3)
    c.restore()
    say(c, 'and what stays many', 1220, 450, { size: 48, weight: 700, color: INK, k: mk })
    F.manyRooms.slice(0, 3).forEach((d, i) => {
      const k = span(s, from + 0.5 + i * 0.4, from + 0.9 + i * 0.4)
      block(c, pretty(d.rule), 1220, 536 + i * 92, 540, { size: 46, weight: 600, color: INK2, max: 1, k })
      block(c, pretty(d.result), 1220, 582 + i * 92, 540, { size: 44, weight: 500, color: FAINT, max: 1, k: clamp((k - 0.2) * 1.6) })
    })
    say(c, `${F.rooms} rooms in the end`, 1220, 822,
      { size: 46, weight: 700, color: INK, k: span(s, from + 1.8, from + 2.3) })
  }
}

// ---------------------------------------------------------------- E: it builds
function chapterGrow(t) {
  const c = fx
  const s = t - S.grow

  if (s < 0.5) {
    // the paper lifts off the sky, fast: a longer hold was a blank hole
    c.save()
    c.globalAlpha = 1 - easeInOut(span(s, 0, 0.42))
    c.fillStyle = PAPER
    c.fillRect(0, 0, W, H)
    c.restore()
  }

  scrim(c, 0, 90, W, 400, 0.52 * clamp(span(s, 0.7, 1.3) * 2))
  lines(c, wrap(c, 'Then it builds, from the merged rules only.', 1400, 82, FRAU, 600), 120, 214, 94,
    { size: 82, font: FRAU, weight: 600, color: '#f8f2e3', k: span(s, 0.8, 1.4) })
  say(c, 'Nothing is copied from either building.', 120, 400,
    { size: 50, weight: 500, color: '#e6ddc7', k: span(s, 1.6, 2.1) })

  // the facts, on a band of paper at the foot of the frame
  const fk = span(s, 4.2, 4.9)
  if (fk > 0) {
    c.save()
    c.globalAlpha = 0.95 * clamp(fk * 2)
    const g = c.createLinearGradient(0, 818, 0, 880)
    g.addColorStop(0, 'rgba(239,231,214,0)')
    g.addColorStop(1, 'rgba(239,231,214,1)')
    c.fillStyle = g
    c.fillRect(0, 818, W, 64)
    c.fillStyle = PAPER
    c.fillRect(0, 880, W, H - 880)
    c.restore()

    // how the decisions were settled, as one bar of ink
    const bk = span(s, 4.6, 5.3)
    if (bk > 0 && F.byKind.length) {
      const total = F.byKind.reduce((a, x) => a + x[1], 0) || 1
      let bx = 120
      c.save()
      c.globalAlpha = clamp(bk * 2)
      for (const [kind, n] of F.byKind) {
        const w = (1680 * n) / total
        c.fillStyle = KIND_COLOR[kind] || INK
        c.fillRect(bx, 898, Math.max(0, w * easeOut(clamp((bk - 0.1) * 1.4)) - 4), 14)
        bx += w
      }
      c.restore()
    }

    say(c, F.title, 120, 966, { size: 56, font: FRAU, weight: 600, color: INK, k: span(s, 5.0, 5.5) })
    hair(c, 120, 1800, 992, span(s, 5.2, 5.8), INK, 2)

    // value and label pairs, measured and laid out along the band
    const pairs = [
      [String(F.decisions), 'decisions'],
      [String(F.rooms ?? ''), 'rooms'],
      [String(F.area ?? ''), 'of floor'],
      [String(F.height ?? ''), 'high'],
      [num(F.tested), F.failed === 0 ? 'checks, all pass' : `checks, ${F.failed} fail`],
    ].filter(p => p[0] && p[0] !== 'null' && p[0] !== 'undefined')
    let x = 120
    pairs.forEach((p, i) => {
      const k = span(s, 5.6 + i * 0.26, 6.0 + i * 0.26)
      c.font = `700 62px ${ARCH}`
      const w = c.measureText(p[0]).width
      c.font = `500 46px ${ARCH}`
      const wl = c.measureText(p[1]).width
      if (x + w + 16 + wl > 1800) return                   // never run off the edge
      say(c, p[0], x, 1046, { size: 62, weight: 700, color: INK, k })
      say(c, p[1], x + w + 16, 1046, { size: 46, weight: 500, color: '#55503f', k: clamp(k - 0.1) })
      x += w + 16 + wl + 60
    })
  }
}

// ---------------------------------------------------------------- F: the tally
function chapterChecks(t) {
  const c = fx
  const s = t - S.checks
  veil(c, 0.9 * clamp(span(s, 0, 0.35) * 1.6))

  say(c, 'Then it measures what it built.', 120, 226, { size: 92, font: FRAU, weight: 600, color: INK, k: span(s, 0.2, 0.7) })
  hair(c, 120, 1800, 272, span(s, 0.4, 1.1), INK, 3)

  say(c, num(F.tested), 120, 430, { size: 168, weight: 700, color: INK, k: span(s, 0.7, 1.2) })
  c.font = `700 168px ${ARCH}`
  const nx = 120 + c.measureText(num(F.tested)).width + 28
  say(c, 'rule checks', nx, 390, { size: 60, weight: 700, color: INK, k: span(s, 0.95, 1.4) })
  say(c, F.failed === 0 ? 'all of them pass' : `${F.failed} of them fail`, nx, 452,
    { size: 52, weight: 500, color: F.failed === 0 ? KIND_COLOR.agree : CASTLE, k: span(s, 1.1, 1.6) })

  // one cell per check, grouped by the topic the rule belongs to
  const CELL = 16, GAP = 6, STEP = CELL + GAP, ROW = 30, MAXROW = 5
  const x0 = 120, y0 = 516, perRow = Math.floor(1680 / STEP)
  let col = 0, row = 0, done = 0
  const step = () => { col++; if (col >= perRow) { col = 0; row++ } }
  F.topics.forEach(topic => {
    if (col > 0 && col + Math.min(topic.tested, perRow) > perRow) { col = 0; row++ }
    for (let i = 0; i < topic.tested; i++) {
      const at = 1.3 + (done / Math.max(1, F.tested)) * 3.6
      done++
      const k = span(s, at, at + 0.26)
      if (k <= 0 || row > MAXROW) { step(); continue }
      const x = x0 + col * STEP, y = y0 + row * ROW
      c.save()
      c.globalAlpha = clamp(k * 2)
      c.fillStyle = topic.failed > 0 && i >= topic.tested - topic.failed ? CASTLE : KIND_COLOR.agree
      const e = easeOut(k)
      c.fillRect(x, y + (1 - e) * 5, CELL, CELL * e)
      c.restore()
      step()
    }
    col += 2
    if (col >= perRow) { col = 0; row++ }
  })

  // the topics, named, with their counts
  const legendY = Math.min(y0 + (Math.min(row, MAXROW) + 1) * ROW + 58, 740)
  F.topics.slice(0, 8).forEach((topic, i) => {
    const k = span(s, 4.0 + i * 0.18, 4.4 + i * 0.18)
    const x = 120 + (i % 4) * 420
    const y = legendY + Math.floor(i / 4) * 66
    chip(c, x, y - 26, topic.failed > 0 ? CASTLE : KIND_COLOR.agree, k, 16)
    say(c, `${topic.name}`, x + 28, y, { size: 46, weight: 600, color: INK, k })
    say(c, `${topic.tested}`, x + 380, y, { size: 46, weight: 700, color: INK2, align: 'right', k: clamp(k - 0.1) })
  })

  // three of the rules, in their own words, with the source
  const named = F.named
  if (named.length) {
    const first = 5.4, last = 10.7
    const slot = clamp(Math.floor(span(s, first, last) * named.length), 0, named.length - 1)
    const at = first + slot * ((last - first) / named.length)
    const r = named[slot]
    const k = span(s, at, at + 0.4)
    const yy = Math.min(968, legendY + 170)
    hair(c, 120, 1800, yy - 62, k, INK2, 2)
    block(c, r.def.text, 120, yy, 1240, { size: 52, weight: 600, color: INK, max: 1, k })
    say(c, `${r.tested} measured, ${r.failed === 0 ? 'none fail' : `${r.failed} fail`}`, 1800, yy,
      { size: 48, weight: 700, color: r.failed === 0 ? KIND_COLOR.agree : CASTLE, align: 'right', k: clamp(k - 0.1) })
    say(c, r.def.source, 120, yy + 56, { size: 44, weight: 500, color: FAINT, k: clamp(k - 0.15) })
  }
}

// ---------------------------------------------------------------- G: other books
function chapterOthers(t) {
  const c = fx
  const second = t >= S.other2
  const g = second ? G.monastery : G.school
  const from = second ? S.other2 : S.others
  const s = t - from
  const f = factsOf(g)

  if (t - S.others < 1.0) {
    c.save()
    c.globalAlpha = 1 - easeInOut(span(t - S.others, 0, 0.9))
    c.fillStyle = PAPER
    c.fillRect(0, 0, W, H)
    c.restore()
  }

  // the column of paper the words stand on
  const k0 = span(s, 0, 0.4)
  c.save()
  c.globalAlpha = 0.95 * clamp(k0 * 2.5)
  c.fillStyle = PAPER
  c.fillRect(0, 0, 760 * easeOut(k0), H)
  c.restore()

  if (!g) {
    say(c, 'Any two books merge the same way.', 120, 220, { size: 72, font: FRAU, weight: 600, color: INK, k: k0 })
    return
  }

  // the chapter's own line, on a band of ink that leaves again
  if (t < S.others + 1.9) {
    const u = t - S.others
    const bk = span(u, 0.3, 0.75) * (1 - span(u, 1.5, 1.9))
    if (bk > 0) {
      c.save()
      c.globalAlpha = clamp(bk * 2.2)
      c.fillStyle = INK
      c.fillRect(0, 846, W * easeOut(span(u, 0.3, 0.75)), 190)
      c.restore()
      say(c, 'Any two books merge the same way.', 120, 962,
        { size: 82, font: FRAU, weight: 600, color: PAPER, k: span(u, 0.45, 1.0), alpha: clamp(bk * 2.2) })
    }
  }

  say(c, `${second ? 'two' : 'one'} of many`, 120, 200, { size: 44, weight: 500, color: FAINT, k: span(s, 0.2, 0.5), track: '4px' })
  block(c, pretty(f('Merged from') || ''), 120, 288, 560, { size: 62, font: FRAU, weight: 600, color: INK, max: 2, step: 72, k: span(s, 0.3, 0.8) })
  hair(c, 120, 680, 404, span(s, 0.5, 1.1), INK, 3)

  const rows = [
    ['Rooms', f('Rooms')],
    ['Height', f('Height')],
    ['Floor area', pretty(f('Net floor area') || '')],
  ].filter(r => r[1])
  rows.forEach((r, i) => {
    const k = span(s, 0.8 + i * 0.22, 1.2 + i * 0.22)
    say(c, r[0], 120, 470 + i * 64, { size: 44, weight: 500, color: INK2, k })
    say(c, String(r[1]), 680, 470 + i * 64, { size: 46, weight: 700, color: INK, align: 'right', k: clamp(k - 0.1) })
  })

  block(c, pretty(f('Rules merged') || ''), 120, 712, 560, { size: 44, weight: 500, color: INK2, max: 4, step: 54, k: span(s, 2.0, 2.6) })

  // one verdict out of this design, in full
  const list = (g.userData.model.merged || [])
  const pick = list.find(d => d.kind === 'move') || list.find(d => d.kind === 'meet') || list.find(d => d.kind === 'one room') || list[0]
  if (pick) {
    const k = span(s, 3.0, 3.6)
    c.save()
    c.globalAlpha = 0.95 * clamp(k * 2)
    c.fillStyle = PAPER
    c.fillRect(800, 806, 1000, 214)
    c.restore()
    chip(c, 836, 846, KIND_COLOR[pick.kind] || INK, k, 26)
    say(c, String(pick.kind).toUpperCase(), 878, 870, { size: 44, weight: 700, color: KIND_COLOR[pick.kind] || INK, k, track: '5px' })
    block(c, pretty(pick.rule), 836, 936, 920, { size: 54, font: FRAU, weight: 600, color: INK, max: 1, k: clamp(k - 0.1) })
    block(c, pretty(split(pick.result)[1] || split(pick.result)[0]), 836, 992, 920,
      { size: 44, weight: 500, color: INK2, max: 1, k: span(s, 3.5, 4.1) })
  }
}

// ---------------------------------------------------------------- H: in space
function chapterSpace(t) {
  const c = fx
  const s = t - S.space

  // the title card, which lifts off the first tower
  if (s < 2.1) {
    const out = span(s, 1.5, 2.05)
    veil(c, 0.94 * clamp(span(s, 0, 0.4) * 2) * (1 - out))
    const al = 1 - out
    lines(c, wrap(c, 'Rules can also merge in space.', 1600, 100, FRAU, 600), 120, 476, 112,
      { size: 100, font: FRAU, weight: 600, color: INK, k: span(s, 0.2, 0.8), alpha: al })
    block(c, 'Instead of settling a clash, each book keeps its own rule in its own place.', 120, 600, 1500,
      { size: 54, weight: 500, color: INK2, max: 2, step: 66, k: span(s, 0.9, 1.5), alpha: al })
    if (s < 1.5) return
  }
  scrim(c, 700, 120, W - 700, 640, 0.78 * clamp(span(t - S.tower1, 0, 0.6) * 2))   // gold on a pale sky needs more ink than this had

  const slot = Math.max(0, Math.floor((t - S.tower1) / S.towerStep))
  const x = T[Math.min(slot, T.length - 1)]
  const u = t - (S.tower1 + slot * S.towerStep)

  // the column of paper
  const k0 = span(t - S.tower1, 0, 0.5)
  c.save()
  c.globalAlpha = 0.95 * clamp(k0 * 2.5)
  c.fillStyle = PAPER
  c.fillRect(0, 0, 700 * easeOut(k0), H)
  c.restore()

  // the seven ways, by the names the core gives them, with this one marked
  F.ways.forEach((w, j) => {
    const here = !!x && w.id === x.want
    const k = span(t - S.tower1, 0.3 + j * 0.1, 0.7 + j * 0.1)
    const y = 322 + j * 88
    chip(c, 120, y - 30, here ? GOLD : '#d9d0bb', k, here ? 24 : 10)
    block(c, w.id, 164, y, 480, { size: here ? 56 : 48, weight: here ? 700 : 500, color: here ? INK : FAINT, max: 1, k })
  })
  say(c, 'seven ways', 120, 214, { size: 44, weight: 500, color: FAINT, k: span(t - S.tower1, 0.2, 0.6), track: '4px' })
  hair(c, 120, 660, 250, span(t - S.tower1, 0.3, 0.9), INK, 3)

  if (!x) {
    // The towers are new in the core. If they would not build, say only what is true.
    block(c, 'The same seven ways work on the books of works of art, in the engine\u2019s newest part.',
      760, 520, 1040, { size: 54, weight: 500, color: '#eee6d2', max: 3, step: 66, k: span(t - S.tower1, 0.4, 1.0) })
    return
  }

  if (x.height) {
    hair(c, 120, 660, 930, span(u, 1.0, 1.6), INK2, 2)
    say(c, `${x.height} high`, 120, 992, { size: 50, weight: 700, color: INK, k: span(u, 1.2, 1.8) })
  }

  // what this tower is
  block(c, pretty(x.from), 760, 230, 1040, { size: 66, font: FRAU, weight: 600, color: '#f7f1e2', max: 2, step: 78, k: span(u, 0.2, 0.7) })
  block(c, pretty(x.how), 760, 382, 1040, { size: 52, weight: 700, color: GOLD, max: 2, step: 60, k: span(u, 0.6, 1.1) })
  if (x.kept) {
    const k = span(u, 1.8, 2.4)
    block(c, pretty(x.kept.rule), 760, 522, 1040, { size: 46, weight: 600, color: '#e8e0cb', max: 1, k })
    block(c, pretty(x.kept.result), 760, 574, 1040, { size: 44, weight: 500, color: '#d6cdb6', max: 2, step: 52, k: clamp(k - 0.15) })
  }
  const ck = span(u, 2.8, 3.4)
  if (ck > 0) {
    c.save()
    c.globalAlpha = 0.88 * clamp(ck * 2)
    c.fillStyle = 'rgba(21,21,15,0.82)'
    c.fillRect(700, 950, W - 700, 130)
    c.restore()
    block(c, pretty(x.counted), 760, 996, 1040, { size: 44, weight: 500, color: "#e3dac4", max: 2, step: 50, k: ck })
  }
}

// ---------------------------------------------------------------- I: the limits
function chapterLimits(t) {
  const c = fx
  const s = t - S.limits
  veil(c, 0.9 * clamp(span(s, 0, 0.45) * 1.6))

  say(c, 'What it does not do.', 120, 240, { size: 92, font: FRAU, weight: 600, color: INK, k: span(s, 0.2, 0.7) })
  hair(c, 120, 1800, 286, span(s, 0.4, 1.0), INK, 3)

  const says = [
    ['It is a design study, not a permit check.',
      'A real review is done by people, against the code of the place it would be built in.'],
    ['There is no structural calculation.',
      'Nothing here says that a wall of this thickness stands up.'],
    ['It only checks what it can measure.',
      F.conventions > 0
        ? `${num(F.tested)} checks on this building, and ${num(F.conventions)} of them are this engine\u2019s own habit, with no authority behind them.`
        : `${num(F.tested)} checks on this building. Whatever is not on that list was not checked at all.`],
  ]
  says.forEach((line, i) => {
    const at = 1.2 + i * 2.7
    const k = span(s, at, at + 0.55)
    chip(c, 120, 354 + i * 196, INK, k, 22)
    block(c, line[0], 176, 390 + i * 196, 1600, { size: 62, font: FRAU, weight: 600, color: INK, max: 1, k })
    block(c, line[1], 176, 452 + i * 196, 1540, { size: 46, weight: 500, color: INK2, max: 2, step: 54, k: clamp((k - 0.25) * 1.8) })
  })

  if (F.sources.length) {
    hair(c, 120, 1800, 972, span(s, 8.2, 8.8), INK2, 2)
    block(c, `Where the checked rules come from: ${F.sources.join('; ')}`, 120, 1030, 1680,
      { size: 44, weight: 500, color: FAINT, max: 1, k: span(s, 8.4, 9.0) })
  }
}

// ---------------------------------------------------------------- J: the end
function chapterEnd(t) {
  const c = fx
  const s = t - S.end
  if (s < 0.9) {
    c.save()
    c.globalAlpha = 1 - easeInOut(span(s, 0, 0.8))
    c.fillStyle = PAPER
    c.fillRect(0, 0, W, H)
    c.restore()
  }
  scrim(c, 0, 110, W, 320, 0.52 * clamp(span(s, 0.8, 1.4) * 2))
  lines(c, wrap(c, 'Merge the rules, not the buildings.', 1500, 104, FRAU, 600), 120, 258, 116,
    { size: 104, font: FRAU, weight: 600, color: '#f8f2e3', k: span(s, 0.9, 1.5) })

  const k = span(s, 2.6, 3.0)
  if (k > 0) {
    c.save()
    c.globalAlpha = clamp(k * 2.5)
    c.fillStyle = 'rgba(21,21,15,0.84)'
    c.fillRect(0, 880, W, 200)
    c.restore()
    say(c, 'Vitruvian. Free and open source.', 120, 964, { size: 64, weight: 700, color: PAPER, k: span(s, 2.7, 3.2) })
    say(c, 'leif-rydenfalk.github.io/vitruvian', 120, 1030, { size: 50, font: GROT, weight: 500, color: '#dccfa0', k: span(s, 2.9, 3.4) })
    say(c, F.title, 1800, 964, { size: 48, font: FRAU, weight: 600, color: '#e3dac4', align: 'right', k: span(s, 3.1, 3.6) })
  }
}

// ---------------------------------------------------------------- draw
function drawFx(t) {
  const c = fx
  c.setTransform(1, 0, 0, 1, 0, 0)
  c.clearRect(0, 0, W, H)
  c.letterSpacing = '0px'

  if (t < S.collide) chapterBooks(t)
  else if (t < S.ways) chapterCollide(t)
  else if (t < S.rooms) chapterWays(t)
  else if (t < S.grow) chapterRooms(t)
  else if (t < S.checks) chapterGrow(t)
  else if (t < S.others) chapterChecks(t)
  else if (t < S.space) chapterOthers(t)
  else if (t < S.limits) chapterSpace(t)
  else if (t < S.end) chapterLimits(t)
  else chapterEnd(t)

  c.save()
  const g = c.createRadialGradient(960, 540, 760, 960, 540, 1320)
  g.addColorStop(0, 'rgba(0,0,0,0)')
  g.addColorStop(1, 'rgba(18,18,12,0.16)')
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
