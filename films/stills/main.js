// Stills for the pages: one frame each, 1920 x 1280, the same dusk as the film.
// No text. The ground fades into the ground colour instead of ending at a rim,
// the windows are lit, and every camera stands at a person's or a drone's
// height so that there is something near and something far in the picture.
//
// Each still is one spec, and the picture on the page links to that design.

import * as THREE from 'three'
import { building } from '../lib/engine.js'
import { GROUND, clamp, duskEnvironment, duskLights, eyeAt, fitOf, nightfall } from '../lib/look.js'

const W = 1920, H = 1280, FPS = 1

const bg = document.getElementById('bg').getContext('2d')
const renderer = new THREE.WebGLRenderer({ canvas: document.getElementById('gl'), antialias: true, alpha: true, preserveDrawingBuffer: true })
renderer.setPixelRatio(1)
renderer.setSize(W, H, false)
renderer.setClearColor(0x000000, 0)
renderer.shadowMap.type = THREE.PCFShadowMap
renderer.toneMapping = THREE.ACESFilmicToneMapping
renderer.toneMappingExposure = 0.8
renderer.outputColorSpace = THREE.SRGBColorSpace

const scene = new THREE.Scene()
const cam = new THREE.PerspectiveCamera(36, W / H, 0.3, 60000)
const rig = duskLights(scene)
const lamps = []
for (let i = 0; i < 3; i++) {
  const p = new THREE.PointLight(0xffd3a0, 0, 0, 2)
  p.visible = false
  scene.add(p)
  lamps.push(p)
}

/** A place on a ring around the building, at a stated height in metres. */
const ring = (f, a, r, y) => [f.mid.x + Math.sin(a) * r, y, f.mid.z + Math.cos(a) * r]

const STILLS = [
  {
    name: 'castle-villa',
    spec: { kind: 'merged', seed: 3, parts: 'castle*1,villa*1~make*4~light*3' },
    shot: f => ({ eye: ring(f, 0.62, f.fit * 0.74, f.top * 0.42), at: [f.mid.x, f.top * 0.38, f.mid.z], fov: 36 }),
  },
  {
    name: 'citadel',
    spec: { kind: 'dark-citadel', seed: 3 },
    shot: f => ({ eye: ring(f, -0.34, f.fit * 0.64, f.top * 0.40), at: [f.mid.x, f.top * 0.52, f.mid.z], fov: 32 }),
  },
  {
    name: 'town',
    spec: { kind: 'art-town', seed: 1 },
    shot: f => ({ eye: ring(f, 0.38, f.fit * 0.44, 3.5), at: [f.mid.x, f.top * 0.34, f.mid.z], fov: 52 }),
  },
  {
    name: 'utopia',
    spec: { kind: 'city-quarter', seed: 1, moves: 'like:utopia-umea' },
    shot: f => ({ eye: ring(f, -0.86, f.fit * 0.54, 1.8), at: [f.mid.x, f.top * 0.30, f.mid.z], fov: 46 }),
  },
  // Inside, a corner of the room looking across it holds the most depth, and
  // it cannot end up nose against a wall the way a ring around the middle can.
  {
    name: 'library',
    spec: { kind: 'interior-library', seed: 4 },
    inside: true,
    shot: f => corner(f, 0.14, 1.7, 0.26, 0.5, 56),
  },
  {
    name: 'atrium',
    spec: { kind: 'interior-atrium', seed: 2 },
    inside: true,
    shot: f => corner(f, 0.18, 3.6, 0.30, 0.85, 48),
  },
]

function corner(f, into, eyeY, across, up, fov) {
  const b = f.box, s = f.size
  return {
    eye: [b.min.x + s.x * into, b.min.y + eyeY, b.min.z + s.z * into],
    at: [b.max.x - s.x * across, b.min.y + (f.top - b.min.y) * up, b.max.z - s.z * across],
    fov,
  }
}

// One building at a time: six of them at once is more than a software
// renderer at this size will hold.
let shown = -1, group = null
async function only(i) {
  if (shown === i) return group
  if (group) {
    scene.remove(group)
    group.traverse(o => { o.geometry?.dispose(); o.material?.dispose() })
    group = null
  }
  shown = i
  try {
    group = await building(STILLS[i].spec, { shadow: !STILLS[i].inside })
    nightfall(group)
    scene.add(group)
  } catch (e) { group = null }
  return group
}

async function boot() {
  scene.environment = duskEnvironment(renderer)
  return true
}

async function seek(t) {
  const i = clamp(Math.round(t * FPS), 0, STILLS.length - 1)
  const s = STILLS[i]
  const g = await only(i)
  bg.setTransform(1, 0, 0, 1, 0, 0)
  bg.fillStyle = GROUND
  bg.fillRect(0, 0, W, H)
  for (const p of lamps) p.visible = false
  renderer.shadowMap.enabled = false
  renderer.clear()
  if (!g) return
  g.visible = true
  const f = g.userData.fit ??= fitOf(g, W / H, 36, true)
  const { eye, at, fov } = s.shot(f)
  const dist = Math.hypot(eye[0] - f.mid.x, eye[1] - f.mid.y, eye[2] - f.mid.z)
  rig.aim(f, dist)
  if (s.inside) {
    // A room has its own light: the sky through the glass is not enough.
    scene.fog.near = dist * 2
    scene.fog.far = dist * 20
    rig.hemi.intensity = 0.9
    lamps.forEach((p, j) => {
      p.visible = true
      p.intensity = f.R * f.R * 1.5
      p.distance = f.R * 4
      p.position.set(f.mid.x + (j - 1) * f.R * 0.5, f.top * 0.72, f.mid.z + (j - 1) * f.R * 0.3)
    })
  } else {
    rig.hemi.intensity = 0.4
    renderer.shadowMap.enabled = true
  }
  eyeAt(cam, eye, at, { fov, aspect: W / H })
  renderer.render(scene, cam)
}

window.film = { width: W, height: H, fps: FPS, duration: STILLS.length, names: STILLS.map(s => s.name), seek, ready: null }
window.film.ready = boot()
