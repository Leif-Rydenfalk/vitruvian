import * as THREE from 'three'
import { OrbitControls } from 'three/addons/controls/OrbitControls.js'
import { EffectComposer } from 'three/addons/postprocessing/EffectComposer.js'
import { OutputPass } from 'three/addons/postprocessing/OutputPass.js'
import { N8AOPass } from 'n8ao'
import { makeMaterials } from './materials.js'
import { heavens, sky, SUN } from './sky.js'
import { lawn } from './lawn.js'
import { People } from './people.js'

const TERRAIN = new Set(['terrain', 'road'])
const OUTSIDE = 0.62
const rest = 260

/** Draws scenes from the core. Nothing here decides how a building looks. */
/** Light that has already bounced round a room: warm, strongest from above and from one side. */
function indoors(day) {
  const [w, h] = [16, 32]
  const px = new Float32Array(w * h * 4)
  for (let y = 0; y < h; y++) {
    const up = Math.sin((y / (h - 1) - 0.5) * Math.PI)
    for (let x = 0; x < w; x++) {
      const side = Math.cos(((x + 0.5) / w) * 2 * Math.PI - 0.7) * Math.sqrt(1 - up * up)
      const k = (0.72 + 0.38 * up + 0.36 * side) * (0.35 + 0.65 * day)
      px.set([k * 1.05, k * 0.98, k * 0.88, 1], (y * w + x) * 4)
    }
  }
  const t = new THREE.DataTexture(px, w, h, THREE.RGBAFormat, THREE.FloatType)
  t.mapping = THREE.EquirectangularReflectionMapping
  t.needsUpdate = true
  return t
}

export class Stage {
  constructor(canvas, over, materials, say) {
    this.canvas = canvas
    this.over = over
    this.say = say
    this.renderer = new THREE.WebGLRenderer({ canvas, antialias: false, preserveDrawingBuffer: true })
    this.renderer.setPixelRatio(Math.min(devicePixelRatio, 2))
    this.renderer.shadowMap.enabled = true
    this.renderer.shadowMap.type = THREE.PCFShadowMap
    this.renderer.toneMapping = THREE.ACESFilmicToneMapping
    this.renderer.toneMappingExposure = OUTSIDE
    this.renderer.localClippingEnabled = true
    this.scene = new THREE.Scene()
    this.root = new THREE.Group()
    this.root.rotation.x = -Math.PI / 2
    this.scene.add(this.root)
    this.camera = new THREE.PerspectiveCamera(38, 1, 0.1, 9000)
    this.controls = new OrbitControls(this.camera, canvas)
    this.controls.enableDamping = true
    this.controls.maxPolarAngle = Math.PI * 0.497
    this.sun = new THREE.DirectionalLight(0xffffff, SUN)
    this.sun.castShadow = true
    this.sun.shadow.mapSize.set(4096, 4096)
    this.sun.shadow.bias = -0.0002
    this.scene.add(this.sun, this.sun.target)
    this.look = makeMaterials(materials)
    this.materials = this.look.live
    this.composer = new EffectComposer(this.renderer, new THREE.WebGLRenderTarget(1, 1, { type: THREE.HalfFloatType, samples: 4 }))
    this.shade = new N8AOPass(this.scene, this.camera, 1, 1)
    Object.assign(this.shade.configuration, { aoRadius: 1.6, distanceFalloff: 1, intensity: 3.2, halfRes: true, gammaCorrection: false })
    this.shade.setQualityMode('Medium')
    this.composer.addPass(this.shade)
    this.composer.addPass(new OutputPass())
    this.cut = new THREE.Plane(new THREE.Vector3(0, -1, 0), 1e6)
    this.edge = new THREE.Mesh(new THREE.BufferGeometry(), new THREE.MeshBasicMaterial({ color: 0xd8412f, depthTest: false, transparent: true, opacity: 0.42, side: THREE.DoubleSide }))
    this.edge.rotation.x = -Math.PI / 2
    this.scene.add(this.edge)
    this.meshes = []
    this.time = 10
    this.walk = null
    this.keys = new Set()
    this.dirty = true
    this.still = 0
    this.photoOn = true
    this.painted = Promise.resolve()
    this.controls.addEventListener('change', () => this.moved())
    new ResizeObserver(() => this.resize()).observe(canvas.parentElement)
    addEventListener('keydown', e => this.walk && !e.target.matches?.('input,select') && (this.keys.add(e.code), this.moved(), e.code.startsWith('Arrow') && e.preventDefault()))
    addEventListener('keyup', e => this.keys.delete(e.code))
    addEventListener('blur', () => this.keys.clear())
    this.turns()
    let last = performance.now()
    this.renderer.setAnimationLoop(now => {
      const dt = Math.min(0.05, (now - last) / 1000)
      last = now
      if (this.walk) this.step(dt)
      else this.controls.update()
      if (this.dirty) {
        this.dirty = this.keys.size > 0
        if (this.dirty) this.moved()
        this.draw()
      }
      this.photograph(now)
    })
  }

