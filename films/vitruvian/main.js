// vitruvian — rules become a building. A web loop: 1600 x 900, 14 s, muted.
//
// The hand never stops drawing. The film opens part way through the core's own
// plan of the ground floor, with three of the design's decisions beside it:
// what the castle's book asked, what the villa's book asked, and the one value
// they settled on. The drawing finishes, the camera comes down off the table,
// and the walls rise out of the plan, storey by storey, until the building
// stands at dusk with its lights on. A section sweeps down through it and the
// engine's own count of the merge is read off. The same rules then give four
// other buildings in match cuts, and the table comes back with the drawing
// beginning again, exactly where the first frame found it.
//
// Every word and figure comes out of the core. Nothing is invented.

import * as THREE from 'three'
import '@fontsource/michroma'
import '@fontsource-variable/geist'
import '@fontsource-variable/jetbrains-mono'
import { building, growTo, open } from '../lib/engine.js'
import {
  AMBER, GROUND, INK, INK2, LINE, MONO, TEXT,
  clamp, dim, duskEnvironment, duskLights, easeIn, easeInOut, easeOut, figureOf, fitOf,
  lerp, loadFonts, nightfall, orbit, planOf, planRibbons, pretty, say, settle, span,
} from '../lib/look.js'

const W = 1600, H = 900, FPS = 30, DUR = 14

// ---------------------------------------------------------------- the clock
const S = {
  rules: 0.25,    // the three decisions come up beside the drawing
  drawn: 2.60,    // the plan is finished
  clear: 3.70,    // the decisions clear
  tip: 4.80,      // the camera comes down off the table
  rise: 5.70,     // the walls rise out of the drawing
  scan: 8.10,     // a section sweeps down through the building
  counts: 8.70,   // the engine's own count of the merge
  cuts: 10.10,    // the same rules, four other buildings
  back: 13.10,    // the table, and the drawing beginning again
  out: 14.00,
}
const DRAW = (DUR - S.back) + S.drawn   // how long the hand takes over the plan
const CUTS = [
  { key: 'tower', spec: { kind: 'tower', seed: 7 }, turn: -0.5, pitch: 0.24, dist: 0.62, look: 0.52, fov: 34 },
  { key: 'citadel', spec: { kind: 'dark-citadel', seed: 3 }, turn: -0.2, pitch: 0.22, dist: 0.74, look: 0.46, fov: 30 },
  { key: 'town', spec: { kind: 'art-town', seed: 1 }, turn: 0.3, pitch: 0.15, dist: 0.60, look: 0.34, fov: 40 },
  { key: 'quarter', spec: { kind: 'city-quarter', seed: 1, moves: 'like:utopia-umea' }, turn: -0.84, pitch: 0.20, dist: 0.86, look: 0.36, fov: 40 },
]
const EACH = (S.back - S.cuts) / CUTS.length

// ---------------------------------------------------------------- canvases
const bg = document.getElementById('bg').getContext('2d')
const fx = document.getElementById('fx').getContext('2d')

// ---------------------------------------------------------------- three
const renderer = new THREE.WebGLRenderer({ canvas: document.getElementById('gl'), antialias: true, alpha: true, preserveDrawingBuffer: true })
renderer.setPixelRatio(1)
renderer.setSize(W, H, false)
renderer.setClearColor(0x000000, 0)
renderer.localClippingEnabled = true
renderer.shadowMap.type = THREE.PCFShadowMap
renderer.toneMapping = THREE.ACESFilmicToneMapping
renderer.toneMappingExposure = 0.8
renderer.outputColorSpace = THREE.SRGBColorSpace

const scene = new THREE.Scene()
const cam = new THREE.PerspectiveCamera(30, W / H, 0.5, 40000)
const rig = duskLights(scene)

// The inspector: a section that sweeps down through the building, so that it
// is the building being read and not the frame.
const section = new THREE.Group()
section.visible = false
section.renderOrder = 3
scene.add(section)

// ---------------------------------------------------------------- the build
const MERGED = { kind: 'merged', seed: 3, parts: 'castle*1,villa*1~make*4~light*3' }
let merged, ribbons, plan
const F = {}
const CACHE = new Map()
let FIT, PLAN_D, PLAN_PAN, HERO_PAN

