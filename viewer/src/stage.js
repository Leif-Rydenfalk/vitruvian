import { Ground } from './ground.js'
import * as THREE from 'three'
import { OrbitControls } from 'three/addons/controls/OrbitControls.js'
import { EffectComposer } from 'three/addons/postprocessing/EffectComposer.js'
import { OutputPass } from 'three/addons/postprocessing/OutputPass.js'
import { ShaderPass } from 'three/addons/postprocessing/ShaderPass.js'
import { N8AOPass } from 'n8ao'
import { makeMaterials } from './materials.js'
import { heavens, night, sky, MOODS, SUN } from './sky.js'
import { lawn } from './lawn.js'
import { People } from './people.js'

const TERRAIN = new Set(['terrain', 'road'])
const GRADE = {
  uniforms: { tDiffuse: { value: null } },
  vertexShader: 'varying vec2 vUv; void main() { vUv = uv; gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0); }',
  fragmentShader: `uniform sampler2D tDiffuse; varying vec2 vUv;
    void main() {
      vec3 c = texture2D(tDiffuse, vUv).rgb;
      float l = dot(c, vec3(0.2126, 0.7152, 0.0722));
      c = clamp(mix(vec3(l), c, 1.32), 0.0, 1.0);
      c = mix(c, c * c * (3.0 - 2.0 * c), 0.35);
      gl_FragColor = vec4(c, 1.0);
    }`,
}
const OUTSIDE = 0.62
// Under a roof the eye opens up, and the lamps, candles and lit windows that
// the model carries become the light there is.
const INSIDE = 1.05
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