  draw() {
    if (this.model) this.composer.render()
  }

  /** The picture changed, so the photograph has to start again. */
  moved() {
    this.dirty = true
    this.still = performance.now()
    if (this.shooting) {
      this.shooting = false
      this.photo?.stop()
      this.over.classList.remove('on')
    }
  }

  /** Once the view rests, the path tracer takes the picture. */
  async photograph(now) {
    if (this.shooting) return this.photo?.step()
    if (!this.photoOn || this.dirty || !this.model || this.people || this.ghost || this.cutting || !this.settled || now - this.still < rest) return
    if (this.photo === null) return
    this.shooting = true
    const at = this.still
    try {
      this.booting ??= (async () => {
        if (!navigator.gpu) throw new Error('this browser has no WebGPU')
        const { Photo } = await import('./photo.js')
        const p = new Photo(this.over, (...a) => this.say(...a))
        await p.init()
        return p
      })()
      this.photo = await this.booting
      if (this.still !== at) return
      this.sunlit ??= this.above(true)
      await this.photo.show(this)
    } catch (e) {
      console.warn('No photographs:', e)
      this.photo = null
      this.say('none', e.message)
    }
  }

  /** Lets people live here, or sends them away. */
  setPeople(list) {
    if (this.people) this.root.remove(this.people.root), this.people.dispose()
    this.people = list ? new People(list) : null
    if (this.people) this.root.add(this.people.root)
    // Every moment is a new picture, so each one has to be light.
    this.renderer.shadowMap.autoUpdate = !list
    this.renderer.shadowMap.needsUpdate = true
    this.resize()
    this.moved()
  }

  /** A small picture of a model. The caller shows the old model again. */
  async snap(model) {
    this.photoOn = false
    this.show(model, false)
    await this.painted
    this.draw()
    const c = this.canvas
    const out = document.createElement('canvas')
    out.width = 480
    out.height = 320
    const k = Math.max(out.width / c.width, out.height / c.height)
    const [w, h] = [out.width / k, out.height / k]
    out.getContext('2d').drawImage(c, (c.width - w) / 2, (c.height - h) / 2, w, h, 0, 0, out.width, out.height)
    return out
  }