const halfV = ((30 * Math.PI) / 180) / 2
const halfH = Math.atan(Math.tan(halfV) * (W / H))

/** Builds the first time a frame needs it, and never again. */
async function lazy(key, spec) {
  if (CACHE.has(key)) return CACHE.get(key)
  let g = null
  try {
    g = await building(spec, { shadow: false })
    nightfall(g)
    g.visible = false
    scene.add(g)
  } catch (e) { g = null }
  CACHE.set(key, g)
  return g
}

/** Three decisions where both books spoke, with the value they settled on. */
function pickRules(list) {
  const out = []
  const fits = d => d.rule.length <= 28 && figureOf(d.result) && (d.sides || []).length >= 2
  for (const kind of ['meet', 'agree', 'move', 'one room']) {
    for (const d of list) {
      if (out.length >= 3 || d.kind !== kind || !fits(d) || out.some(o => o.rule === d.rule)) continue
      out.push({ rule: pretty(d.rule), fig: figureOf(d.result), sides: d.sides.slice(0, 2).map(s => [pretty(s[0]), pretty(s[1])]) })
      break
    }
  }
  for (const d of list) {
    if (out.length >= 3) break
    if (!fits(d) || out.some(o => o.rule === d.rule)) continue
    out.push({ rule: pretty(d.rule), fig: figureOf(d.result), sides: d.sides.slice(0, 2).map(s => [pretty(s[0]), pretty(s[1])]) })
  }
  return out.slice(0, 3)
}

/** The engine's own line about the merge, split into its counts. */
function mergeCounts(line) {
  return String(line ?? '').split(/,\s*/).map(part => {
    const m = part.match(/^\s*(\d+)\s+(.*)$/)
    return m ? [m[1], m[2]] : null
  }).filter(Boolean)
}

async function boot() {
  await loadFonts()
  scene.environment = duskEnvironment(renderer)

  merged = await building(MERGED)
  nightfall(merged)
  merged.visible = false
  scene.add(merged)
  CACHE.set('merged', merged)
  const model = merged.userData.model

  // The core's own plan of the ground floor, read straight back out of it.
  const core = await open()
  for (const storey of [0, 1, -1]) {
    plan = planOf(core.plan(storey))
    if (plan && plan.segs.length > 8) break
    plan = null
  }

  const fact = n => (model.facts || []).find(f => f[0] === n)?.[1]
  F.rules = pickRules(model.merged || [])
  F.counts = mergeCounts(fact('Rules merged'))
  F.storey = Number((String(fact('Height of a storey') ?? '').match(/-?\d+(?:\.\d+)?/) || [])[0]) || 3.6

  FIT = fitOf(merged, W / H, 30, true)
  F.levels = Math.max(4, Math.round(FIT.top / Math.max(2.4, F.storey)))

  if (plan) {
    ribbons = planRibbons(plan, { y: 0.06 })
    ribbons.mesh.position.set(FIT.mid.x, 0, FIT.mid.z)
    scene.add(ribbons.mesh)
    PLAN_D = Math.max(
      (plan.width / 2 + 1.5) / (Math.tan(halfH) * 0.54),
      (plan.depth / 2 + 1.5) / (Math.tan(halfV) * 0.72),
    )
  } else {
    PLAN_D = FIT.fit * 1.4
  }
  // The drawing sits to the right of the frame, so the two books can be read
  // down the left of it, and the building keeps a little of that room.
  PLAN_PAN = 2 * PLAN_D * Math.tan(halfH) * 0.215
  HERO_PAN = 2 * FIT.fit * Math.tan(halfH) * 0.12

  // The section the inspector sweeps down: the size of the plan itself, so it
  // reads as a cut through this building and not as a sheet over the frame.
  const ax = ((plan ? plan.width : FIT.size.x) / 2) * 1.06 + 1.5
  const az = ((plan ? plan.depth : FIT.size.z) / 2) * 1.06 + 1.5
  const fill = new THREE.Mesh(new THREE.PlaneGeometry(ax * 2, az * 2), new THREE.MeshBasicMaterial({ color: AMBER, transparent: true, opacity: 0.04, side: THREE.DoubleSide, depthWrite: false, toneMapped: false, fog: false }))
  fill.rotation.x = -Math.PI / 2
  section.add(fill)
  const edgeMat = new THREE.MeshBasicMaterial({ color: AMBER, transparent: true, opacity: 0.9, side: THREE.DoubleSide, depthWrite: false, toneMapped: false, fog: false })
  for (const [sx, sz] of [[1, 0], [-1, 0], [0, 1], [0, -1]]) {
    const e = new THREE.Mesh(new THREE.PlaneGeometry(sx ? 0.55 : ax * 2, sx ? az * 2 : 0.55), edgeMat)
    e.rotation.x = -Math.PI / 2
    e.position.set(sx * ax, 0, sz * az)
    section.add(e)
  }
  section.position.set(FIT.mid.x, 0, FIT.mid.z)

  rig.aim(FIT)
  return true
}