/** One sheet of mist: soft cloud that repeats, thin at its holes. */
function mistTile() {
  const n = 256
  const px = new Uint8Array(n * n * 4)
  const h = (x, y) => {
    let v = Math.imul(((x % n) + n) % n, 374761393) ^ Math.imul(((y % n) + n) % n, 668265263)
    v = Math.imul(v ^ (v >>> 13), 1274126177)
    return ((v ^ (v >>> 16)) >>> 0) / 4294967296
  }
  const at = (x, y, s) => {
    const i = Math.floor(x * s), j = Math.floor(y * s)
    let u = x * s - i, v = y * s - j
    u = u * u * (3 - 2 * u)
    v = v * v * (3 - 2 * v)
    const a = h(i, j), b = h(i + 1, j), c = h(i, j + 1), d = h(i + 1, j + 1)
    return a + (b - a) * u + (c - a) * v + (a - b - c + d) * u * v
  }
  for (let j = 0, k = 0; j < n; j++) {
    for (let i = 0; i < n; i++, k++) {
      const x = i / n, y = j / n
      let s = 0, w = 0.5
      for (let o = 0; o < 5; o++) {
        s += w * at(x, y, 3 << o)
        w *= 0.5
      }
      const t = Math.max(0, Math.min(1, (s / 0.97 - 0.34) * 1.9))
      px[k * 4] = px[k * 4 + 1] = px[k * 4 + 2] = 255
      px[k * 4 + 3] = Math.round(255 * t * t * (3 - 2 * t))
    }
  }
  const t = new THREE.DataTexture(px, n, n, THREE.RGBAFormat, THREE.UnsignedByteType)
  t.wrapS = t.wrapT = THREE.RepeatWrapping
  t.minFilter = THREE.LinearMipmapLinearFilter
  t.magFilter = THREE.LinearFilter
  t.generateMipmaps = true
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
    // Indoors: what the walls, the fires and the lamps of a room give back.
    // Both stay dark until the camera is under a roof.
    this.scene.add(this.camera)
    this.lantern = new THREE.PointLight(0xffd0a0, 0, 34, 1.7)
    this.lantern.position.set(0, 0.7, 0.4)
    this.camera.add(this.lantern)
    this.fill = new THREE.HemisphereLight(0xffddb0, 0x2a1f18, 0)
    this.scene.add(this.fill)
    // The lamps and windows nearest the eye give real light in a room.
    this.glow = Array.from({ length: 10 }, () => {
      const l = new THREE.PointLight(0xffa04a, 0, 26, 1.6)
      l.visible = false
      this.scene.add(l)
      return l
    })
    this.insideness = 0
    this.sampled = 0
    this.look = makeMaterials(materials)
    this.materials = this.look.live
    this.composer = new EffectComposer(this.renderer, new THREE.WebGLRenderTarget(1, 1, { type: THREE.HalfFloatType, samples: 4 }))
    this.shade = new N8AOPass(this.scene, this.camera, 1, 1)
    Object.assign(this.shade.configuration, { aoRadius: 1.6, distanceFalloff: 1, intensity: 3.2, halfRes: true, gammaCorrection: false })
    this.shade.setQualityMode('Medium')
    this.composer.addPass(this.shade)
    this.composer.addPass(new OutputPass())
    this.grade = new ShaderPass(GRADE)
    this.grade.enabled = false
    this.composer.addPass(this.grade)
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
    addEventListener('keydown', e => this.walk && !e.target.matches?.('input,select,textarea') && (this.keys.add(e.code), this.moved(), (e.code.startsWith('Arrow') || e.code === 'Space') && e.preventDefault()))
    addEventListener('keyup', e => this.keys.delete(e.code))
    addEventListener('blur', () => this.keys.clear())
    this.turns()
    let last = performance.now()
    this.renderer.setAnimationLoop(now => {
      const dt = Math.min(0.05, (now - last) / 1000)
      last = now
      if (this.walk) this.step(dt)
      else this.controls.update()
      this.enclose(now)
      this.drift(now)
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

  /**
   * How far the camera stands under a roof. Five rays go straight up; the
   * share of them that meet anything but leaves is how enclosed the view is.
   * The sky is the only light this renderer has, so a room without it goes
   * black: indoors the exposure opens, a warm bounce comes off the walls,
   * and a lantern at the eye stands in for the candles and lamps nearby.
   */
  enclose(now) {
    if (!this.model || !this.meshes.length) return
    if (now - this.sampled > 200) {
      this.sampled = now
      const p = this.camera.position
      const leafy = new Set(['leaf', 'blossom', 'grass', 'crop'])
      this.ray ??= new THREE.Raycaster()
      let over = 0
      for (const [dx, dz] of [[0, 0], [0.9, 0], [0, 0.9], [-0.9, 0], [0, -0.9]]) {
        this.ray.set(new THREE.Vector3(p.x + dx, p.y, p.z + dz), new THREE.Vector3(0, 1, 0))
        this.ray.near = 0.25
        this.ray.far = 160
        if (this.ray.intersectObjects(this.meshes, false).some(h => !leafy.has(h.object.material.name))) over++
      }
      if (over > 2) this.kindle(p)
      // An interior type already lights itself, so it needs less help.
      this.want = (over / 5) * (this.indoors ? 0.45 : 1)
    }
    const want = this.want ?? 0
    const gap = want - this.insideness
    if (gap < 0.003 && gap > -0.003) {
      if (this.insideness !== want) {
        this.insideness = want
        this.ownLight()
        this.dirty = true
      }
      return
    }
    this.insideness += gap * 0.16
    this.ownLight()
    this.dirty = true
  }

  /** Where the flames and the coloured windows are, in heaps a stride apart. */
  sources() {
    if (this.lit === this.meshes[0]) return this.heaps
    this.lit = this.meshes[0]
    const heaps = new Map(), v = new THREE.Vector3()
    for (const m of this.meshes) {
      const warm = m.material.name === 'lamp' || m.material.name === 'amber light'
      if (!warm && m.material.name !== 'stained glass') continue
      m.updateWorldMatrix(true, false)
      const at = m.geometry.attributes.position, size = warm ? 2.6 : 3.4
      for (let i = 0; i < at.count; i += 6) {
        v.fromBufferAttribute(at, i).applyMatrix4(m.matrixWorld)
        const key = `${warm}|${Math.round(v.x / size)}|${Math.round(v.y / size)}|${Math.round(v.z / size)}`
        const h = heaps.get(key) ?? heaps.set(key, { warm, n: 0, p: new THREE.Vector3() }).get(key)
        h.n++
        h.p.add(v)
      }
    }
    this.heaps = [...heaps.values()].map(h => ({ ...h, p: h.p.divideScalar(h.n) }))
    return this.heaps
  }

  /** Gives the lights to the sources that matter most from here. */
  kindle(eye) {
    const ahead = this.camera.getWorldDirection(new THREE.Vector3())
    const near = this.sources().map(h => {
      const to = h.p.clone().sub(eye), d = to.length()
      return { h, d: d - 0.45 * to.dot(ahead) + (d > 34 ? 99 : 0) }
    }).filter(x => x.d < 60).sort((a, b) => a.d - b.d)
    const pick = [...near.filter(x => x.h.warm).slice(0, 6), ...near.filter(x => !x.h.warm).slice(0, 4)]
    this.glow.forEach((l, i) => {
      const x = pick[i]
      l.userData.power = x ? (x.h.warm ? 8 : 10) : 0
      if (!x) return
      // A window lights the room from a little way in, on the side of the eye.
      l.position.copy(x.h.p)
      if (!x.h.warm) l.position.lerp(eye, Math.min(0.35, 1.2 / Math.max(1, x.h.p.distanceTo(eye))))
      l.color.set(x.h.warm ? 0xffa04a : 0xc4d4ff)
    })
    this.ownLight()
    this.dirty = true
  }

  /** Sets the exposure and the indoor lights from how enclosed the view is. */
  ownLight() {
    // A place that lights itself needs neither sun nor sky: only a little of
    // what stands around, so that wet floors and metal have something to show.
    this.sun.visible = !this.within
    this.scene.environmentIntensity = this.within ? 0.16 : 1
    if (this.within) {
      for (const l of this.glow) l.visible = false
      this.renderer.toneMappingExposure = 1.05
      this.lantern.intensity = 0
      this.fill.intensity = 0
      this.grade.enabled = true
      this.scene.background = new THREE.Color(0x05070a)
      return
    }
    if (this.air) this.scene.background = this.air
    const k = Math.max(0, Math.min(1, this.insideness))
    const lift = this.air?.userData?.lift ?? 1
    this.renderer.toneMappingExposure = (OUTSIDE + (INSIDE - OUTSIDE) * k) * lift
    this.lantern.intensity = 1.6 * k
    this.fill.intensity = 0.24 * k
    // Stone walls keep the light of the whole sky out.
    if (!this.indoors) this.scene.environmentIntensity = 1 - 0.8 * k
    for (const l of this.glow) (l.visible = k > 0.02 && l.userData.power > 0), (l.intensity = (l.userData.power ?? 0) * k)
    if (this.fillColour) this.fill.color.copy(this.fillColour)
    this.fill.groundColor.setHex(0x2a1f18)
    // Under a roof of glass and white skin the whole sky gives light, and
    // the floor and the water throw it back up.
    const day = (this.dir?.y ?? 1) > 0.2 && !(this.mood && MOODS[this.mood]) ? +(this.model?.facts.find(f => f[0] === 'Daylight')?.[1] ?? 0) : 0
    // A bright hall is also a colourful one: the film curve takes colour out
    // of what is bright, and this puts it back.
    this.grade.enabled = day > 0
    if (day) {
      this.scene.environmentIntensity = 1
      for (const l of this.glow) l.visible = false
      this.renderer.toneMappingExposure = OUTSIDE * (1 + 0.12 * day * k) * lift
      this.lantern.intensity = 0
      this.fill.color.setHex(0xf4f8ff)
      this.fill.groundColor.setHex(0x9a9484)
      this.fill.intensity = 1.15 * day * k
    }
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
    if (!this.photoOn || this.within || this.dirty || !this.model || this.people || this.ghost || this.cutting || !this.settled || now - this.still < rest) return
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
      this.photo.exposure = this.renderer.toneMappingExposure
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
    this.within = model.meshes.some(m => m?.lit)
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
      if (data.lit) g.setAttribute('lit', new THREE.BufferAttribute(data.lit, 3, true))
      const mesh = new THREE.Mesh(g, this.materials[i])
      const name = this.materials[i].name
      mesh.castShadow = name !== 'glass' && name !== 'water' && name !== 'pool water'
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
    this.sea = fact('Foot') === 'On the open sea' || fact('Open water') === 'yes' || /^(Island|Rock split)/.test(fact('Rock') ?? '')
    this.indoors = !!fact('View')
    // One designed object, however wide, is framed whole.
    this.designed = !!fact('Design number')
    this.settlement = !this.designed && model.storeys.length === 0 && Math.max(this.size.x, this.size.y) > 140 && this.size.z < Math.max(420, Math.max(this.size.x, this.size.y) * 0.5) && model.elements.length > 90
    // The model may ask to be seen in a mood; a link overrules it.
    const want = this.asked ?? fact('Mood')
    this.mood = MOODS[want] ? want : null
    // A model may also ask for an hour of the day, until somebody sets one.
    if (this.time === (this.hour ?? 10)) this.time = this.hour = +(fact('Hour') ?? 10)
    this.beyond()
    // Air between here and the horizon, and the mist of a dark night.
    this.weather()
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
    // A phone held upright gives a narrow, tall picture, so the eye climbs a
    // little, but never so high that a building turns into a model on a table.
    // A town of towers is met from its edge, near and low.
    const town = this.model.facts.some(f => f[0] === 'Town')
    if (town) up = 0.2
    const upright = this.camera.aspect < 0.95 && !tall && !town
    if (upright) up = Math.max(up, 0.34)
    const dir = new THREE.Vector3(-0.56, up, 0.82).normalize()
    this.controls.target.set(this.mid.x, this.mid.z * (this.settlement ? 0.3 : town ? 0.72 : 0.9), -this.mid.y)
    this.camera.position.copy(this.controls.target).addScaledVector(dir, fit * (town ? 0.5 : upright ? 0.92 : 0.98))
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
    if (this.mood && MOODS[this.mood]) return night(this.mood, this.dir, { width: disc ? 2048 : 1024 })
    return this.setting && this.setting !== 'Earth' ? heavens(this.setting, this.dir, { disc }) : sky(this.dir, { disc })
  }

  /**
   * Shows the scene in a mood. `null` goes back to whatever the model asks
   * for, and an unknown name is the clear day the engine has always had.
   */
  setMood(name) {
    this.asked = name
    this.mood = MOODS[name] ? name : null
    this.lit = null
    this.sunlit?.dispose()
    this.sunlit = null
    this.photoScene = null
    this.light()
    this.weather()
  }

  light() {
    const dark = this.mood && MOODS[this.mood]
    const day = ((this.time - 6) / 12) * Math.PI
    // At night the moon rides high, so that it casts a shadow worth seeing.
    const alt = dark ? 0.46 + 0.2 * Math.sin(day) : Math.max(0.05, Math.sin(day) * 0.95)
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
    const lit = `${this.time} ${this.setting ?? 'Earth'} ${this.indoors} ${this.mood ?? ''}`
    if (this.lit !== lit) {
      this.lit = lit
      this.air?.dispose()
      this.sunlit?.dispose()
      this.sunlit = null
      this.air = this.above(false)
      const { sun, low } = this.air.userData
      this.sun.color.setRGB(...sun)
      this.sun.intensity = SUN * (dark ? MOODS[this.mood].power : 1 - 0.6 * low)
      this.fillColour = new THREE.Color(dark ? 0xffc48a : 0xffddb0)
      this.pmrem ??= new THREE.PMREMGenerator(this.renderer)
      this.env?.dispose()
      const room = this.indoors && !dark && indoors(1 - 0.7 * low)
      this.env = this.pmrem.fromEquirectangular(room || this.air)
      room && room.dispose()
      this.scene.environment = this.env.texture
      this.scene.background = this.air
      this.photoScene = null
      this.ownLight()
    }
    this.moved()
  }

  /** Fog and drifting mist, as the mood asks for them. */
  weather() {
    if (this.mist) {
      for (const p of this.mist.children) p.geometry.dispose()
      this.scene.remove(this.mist)
      this.mist = null
    }
    const k = this.mood && MOODS[this.mood]
    const haze = +(this.model?.facts.find(f => f[0] === 'Haze')?.[1] ?? 0)
    if (this.within) {
      this.scene.fog = new THREE.FogExp2(0x9fb0b4, 0.0035)
      return
    }
    if (!k && haze) {
      // Air between the city and the far hills, as the model asks.
      this.scene.fog = new THREE.FogExp2(new THREE.Color().setRGB(0.5, 0.6, 0.66), haze)
      return
    }
    if (!k || !this.all) {
      this.scene.fog = this.setting === 'Earth' && this.model?.focus && this.all && this.all.max.x - this.all.min.x > 2000 ? new THREE.FogExp2(new THREE.Color().setRGB(0.5, 0.6, 0.66), this.all.max.x - this.all.min.x > 3700 ? 0.8 / (this.all.max.x - this.all.min.x) : 0.00042) : null
      return
    }
    // Air that thickens with distance, in exactly the colour of the sky at
    // the horizon. Brighten it at all and a pale band cuts the picture in two
    // where the ground ends, because the fog and the sky no longer agree.
    const air = new THREE.Color().setRGB(k.rim[0], k.rim[1], k.rim[2])
    const span = Math.max(this.all.max.x - this.all.min.x, this.all.max.y - this.all.min.y, 60)
    this.scene.fog = new THREE.FogExp2(air, Math.min(k.fog, 90 / (span * span)) * 1.6 + k.fog * 0.25)
    // Low mist: sheets that lie in the hollows and drift across each other.
    const n = k.fog > 0.0015 ? 9 : 6
    const foot = Math.min(this.all.min.z, 0)
    const reach = Math.max(span * 1.8, 400)
    const g = new THREE.Group()
    this.fogTile ??= mistTile()
    for (let i = 0; i < n; i++) {
      const t = i / (n - 1)
      const map = this.fogTile.clone()
      map.needsUpdate = true
      map.repeat.set(1.4 + i * 0.35, 1.4 + i * 0.35)
      const sheet = new THREE.Mesh(new THREE.PlaneGeometry(reach, reach), new THREE.MeshBasicMaterial({
        map, transparent: true, opacity: 0.1 + 0.2 * (1 - t) * (k.fog > 0.0015 ? 1.5 : 1), depthWrite: false,
        color: air, side: THREE.DoubleSide, fog: false, blending: THREE.NormalBlending,
      }))
      sheet.rotation.x = -Math.PI / 2
      sheet.position.set(this.mid.x, foot + 1 + t * Math.max(14, this.size.z * 0.34), -this.mid.y)
      sheet.userData.drift = [(0.3 + 0.7 * ((i * 7) % 5) / 5) * 0.0045, (((i * 3) % 4) / 4 - 0.4) * 0.004]
      sheet.renderOrder = 3
      g.add(sheet)
    }
    this.mist = g
    this.scene.add(g)
  }

  /** Moves the mist on, until the view has been still long enough to be a
   *  photograph. Then it rests, so that the picture can be taken. */
  drift(now) {
    if (!this.mist || now - this.still > 9000) return
    for (const p of this.mist.children) {
      const [dx, dy] = p.userData.drift
      p.material.map.offset.x += dx
      p.material.map.offset.y += dy
    }
    this.dirty = true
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
    this.fall = 0
    this.sort()
    this.camera.rotation.set(pitch, yaw, 0, 'YXZ')
    this.moved()
  }

  /** Sorts the floors and walls, once for each design. */
  sort() {
    // Plants give way, and a door opens for whoever comes.
    if (this.solidOf !== this.meshes[0]) {
      this.solidOf = this.meshes[0]
      for (const m of this.meshes) m.updateWorldMatrix(true, false)
      this.solid = new Ground(this.meshes, n => ['leaf', 'grass', 'blossom', 'water', 'pool water', 'door', 'curtain', 'crop'].includes(n))
    }
  }

  /** Walks in from the street. */
  enter() {
    const from = new THREE.Vector3(this.mid.x, 0, -this.box.min.y + 11)
    if (this.settlement) from.set(this.mid.x - 30, 0, -this.mid.y + 2)
    this.stand(from.x, this.floor(from.x, 40, from.z) + 1.65, from.z, this.settlement ? -Math.PI / 2 : 0, 0.03)
  }

  /** Stands in a corner of a room and looks across it. */
  enterRoom([, storey, , ...c], turn = 0) {
    this.sort()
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
          const d = this.solid.sight(new THREE.Vector3(from.x, z + 1.45, -from.y), way, 12)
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
    document.exitPointerLock?.()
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
    this.canvas.addEventListener('pointerdown', e => {
      held = [e.clientX, e.clientY]
      // While walking the mouse turns the head, until Escape.
      if (this.walk && e.pointerType === 'mouse') this.canvas.requestPointerLock?.()
    })
    this.canvas.addEventListener('pointermove', e => {
      if (!this.walk || document.pointerLockElement !== this.canvas) return
      held = null
      this.walk.yaw -= e.movementX * 0.0022
      this.walk.pitch = Math.max(-1.4, Math.min(1.4, this.walk.pitch - e.movementY * 0.0022))
      this.moved()
    })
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
    const EYE = 1.65
    const p = camera.position
    const v = (k.has('ShiftLeft') || k.has('ShiftRight') ? 8 : 3) * dt
    const f = new THREE.Vector3(-Math.sin(walk.yaw), 0, -Math.cos(walk.yaw))
    const r = new THREE.Vector3(-f.z, 0, f.x)
    const way = f.multiplyScalar(ahead).addScaledVector(r, side)
    if (way.lengthSq() > 0) way.normalize()
    if (k.has('KeyF')) {
      // Fly: through everything, to look from anywhere.
      const up = (k.has('Space') ? 1 : 0) - (k.has('KeyC') ? 1 : 0)
      p.addScaledVector(way, v * 2.5)
      p.y += up * v * 2.5
      this.fall = 0
    } else {
      const feet = p.y - EYE
      // Short steps, so that nobody runs through a wall.
      const n = Math.max(1, Math.ceil(v / 0.15))
      for (let i = 0; i < n; i++) {
        p.addScaledVector(way, v / n)
        this.solid.push(p, p.y - EYE, 0.24)
      }
      const y = this.solid.below(p.x, p.z, feet + 0.5)
      const gap = y - feet
      const stands = gap > -0.35 && this.fall <= 0
      if (y === -Infinity) this.fall = 0
      else if (stands && k.has('Space')) (this.fall = 3.6), (p.y += this.fall * dt)
      else if (stands) (this.fall = 0), (p.y += gap * Math.min(1, dt * 14))
      else {
        this.fall -= 9.81 * dt
        p.y = Math.max(y + EYE, p.y + this.fall * dt)
        if (p.y <= y + EYE) this.fall = 0
        this.moved()
      }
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