  show(model, keepView) {
    this.setPeople(null)
    for (const m of this.meshes) {
      this.root.remove(m)
      m.geometry.dispose()
    }
    this.meshes = []
    this.model = model
    this.kindOf = model.elements.map(e => model.names[e[0]][0])
    // Ranges by material, to find the element under the pointer.
    this.ranges = model.meshes.map(() => [])
    model.elements.forEach((e, i) => {
      for (let k = 2; k < e.length; k += 3) this.ranges[e[k]].push([e[k + 1], e[k + 2], i])
    })
    const box = new THREE.Box3()
    const all = new THREE.Box3()
    const p = new THREE.Vector3()
    model.meshes.forEach((data, i) => {
      if (!data) return
      const g = new THREE.BufferGeometry()
      g.setAttribute('position', new THREE.BufferAttribute(data.position, 3))
      g.setAttribute('normal', new THREE.BufferAttribute(data.normal, 3))
      g.setAttribute('uv', new THREE.BufferAttribute(data.uv, 2))
      g.setAttribute('tangent', new THREE.BufferAttribute(data.tangent, 4))
      g.setAttribute('color', new THREE.BufferAttribute(data.color, 3))
      const mesh = new THREE.Mesh(g, this.materials[i])
      const name = this.materials[i].name
      mesh.castShadow = name !== 'glass' && name !== 'water'
      mesh.receiveShadow = name !== 'glass'
      mesh.renderOrder = name === 'glass' ? 2 : 0
      mesh.userData.material = i
      this.meshes.push(mesh)
      this.root.add(mesh)
      this.ranges[i].sort((a, b) => a[0] - b[0])
      g.computeBoundingBox()
      all.union(g.boundingBox)
      for (const [start, count, e] of this.ranges[i]) {
        if (TERRAIN.has(this.kindOf[e]) || this.kindOf[e] === 'tree') continue
        for (let v = start; v < start + count; v++) box.expandByPoint(p.fromArray(data.position, v * 3))
      }
    })
    if (model.focus) box.set(new THREE.Vector3(...model.focus.slice(0, 3)), new THREE.Vector3(...model.focus.slice(3)))
    if (box.isEmpty()) box.set(new THREE.Vector3(-10, -10, 0), new THREE.Vector3(10, 10, 10))
    this.box = box
    this.all = all
    this.size = box.getSize(new THREE.Vector3())
    this.mid = box.getCenter(new THREE.Vector3())
    const fact = name => model.facts.find(f => f[0] === name)?.[1]
    this.setting = fact('Setting') ?? 'Earth'
    this.sea = fact('Foot') === 'On the open sea' || /^(Island|Rock split)/.test(fact('Rock') ?? '')
    this.indoors = !!fact('View')
    // One designed object, however wide, is framed whole.
    this.designed = !!fact('Design number')
    this.settlement = !this.designed && model.storeys.length === 0 && Math.max(this.size.x, this.size.y) > 140 && this.size.z < Math.max(420, Math.max(this.size.x, this.size.y) * 0.5) && model.elements.length > 90
    this.beyond()
    // Air between here and the horizon, only where the view is wide.
    this.scene.fog = this.setting === 'Earth' && this.model.focus && all.max.x - all.min.x > 2000 ? new THREE.FogExp2(new THREE.Color().setRGB(0.5, 0.6, 0.66), all.max.x - all.min.x > 3700 ? 0.8 / (all.max.x - all.min.x) : 0.00042) : null
    this.photoScene = null
    this.setCut(null)
    this.light()
    if (this.walk) this.leave()
    if (!keepView) this.home()
    this.settled = false
    const now = (this.turn = (this.turn ?? 0) + 1)
    this.painted = this.look.dress(this.meshes.map(m => m.userData.material), () => (this.dirty = true)).then(() => {
      if (now !== this.turn) return
      this.settled = true
      this.moved()
    })
    this.moved()
  }