// ---------------------------------------------------------------- the table
function drawTable(t) {
  bg.setTransform(1, 0, 0, 1, 0, 0)
  bg.fillStyle = GROUND
  bg.fillRect(0, 0, W, H)
  // The ruling of the table: there while the work is drawn, gone once it stands.
  const k = t >= S.back ? 1 : t < S.tip ? 1 : 1 - span(t, S.tip, S.tip + 0.6)
  if (k <= 0.004) return
  bg.save()
  bg.globalAlpha = k
  bg.strokeStyle = LINE
  bg.lineWidth = 1
  bg.beginPath()
  for (let x = 40; x < W; x += 40) { bg.moveTo(x + 0.5, 0); bg.lineTo(x + 0.5, H) }
  for (let y = 40; y < H; y += 40) { bg.moveTo(0, y + 0.5); bg.lineTo(W, y + 0.5) }
  bg.stroke()
  bg.strokeStyle = '#1e2119'
  bg.beginPath()
  for (let x = 200; x < W; x += 200) { bg.moveTo(x + 0.5, 0); bg.lineTo(x + 0.5, H) }
  for (let y = 200; y < H; y += 200) { bg.moveTo(0, y + 0.5); bg.lineTo(W, y + 0.5) }
  bg.stroke()
  bg.restore()
}

// ---------------------------------------------------------------- the stage
/**
 * How much of the plan the hand has drawn at time t. It only ever goes
 * forwards, and it runs straight over the end of the film into its beginning,
 * which is what makes the loop a loop. The table is never empty: the cut back
 * to it finds a third of the plan already down.
 */
const FROM = 0.34
function revealAt(t) {
  if (t > S.drawn && t < S.back) return 1
  const u = t >= S.back ? t - S.back : t + (DUR - S.back)
  return FROM + (1 - FROM) * Math.pow(clamp(u / DRAW), 0.85)
}

function drawStage(t) {
  for (const g of CACHE.values()) if (g) g.visible = false
  if (ribbons) ribbons.mesh.visible = false
  section.visible = false
  renderer.shadowMap.enabled = false
  renderer.clear()

  // ---- the four other buildings, in match cuts
  if (t >= S.cuts && t < S.back) {
    const i = Math.min(CUTS.length - 1, Math.floor((t - S.cuts) / EACH))
    const c = CUTS[i]
    const g = CACHE.get(c.key)
    if (!g) return
    g.visible = true
    const f = g.userData.fit ??= fitOf(g, W / H, c.fov, true)
    const u = (t - (S.cuts + i * EACH)) / EACH
    const dist = f.fit * c.dist * lerp(1.03, 0.98, u)
    rig.aim(f, dist)
    orbit(cam, f, { turn: c.turn + u * 0.09, pitch: c.pitch, dist, look: c.look, fov: c.fov, aspect: W / H })
    renderer.render(scene, cam)
    return
  }

  // ---- the drawing, and the building that rises out of it
  const k = t >= S.back ? 0 : easeInOut(span(t, S.tip, S.rise))
  const drift = t >= S.back ? 0 : easeInOut(span(t, S.rise, S.cuts))
  if (ribbons) {
    ribbons.draw(revealAt(t) * 1.02, lerp(1, 0.5, k))
    ribbons.mesh.visible = true
  }
  if (t >= S.rise && t < S.back) {
    merged.visible = true
    renderer.shadowMap.enabled = true
    const gk = span(t, S.rise, S.rise + 2.2) * F.levels
    const y = ((Math.floor(gk) + settle(clamp((gk % 1) * 1.7))) / F.levels) * FIT.top * 1.06
    growTo(merged, gk >= F.levels ? FIT.top * 4 : y)
    if (t >= S.scan && t < S.scan + 0.95) {
      section.visible = true
      section.position.y = lerp(FIT.top * 1.04, 0.2, easeInOut(span(t, S.scan, S.scan + 0.85)))
    }
  }

  const dist = lerp(PLAN_D, FIT.fit * 0.80, k) * lerp(1, 0.94, drift)
  rig.aim(FIT, dist)
  orbit(cam, FIT, {
    turn: lerp(-0.40, -0.30, k) + drift * 0.32,
    pitch: lerp(1.50, 0.26, k),
    dist,
    look: lerp(0.01, 0.44, k),
    pan: lerp(PLAN_PAN, HERO_PAN, k),
    fov: 30, aspect: W / H,
  })
  renderer.render(scene, cam)
}

