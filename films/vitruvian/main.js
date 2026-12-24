// vitruvian — rules become a building. A web loop: 1600 x 900, 14 s, muted.
//
// One table, one idea. Three of the design's own decisions arrive as amber
// rules with the figures they settled on. The core's own plan of the ground
// floor then draws itself on the table. The camera tips up off the drawing and
// the walls rise out of it, storey by storey, until the merged building stands
// at dusk with its lights on, still standing on the glowing rules it came from.
// The inspector's line passes over it and the checks are marked. The same rules
// then give four other buildings in match cuts, and the drawing erases itself
// back to the empty table the film started on.
//
// Every word and figure comes out of the core. Nothing is invented.

import * as THREE from 'three'
import '@fontsource/michroma'
import '@fontsource-variable/geist'
import '@fontsource-variable/jetbrains-mono'
import { building, growTo, open } from '../lib/engine.js'
import {
  AMBER, GROUND, INK, INK2, LINE, MONO, TEXT,
  clamp, dim, duskEnvironment, easeIn, easeInOut, easeOut, figureOf, fitOf, hair,
  lerp, loadFonts, orbit, planOf, planRibbons, pretty, say, settle, span, tick,
} from '../lib/look.js'

const W = 1600, H = 900, FPS = 30, DUR = 14