  /** Open country past the edge of the model. */
  beyond() {
    if (this.land) this.scene.remove(this.land)
    this.land = null
    if (this.turf) this.root.remove(this.turf), this.turf.dispose()
    this.turf = null
    if (this.setting === 'orbit' || this.sea) return
    const i = this.materials.findIndex(m => m.name === ({ Moon: 'concrete', Mars: 'earth' }[this.setting] ?? 'grass'))
    const r = 4000
    const g = this.model.focus ? new THREE.RingGeometry(this.setting === 'Earth' ? 144 : this.all.max.x * 0.97, 8000, 96) : new THREE.CircleGeometry(r, 96)
    const uv = g.getAttribute('uv')
    const at = g.getAttribute('position')
    for (let k = 0; k < uv.count; k++) uv.setXY(k, at.getX(k) / 4, at.getY(k) / 4)
    g.setAttribute('color', new THREE.BufferAttribute(new Float32Array(uv.count * 3).fill(0.86), 3))
    const t = new Float32Array(uv.count * 4)
    for (let k = 0; k < uv.count; k++) t.set([1, 0, 0, 1], k * 4)
    g.setAttribute('tangent', new THREE.BufferAttribute(t, 4))
    this.land = new THREE.Mesh(g, this.materials[i])
    this.land.rotation.x = -Math.PI / 2
    this.land.position.set(this.model.focus ? 0 : this.mid.x, this.model.focus ? -0.05 : Math.min(this.all.min.z, 0) - 0.12, this.model.focus ? 0 : -this.mid.y)
    this.land.receiveShadow = true
    this.land.userData.material = i
    this.scene.add(this.land)
    this.turf = this.settlement || this.setting !== 'Earth' ? null : lawn(this.meshes, this.mid, this.materials[i])
    if (this.turf) this.root.add(this.turf)
    this.look.dress([i], () => (this.dirty = true))
  }

  /** The same scene for the path tracer, with its own glass and sunlight. */
  forPhoto() {
    if (this.photoScene) return this.photoScene
    const s = new THREE.Scene()
    const copy = (m, to) => {
      const g = new THREE.BufferGeometry()
      for (const k in m.geometry.attributes) g.setAttribute(k, m.geometry.attributes[k])
      if (m.geometry.index) g.setIndex(m.geometry.index.clone())
      const c = new THREE.Mesh(g, this.look.photo[m.userData.material])
      c.position.copy(m.position)
      c.rotation.copy(m.rotation)
      to.add(c)
    }
    const root = new THREE.Group()
    root.rotation.copy(this.root.rotation)
    for (const m of this.meshes) copy(m, root)
    if (this.turf) {
      const t = new THREE.InstancedMesh(this.turf.geometry, this.look.photo[this.land.userData.material], this.turf.count)
      t.instanceMatrix = this.turf.instanceMatrix
      root.add(t)
    }
    if (this.land) copy(this.land, s)
    s.add(root)
    s.updateMatrixWorld(true)
    s.environment = s.background = this.sunlit
    return (this.photoScene = s)
  }

  home() {
    const s = this.size
    const wide = Math.hypot(s.x, s.y)
    const r = Math.max(wide * 0.5, s.z * 0.62) * (this.settlement ? (wide > 2000 ? 0.4 : s.z > 60 ? 0.6 : 0.5) : this.setting === 'Moon' || this.setting === 'Mars' ? 0.6 : 1)
    const fit = r / Math.sin(((this.camera.fov / 2) * Math.PI) / 180) / Math.min(1, this.camera.aspect * 0.95)
    const tall = s.z > wide * 0.8
    const span = this.designed && !this.model.storeys.length && s.z < wide * 0.45
    const small = !tall && !this.settlement && s.z < 16 && wide < 60
    let up = this.settlement ? (this.size.z > 60 ? 0.3 : 0.5) : tall ? 0.1 : span ? 0.2 : small ? 0.13 : 0.26
    // A phone held upright gives a narrow, tall picture. A view from the side
    // fills it with empty sky, so the eye climbs until the ground itself fills
    // the frame and the plan of the building can be read.
    const upright = this.camera.aspect < 0.95 && !tall
    if (upright) up = Math.max(up, 0.62)
    const dir = new THREE.Vector3(-0.56, up, 0.82).normalize()
    this.controls.target.set(this.mid.x, this.mid.z * (this.settlement ? 0.3 : 0.9), -this.mid.y)
    this.camera.position.copy(this.controls.target).addScaledVector(dir, fit * (upright ? 0.92 : 0.98))
    this.camera.near = Math.max(0.1, fit / 400)
    this.camera.updateProjectionMatrix()
    this.controls.maxPolarAngle = Math.PI * (this.setting === 'orbit' ? 1 : 0.497)
    this.controls.maxDistance = fit * 6
    this.controls.update()
    this.moved()
    // An interior opens from where its visitor stands.
    const from = this.model.facts.find(f => f[0] === 'View')?.[1].split(',').map(Number)
    if (from) this.gaze(...from)
  }