// ---------------------------------------------------------------- the two books
const ROW = 224, ROW0 = 148, COL = 660

function shotTable(c, t) {
  const out = easeIn(span(t, S.clear, S.clear + 0.5))
  const al = 1 - out
  if (al <= 0.004) return
  F.rules.forEach((r, i) => {
    const s = t - (S.rules + i * 0.46)
    if (s <= 0) return
    const y = ROW0 + i * ROW - out * 80
    say(c, r.rule, 150, y, { size: 42, weight: 500, color: INK2, k: clamp(s / 0.30), alpha: al })
    r.sides.forEach((sd, j) => {
      const yy = y + 54 + j * 46
      const k = clamp((s - 0.16 - j * 0.13) / 0.30)
      say(c, sd[0], 150, yy, { size: 40, weight: 400, color: dim(INK2, 0.72), k, alpha: al })
      say(c, sd[1], COL, yy, { size: 40, weight: 400, color: INK, font: MONO, align: 'right', k: clamp(k - 0.12), alpha: al })
    })
    // the line under both books, and the one value they settled on
    const bk = clamp((s - 0.52) / 0.32)
    if (bk > 0) {
      c.save()
      c.globalAlpha = clamp(bk * 2.5) * al
      c.fillStyle = AMBER
      c.fillRect(150, y + 118, (COL - 150) * easeOut(bk), 2.5)
      c.restore()
    }
    say(c, r.fig, COL, y + 176, { size: 64, weight: 500, color: AMBER, font: MONO, align: 'right', k: clamp((s - 0.62) / 0.34), alpha: al, rise: 0.3 })
  })
}

// ---------------------------------------------------------------- the merge
function shotCounts(c, t) {
  const gone = span(t, S.cuts - 0.35, S.cuts)
  // Down the left of the frame, clear of the building, which keeps the right.
  F.counts.forEach(([n, words], i) => {
    const k = clamp((t - (S.counts + i * 0.15)) / 0.3) * (1 - gone)
    if (k <= 0) return
    const y = 448 + i * 68
    say(c, n, 214, y, { size: 54, weight: 500, color: AMBER, font: MONO, align: 'right', k, rise: 0.35 })
    say(c, words, 240, y, { size: 40, weight: 400, color: INK2, k: clamp(k - 0.12) })
  })
}

// ---------------------------------------------------------------- draw
function drawFx(t) {
  const c = fx
  c.setTransform(1, 0, 0, 1, 0, 0)
  c.clearRect(0, 0, W, H)
  c.letterSpacing = '0px'
  c.textBaseline = 'alphabetic'
  if (t < S.tip) shotTable(c, t)
  else if (t >= S.counts && t < S.cuts) shotCounts(c, t)
}

async function seek(t) {
  t = clamp(t, 0, DUR - 1e-4)
  if (t >= S.cuts && t < S.back) {
    const i = Math.min(CUTS.length - 1, Math.floor((t - S.cuts) / EACH))
    await lazy(CUTS[i].key, CUTS[i].spec)
  }
  drawTable(t)
  drawStage(t)
  drawFx(t)
}

window.film = { width: W, height: H, fps: FPS, duration: DUR, poster: 8.0, seek, ready: null }
window.film.ready = boot()