// ---------------------------------------------------------------- the clock
const S = {
  rules: 0.30,   // three decisions arrive as amber rules
  plan: 2.70,    // the core's plan of the ground floor draws itself
  rise: 5.55,    // the camera tips up and the walls rise
  scan: 8.35,    // the inspector's line passes and marks the checks
  cuts: 9.70,    // the same rules, four other buildings
  back: 13.05,   // the drawing erases itself
  out: 14.00,
}
const CUTS = [
  { key: 'tower', spec: { kind: 'tower', seed: 7 } },
  { key: 'citadel', spec: { kind: 'dark-citadel', seed: 3 } },
  { key: 'town', spec: { kind: 'art-town', seed: 1 } },
  { key: 'quarter', spec: { kind: 'city-quarter', seed: 1, moves: 'like:utopia-umea' } },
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
renderer.toneMappingExposure = 0.88
renderer.outputColorSpace = THREE.SRGBColorSpace

const scene = new THREE.Scene()
const cam = new THREE.PerspectiveCamera(30, W / H, 0.5, 40000)

// Dusk: one low warm key, a cool fill off the sky, and a cold rim behind, so
// that a dark building on a dark ground still has three sides to read.
const SUN_AZ = 1.15, SUN_ALT = 0.17
const sunDir = new THREE.Vector3(Math.cos(SUN_AZ) * Math.cos(SUN_ALT), Math.sin(SUN_ALT), Math.sin(SUN_AZ) * Math.cos(SUN_ALT)).normalize()
const sun = new THREE.DirectionalLight(0xffc489, 3.2)
sun.castShadow = true
sun.shadow.mapSize.set(2048, 2048)
sun.shadow.bias = -0.0004
scene.add(sun, sun.target)
const rim = new THREE.DirectionalLight(0x8fa8c6, 1.1)
rim.position.set(-0.6, 0.45, -1).multiplyScalar(1000)
scene.add(rim)
scene.add(new THREE.HemisphereLight(0x2a3a4e, 0x0b0c0a, 0.75))

// ---------------------------------------------------------------- the build
const MERGED = { kind: 'merged', seed: 3, parts: 'castle*1,villa*1~make*4~light*3' }
let merged, ribbons, plan
const F = {}
const CACHE = new Map()
let FIT, PLAN_D

const halfV = ((30 * Math.PI) / 180) / 2
const halfH = Math.atan(Math.tan(halfV) * (W / H))

/** Builds the first time a frame needs it, and never again. */
async function lazy(key, spec) {
  if (CACHE.has(key)) return CACHE.get(key)
  let g = null
  try {
    g = await building(spec, { shadow: false })
    g.visible = false
    scene.add(g)
  } catch (e) { g = null }
  CACHE.set(key, g)
  return g
}

/** Three of the design's own decisions, with the figures they settled on. */
function pickRules(list) {
  const out = []
  const take = d => {
    const fig = figureOf(d.result)
    if (!fig || out.some(o => o.rule === d.rule)) return
    out.push({ rule: pretty(d.rule), fig })
  }
  for (const kind of ['meet', 'law', 'agree', 'add', 'move']) {
    if (out.length >= 3) break
    const d = list.find(x => x.kind === kind && figureOf(x.result))
    if (d) take(d)
  }
  for (const d of list) { if (out.length >= 3) break; take(d) }
  return out.slice(0, 3)
}

async function boot() {
  await loadFonts()
  scene.environment = duskEnvironment(renderer)

  merged = await building(MERGED)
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
  F.title = fact('Merged from') || model.title || ''
  F.rules = pickRules(model.merged || [])
  if (F.rules.length < 3) {
    for (const [name, value] of model.facts || []) {
      if (F.rules.length >= 3) break
      const fig = figureOf(value)
      if (fig && !F.rules.some(r => r.rule === name)) F.rules.push({ rule: pretty(name), fig })
    }
  }
  F.checks = model.checks || []
  F.tested = F.checks.reduce((a, c) => a + c.tested, 0)
  F.failed = F.checks.reduce((a, c) => a + c.failed, 0)
  F.storey = Number((String(fact('Height of a storey') ?? '').match(/-?\d+(?:\.\d+)?/) || [])[0]) || 3.6

  FIT = fitOf(merged, W / H, 30)
  F.levels = Math.max(4, Math.round(FIT.top / Math.max(2.4, F.storey)))

  if (plan) {
    ribbons = planRibbons(plan, { y: 0.06 })
    ribbons.mesh.position.set(FIT.mid.x, 0, FIT.mid.z)
    scene.add(ribbons.mesh)
    PLAN_D = Math.max(
      (plan.width / 2 + 2) / (Math.tan(halfH) * 0.80),
      (plan.depth / 2 + 2) / (Math.tan(halfV) * 0.80),
    )
  } else {
    PLAN_D = FIT.fit * 1.4
  }

  const r = FIT.R * 1.5 + 10
  sun.position.copy(FIT.mid).setY(0).addScaledVector(sunDir, r * 3)
  sun.target.position.copy(FIT.mid).setY(FIT.top * 0.3)
  sun.target.updateMatrixWorld()
  Object.assign(sun.shadow.camera, { left: -r, right: r, top: r, bottom: -r, near: 1, far: r * 7 })
  sun.shadow.camera.updateProjectionMatrix()
  sun.shadow.normalBias = r / 900
  rim.position.copy(FIT.mid).addScaledVector(new THREE.Vector3(-0.72, 0.5, -0.9).normalize(), r * 4)
  rim.target = sun.target
  return true
}

// ---------------------------------------------------------------- the table
function drawTable(t) {
  bg.setTransform(1, 0, 0, 1, 0, 0)
  bg.fillStyle = GROUND
  bg.fillRect(0, 0, W, H)
  // The ruling of the table: there while the work is drawn, gone once it stands.
  const k = t < S.rise ? 1 : t >= S.back ? span(t, S.back, S.back + 0.45) : 1 - span(t, S.rise, S.rise + 0.55)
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
function drawStage(t) {
  for (const g of CACHE.values()) if (g) g.visible = false
  if (ribbons) ribbons.mesh.visible = false
  renderer.shadowMap.enabled = false
  renderer.clear()
  if (t < S.plan) return

  // ---- the four other buildings, in match cuts
  if (t >= S.cuts && t < S.back) {
    const i = Math.min(CUTS.length - 1, Math.floor((t - S.cuts) / EACH))
    const g = CACHE.get(CUTS[i].key)
    if (!g) return
    g.visible = true
    const f = g.userData.fit ??= fitOf(g, W / H, 30)
    const u = (t - (S.cuts + i * EACH)) / EACH
    g.position.y = 0
    orbit(cam, f, {
      turn: -0.34 + u * 0.1 + i * 0.07,
      pitch: lerp(0.40, 0.30, u),
      dist: f.fit * lerp(1.02, 0.97, u),
      look: 0.40, fov: 30, aspect: W / H,
    })
    renderer.render(scene, cam)
    return
  }

  // ---- the drawing, and the building that rises out of it
  const rising = t >= S.rise
  const k = easeInOut(span(t, S.rise, S.rise + 1.95))
  if (ribbons) {
    const erase = t >= S.back
    const reveal = erase
      ? 1 - easeInOut(span(t, S.back, S.back + 0.78))
      : easeOut(span(t, S.plan + 0.1, S.rise - 0.1)) * 1.02
    const alpha = erase ? 1 : lerp(1, 0.52, k)
    ribbons.draw(reveal, alpha)
    ribbons.mesh.visible = true
  }
  if (rising && t < S.back) {
    merged.visible = true
    renderer.shadowMap.enabled = true
    const gk = span(t, S.rise + 0.18, S.rise + 2.05) * F.levels
    const y = ((Math.floor(gk) + settle(clamp((gk % 1) * 1.7))) / F.levels) * FIT.top * 1.06
    growTo(merged, gk >= F.levels ? FIT.top * 4 : y)
  }

  // Straight down on the drawing, then one move off it as the walls rise. The
  // last shot is straight down again, where the first one was, so it loops.
  const drift = easeInOut(span(t, S.plan, S.scan + 1.1))
  if (t >= S.back) orbit(cam, FIT, { turn: -0.52, pitch: 1.515, dist: PLAN_D, look: 0.01, fov: 30, aspect: W / H })
  else orbit(cam, FIT, {
    turn: lerp(-0.52, -0.12, drift),
    pitch: lerp(lerp(1.515, 1.44, easeInOut(span(t, S.plan, S.rise))), 0.355, k),
    dist: lerp(PLAN_D, FIT.fit * 1.0, k),
    look: lerp(0.01, 0.40, k),
    fov: 30, aspect: W / H,
  })
  renderer.render(scene, cam)
}

// ---------------------------------------------------------------- the rules
const ROW_Y = [296, 470, 644]

function shotRules(c, t) {
  const out = easeIn(span(t, S.plan - 0.40, S.plan + 0.10))
  const al = 1 - out
  if (al <= 0.004) return
  const up = out * 96
  F.rules.forEach((r, i) => {
    const s = t - (S.rules + i * 0.44)
    if (s <= 0) return
    const y = ROW_Y[i] - up
    c.font = `500 46px ${TEXT}`
    const len = clamp(c.measureText(r.rule).width, 340, 700)
    say(c, r.rule, 150, y - 32, { size: 46, weight: 500, color: INK2, font: TEXT, k: clamp(s / 0.34), alpha: al })
    const lk = clamp((s - 0.10) / 0.42)
    hair(c, 150, 150 + len, y, lk, dim(AMBER, al), 3)
    tick(c, 150.5, y, 22, clamp((s - 0.10) / 0.2) * al, AMBER, 3)
    tick(c, 150 + len, y, 22, clamp((s - 0.46) / 0.2) * al, AMBER, 3)
    say(c, r.fig, 150 + len + 34, y + 26, { size: 74, weight: 500, color: AMBER, font: MONO, k: clamp((s - 0.40) / 0.34), alpha: al, rise: 0.3 })
  })
}

// ---------------------------------------------------------------- the inspector
function shotScan(c, t) {
  const u = span(t, S.scan, S.scan + 0.92)
  const y = lerp(40, 884, easeInOut(u))
  if (u > 0 && u < 1) {
    c.save()
    const g = c.createLinearGradient(0, y - 54, 0, y + 10)
    g.addColorStop(0, 'rgba(245,165,36,0)')
    g.addColorStop(1, 'rgba(245,165,36,0.20)')
    c.fillStyle = g
    c.fillRect(0, y - 54, W, 64)
    c.fillStyle = AMBER
    c.fillRect(0, y - 1.5, W, 3)
    c.restore()
  }
  // one mark down the margin for every rule the inspector tested
  const n = Math.max(1, F.checks.length)
  F.checks.forEach((ch, i) => {
    const at = 120 + (i + 0.5) / n * 700
    const k = clamp((y - at) / 26) * (1 - span(t, S.cuts - 0.3, S.cuts))
    if (k <= 0) return
    c.save()
    c.globalAlpha = k
    c.fillStyle = ch.failed ? INK : AMBER
    c.fillRect(96, at - 1.5, 26 * easeOut(k), 3)
    c.restore()
  })
  const vk = clamp((u - 0.62) / 0.3) * (1 - span(t, S.cuts - 0.3, S.cuts))
  if (vk <= 0) return
  say(c, String(F.tested), 150, 800, { size: 92, weight: 500, color: AMBER, font: MONO, k: vk, rise: 0.3 })
  c.font = `500 92px ${MONO}`
  const nw = c.measureText(String(F.tested)).width
  say(c, F.failed === 0 ? 'checks, all pass' : `checks, ${F.failed} fail`, 150 + nw + 26, 800,
    { size: 46, weight: 500, color: INK2, font: TEXT, k: clamp((vk - 0.2) * 2) })
}

// ---------------------------------------------------------------- the cuts
function shotCuts(c, t) {
  const i = Math.min(CUTS.length - 1, Math.floor((t - S.cuts) / EACH))
  const g = CACHE.get(CUTS[i].key)
  const name = pretty(g?.userData.model?.title || '')
  const s = t - (S.cuts + i * EACH)
  say(c, name, 150, 820, { size: 46, weight: 500, color: INK2, font: MONO, k: clamp(s / 0.16) * (1 - clamp((s - EACH + 0.14) / 0.14)), rise: 0.3 })
}

// ---------------------------------------------------------------- draw
function drawFx(t) {
  const c = fx
  c.setTransform(1, 0, 0, 1, 0, 0)
  c.clearRect(0, 0, W, H)
  c.letterSpacing = '0px'
  c.textBaseline = 'alphabetic'
  if (t < S.plan + 0.1) shotRules(c, t)
  else if (t >= S.scan && t < S.cuts) shotScan(c, t)
  else if (t >= S.cuts && t < S.back) shotCuts(c, t)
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

window.film = { width: W, height: H, fps: FPS, duration: DUR, poster: 8.2, seek, ready: null }
window.film.ready = boot()