  /** Stands at one point of the model and looks at another. */
  gaze(x, y, z, tx, ty, tz, wide = 72) {
    this.stand(x, z, -y, Math.atan2(x - tx, ty - y), Math.atan2(tz - z, Math.hypot(tx - x, ty - y)), wide)
  }

  /** The sky of this place, with the sun's true strength if `disc` is set. */
  above(disc) {
    return this.setting && this.setting !== 'Earth' ? heavens(this.setting, this.dir, { disc }) : sky(this.dir, { disc })
  }

  light() {
    const day = ((this.time - 6) / 12) * Math.PI
    const alt = Math.max(0.05, Math.sin(day) * 0.95)
    const dir = (this.dir = new THREE.Vector3(-Math.cos(day), alt, 0.62).normalize())
    const r = Math.hypot(this.size?.x ?? 50, this.size?.y ?? 50, this.size?.z ?? 20) * 0.62 + 4
    const at = this.mid ? new THREE.Vector3(this.mid.x, this.mid.z, -this.mid.y) : new THREE.Vector3()
    this.sun.position.copy(at).addScaledVector(dir, r * 3)
    this.sun.target.position.copy(at)
    this.sun.target.updateMatrixWorld()
    Object.assign(this.sun.shadow.camera, { left: -r, right: r, top: r, bottom: -r, near: 1, far: r * 6 })
    this.sun.shadow.camera.updateProjectionMatrix()
    this.sun.shadow.normalBias = r / 1400
    this.renderer.shadowMap.needsUpdate = true
    const lit = `${this.time} ${this.setting ?? 'Earth'} ${this.indoors}`
    if (this.lit !== lit) {
      this.lit = lit
      this.air?.dispose()
      this.sunlit?.dispose()
      this.sunlit = null
      this.air = this.above(false)
      const { sun, low } = this.air.userData
      this.sun.color.setRGB(...sun)
      this.sun.intensity = SUN * (1 - 0.6 * low)
      this.pmrem ??= new THREE.PMREMGenerator(this.renderer)
      this.env?.dispose()
      const room = this.indoors && indoors(1 - 0.7 * low)
      this.env = this.pmrem.fromEquirectangular(room || this.air)
      room && room.dispose()
      this.scene.environment = this.env.texture
      this.scene.background = this.air
      this.photoScene = null
    }
    this.moved()
  }

  /** Hides everything above a height in metres. `null` shows it all. */
  setCut(z) {
    this.cut.constant = z ?? 1e6
    this.cutting = z !== null
    for (const m of this.materials) {
      m.clippingPlanes = z === null ? null : [this.cut]
      m.clipShadows = true
      m.needsUpdate = true
    }
    this.moved()
  }

  setGhost(on) {
    this.ghost = on
    for (const m of this.materials) {
      if (m.name === 'glass') continue
      const shell = !['partition', 'wood floor', 'stone floor', 'steel', 'core wall', 'grass', 'paving', 'earth', 'asphalt'].includes(m.name)
      m.transparent = on && shell
      m.opacity = on && shell ? 0.16 : 1
      m.depthWrite = !(on && shell)
      m.needsUpdate = true
    }
    this.moved()
  }

  pick(x, y) {
    const b = this.canvas.getBoundingClientRect()
    const ray = new THREE.Raycaster()
    ray.setFromCamera(new THREE.Vector2(((x - b.left) / b.width) * 2 - 1, 1 - ((y - b.top) / b.height) * 2), this.camera)
    const hit = ray.intersectObjects(this.meshes, false).find(h => h.point.y <= this.cut.constant + 1e-3)
    if (!hit) return null
    const v = hit.faceIndex * 3
    const list = this.ranges[hit.object.userData.material]
    let lo = 0
    let hi = list.length - 1
    while (lo < hi) {
      const k = (lo + hi + 1) >> 1
      if (list[k][0] <= v) lo = k
      else hi = k - 1
    }
    const e = this.model.elements[list[lo][2]]
    const [kind, name] = this.model.names[e[0]]
    return { index: list[lo][2], kind, name, storey: e[1], material: this.materials[hit.object.userData.material].name }
  }

  /** Marks one element, or a list of them, in red. `null` clears the marks. */
  mark(index) {
    this.edge.geometry.dispose()
    this.edge.geometry = new THREE.BufferGeometry()
    if (index !== null) {
      const parts = []
      for (const one of Array.isArray(index) ? index : [index]) {
        const e = this.model.elements[one]
        for (let k = 2; k < e.length; k += 3) parts.push(this.model.meshes[e[k]].position.subarray(e[k + 1] * 3, (e[k + 1] + e[k + 2]) * 3))
      }
      const all = new Float32Array(parts.reduce((n, p) => n + p.length, 0))
      let at = 0
      for (const p of parts) all.set(p, at), (at += p.length)
      this.edge.geometry.setAttribute('position', new THREE.BufferAttribute(all, 3))
    }
    this.moved()
  }

  // Standing inside at eye height, with a wide lens.
  stand(x, y, z, yaw, pitch = 0, fov = 68) {
    this.back ??= [this.camera.position.clone(), this.controls.target.clone(), this.camera.fov]
    this.walk = { yaw, pitch }
    this.controls.enabled = false
    this.camera.fov = fov
    this.camera.near = 0.05
    this.camera.updateProjectionMatrix()
    this.camera.position.set(x, y, z)
    this.camera.rotation.set(pitch, yaw, 0, 'YXZ')
    this.moved()
  }

  /** Walks in from the street. */
  enter() {
    const from = new THREE.Vector3(this.mid.x, 0, -this.box.min.y + 11)
    if (this.settlement) from.set(this.mid.x - 30, 0, -this.mid.y + 2)
    this.stand(from.x, this.floor(from.x, 40, from.z) + 1.65, from.z, this.settlement ? -Math.PI / 2 : 0, 0.03)
  }

  /** Stands in a corner of a room and looks across it. */
  enterRoom([, storey, , ...c], turn = 0) {
    const at = [0, 1, 2, 3].map(i => new THREE.Vector2(c[i * 2], c[i * 2 + 1]))
    const mid = at.reduce((a, b) => a.add(b), new THREE.Vector2()).multiplyScalar(0.25)
    const z = c[8] ?? this.model.storeys[storey]?.[0] ?? 0
    // The corner with the longest clear view along the diagonal.
    const views = at.map(p => {
      const d = p.clone().sub(mid)
      const from = mid.clone().addScaledVector(d, Math.max(0.3, 1 - 0.62 / d.length()))
      const dir = mid.clone().sub(from).normalize()
      // Rays across the picture. Anything close by would fill the view.
      let far = 0
      for (const side of [-0.6, -0.35, -0.12, 0.12, 0.35, 0.6]) {
        for (const drop of [-0.05, -0.35]) {
          const way = new THREE.Vector3(dir.x * Math.cos(side) - dir.y * Math.sin(side), drop, -(dir.x * Math.sin(side) + dir.y * Math.cos(side))).normalize()
          const d = new THREE.Raycaster(new THREE.Vector3(from.x, z + 1.45, -from.y), way, 0, 12).intersectObjects(this.meshes, false)[0]?.distance ?? 12
          far += Math.min(d, 6) - (d < 1.1 ? 8 : 0)
        }
      }
      return { from, dir, far }
    }).sort((a, b) => b.far - a.far)
    const { from, dir } = views[turn % 4]
    this.stand(from.x, z + 1.45, -from.y, Math.atan2(-dir.x, dir.y), -0.07, 74)
  }

  leave() {
    if (!this.walk) return
    this.walk = null
    this.keys.clear()
    const [p, t, fov] = this.back
    this.back = null
    this.camera.position.copy(p)
    this.camera.fov = fov
    this.controls.target.copy(t)
    this.controls.enabled = true
    this.camera.updateProjectionMatrix()
    this.controls.update()
    this.moved()
  }

  floor(x, y, z) {
    const ray = new THREE.Raycaster(new THREE.Vector3(x, y, z), new THREE.Vector3(0, -1, 0), 0, 300)
    return ray.intersectObjects(this.meshes, false)[0]?.point.y ?? 0
  }

  turns() {
    let held = null
    this.canvas.addEventListener('pointerdown', e => (held = [e.clientX, e.clientY]))
    addEventListener('pointerup', () => (held = null))
    addEventListener('pointermove', e => {
      if (!held || !this.walk) return
      this.walk.yaw += (e.clientX - held[0]) * 0.004
      this.walk.pitch = Math.max(-1.2, Math.min(1.2, this.walk.pitch + (e.clientY - held[1]) * 0.004))
      held = [e.clientX, e.clientY]
      this.moved()
    })
  }

  step(dt) {
    const k = this.keys
    const { walk, camera } = this
    if (k.has('KeyQ') || k.has('ArrowLeft')) walk.yaw += dt * 1.6
    if (k.has('KeyE') || k.has('ArrowRight')) walk.yaw -= dt * 1.6
    const ahead = (k.has('KeyW') || k.has('ArrowUp') ? 1 : 0) - (k.has('KeyS') || k.has('ArrowDown') ? 1 : 0)
    const side = (k.has('KeyD') ? 1 : 0) - (k.has('KeyA') ? 1 : 0)
    if (ahead || side) {
      const v = (k.has('ShiftLeft') ? 9 : 3.2) * dt
      const f = new THREE.Vector3(-Math.sin(walk.yaw), 0, -Math.cos(walk.yaw))
      const r = new THREE.Vector3(-f.z, 0, f.x)
      const next = camera.position.clone().addScaledVector(f, ahead * v).addScaledVector(r, side * v)
      const y = this.floor(next.x, camera.position.y - 0.9, next.z)
      next.y += (y + 1.65 - next.y) * Math.min(1, dt * 12)
      camera.position.copy(next)
    }
    camera.rotation.set(walk.pitch, walk.yaw, 0, 'YXZ')
  }

  resize() {
    const { clientWidth: w, clientHeight: h } = this.canvas.parentElement
    if (!w || !h) return
    const fine = this.people ? 1 : Math.min(devicePixelRatio, 2)
    this.renderer.setPixelRatio(fine)
    this.composer.setPixelRatio(fine)
    this.renderer.setSize(w, h, false)
    this.composer.setSize(w, h)
    this.camera.aspect = w / h
    this.camera.updateProjectionMatrix()
    this.moved()
  }

  /** The best picture there is of this view. */
  picture() {
    const from = this.over.classList.contains('on') ? this.over : this.canvas
    return new Promise(done => from.toBlob(done))
  }

  async glb() {
    const { GLTFExporter } = await import('three/addons/exporters/GLTFExporter.js')
    const g = new THREE.Group()
    g.rotation.x = -Math.PI / 2
    for (const m of this.meshes) {
      const plain = new THREE.BufferGeometry()
      plain.setAttribute('position', m.geometry.getAttribute('position'))
      plain.setAttribute('normal', m.geometry.getAttribute('normal'))
      const s = m.material
      const glass = s.name === 'glass'
      g.add(new THREE.Mesh(plain, new THREE.MeshStandardMaterial({ name: s.name, color: s.userData.rgb, roughness: s.roughness, metalness: s.metalness, side: THREE.DoubleSide, transparent: glass, opacity: glass ? 0.4 : 1 })))
    }
    g.updateMatrixWorld(true)
    return new GLTFExporter().parseAsync(g, { binary: true })
  }
}
