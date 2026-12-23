import * as THREE from 'three'
import { OrbitControls } from 'three/addons/controls/OrbitControls.js'
import { makeMaterials } from './materials.js'

const TERRAIN = new Set(['terrain', 'road'])

/** Draws scenes from the core. Nothing here decides how a building looks. */
export class Stage {
  constructor(canvas, materials) {
    this.canvas = canvas
    this.renderer = new THREE.WebGLRenderer({ canvas, antialias: true, preserveDrawingBuffer: true })
    this.renderer.setPixelRatio(Math.min(devicePixelRatio, 2))
    this.renderer.shadowMap.enabled = true
    this.renderer.shadowMap.type = THREE.PCFShadowMap
    this.renderer.toneMapping = THREE.NeutralToneMapping
    this.renderer.toneMappingExposure = 1
    this.renderer.localClippingEnabled = true
    this.scene = new THREE.Scene()
    this.root = new THREE.Group()
    this.root.rotation.x = -Math.PI / 2
    this.scene.add(this.root)
    this.camera = new THREE.PerspectiveCamera(38, 1, 0.1, 9000)
    this.controls = new OrbitControls(this.camera, canvas)
    this.controls.enableDamping = true
    this.controls.maxPolarAngle = Math.PI * 0.497
    this.sun = new THREE.DirectionalLight(0xfff0d8, 3.4)
    this.sun.castShadow = true
    this.sun.shadow.mapSize.set(4096, 4096)
    this.sun.shadow.bias = -0.0002
    this.scene.add(this.sun, this.sun.target)
    this.fill = new THREE.HemisphereLight(0xcfe0ea, 0x7d7a68, 1.0)
    this.scene.add(this.fill)
    this.dome = new THREE.Mesh(new THREE.SphereGeometry(10, 32, 24), new THREE.MeshBasicMaterial({ vertexColors: true, side: THREE.BackSide }))
    this.domeScene = new THREE.Scene()
    this.domeScene.add(this.dome)
    this.materials = makeMaterials(materials)
    this.cut = new THREE.Plane(new THREE.Vector3(0, -1, 0), 1e6)
    this.edge = new THREE.Mesh(new THREE.BufferGeometry(), new THREE.MeshBasicMaterial({ color: 0xd8412f, depthTest: false, transparent: true, opacity: 0.8 }))
    this.scene.add(this.edge)
    this.meshes = []
    this.time = 10
    this.walk = null
    this.keys = new Set()
    this.dirty = true
    this.controls.addEventListener('change', () => (this.dirty = true))
    new ResizeObserver(() => this.resize()).observe(canvas.parentElement)
    addEventListener('keydown', e => this.walk && !e.target.matches?.('input,select') && (this.keys.add(e.code), (this.dirty = true), e.code.startsWith('Arrow') && e.preventDefault()))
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
        this.renderer.render(this.scene, this.camera)
      }
    })
  }

  show(model, keepView) {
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
    const p = new THREE.Vector3()
    model.meshes.forEach((data, i) => {
      if (!data) return
      const g = new THREE.BufferGeometry()
      g.setAttribute('position', new THREE.BufferAttribute(data.position, 3))
      const packed = new THREE.InterleavedBuffer(data.normal, 4)
      g.setAttribute('normal', new THREE.InterleavedBufferAttribute(packed, 3, 0, true))
      g.setAttribute('tint', new THREE.InterleavedBufferAttribute(packed, 1, 3, true))
      const mesh = new THREE.Mesh(g, this.materials[i])
      const name = this.materials[i].name
      mesh.castShadow = name !== 'glass' && name !== 'water'
      mesh.receiveShadow = name !== 'glass'
      mesh.renderOrder = name === 'glass' ? 2 : 0
      mesh.userData.material = i
      this.meshes.push(mesh)
      this.root.add(mesh)
      this.ranges[i].sort((a, b) => a[0] - b[0])
      for (const [start, count, e] of this.ranges[i]) {
        if (TERRAIN.has(this.kindOf[e]) || this.kindOf[e] === 'tree') continue
        for (let v = start; v < start + count; v++) box.expandByPoint(p.fromArray(data.position, v * 3))
      }
    })
    if (box.isEmpty()) box.set(new THREE.Vector3(-10, -10, 0), new THREE.Vector3(10, 10, 10))
    this.box = box
    this.size = box.getSize(new THREE.Vector3())
    this.mid = box.getCenter(new THREE.Vector3())
    this.settlement = model.storeys.length === 0 && Math.max(this.size.x, this.size.y) > 140 && this.size.z < 420 && model.elements.length > 90
    this.setCut(null)
    this.light()
    if (this.walk) this.leave()
    if (!keepView) this.home()
    this.dirty = true
  }

  home() {
    const s = this.size
    const wide = Math.hypot(s.x, s.y)
    const r = Math.max(wide * 0.5, s.z * 0.62) * (this.settlement ? 0.5 : 1)
    const fit = r / Math.sin(((this.camera.fov / 2) * Math.PI) / 180) / Math.min(1, this.camera.aspect * 0.95)
    const tall = s.z > wide * 0.8
    const dir = new THREE.Vector3(-0.56, this.settlement ? 0.5 : tall ? 0.16 : 0.3, 0.82).normalize()
    this.controls.target.set(this.mid.x, this.mid.z * (this.settlement ? 0.3 : 0.9), -this.mid.y)
    this.camera.position.copy(this.controls.target).addScaledVector(dir, fit * 1.02)
    this.camera.near = Math.max(0.1, fit / 400)
    this.camera.updateProjectionMatrix()
    this.controls.maxDistance = fit * 6
    this.controls.update()
    this.dirty = true
  }

  light() {
    const day = ((this.time - 6) / 12) * Math.PI
    const alt = Math.max(0.05, Math.sin(day) * 0.95)
    const dir = new THREE.Vector3(-Math.cos(day), alt, 0.62).normalize()
    const r = Math.hypot(this.size?.x ?? 50, this.size?.y ?? 50, this.size?.z ?? 20) * 0.62 + 4
    const at = this.mid ? new THREE.Vector3(this.mid.x, this.mid.z, -this.mid.y) : new THREE.Vector3()
    this.sun.position.copy(at).addScaledVector(dir, r * 3)
    this.sun.target.position.copy(at)
    this.sun.target.updateMatrixWorld()
    Object.assign(this.sun.shadow.camera, { left: -r, right: r, top: r, bottom: -r, near: 1, far: r * 6 })
    this.sun.shadow.camera.updateProjectionMatrix()
    this.sun.shadow.normalBias = r / 1400
    const low = 1 - Math.min(1, alt * 1.7)
    this.sun.color.set(0xfff1dc).lerp(new THREE.Color(0xff9a55), low)
    this.sun.intensity = 4.4 - low * 1.2
    this.fill.intensity = 0.35
    // The sky that surfaces reflect: ground, horizon, zenith.
    const tones = [new THREE.Color(0x5d5a4e), new THREE.Color(0xf2efe6).lerp(new THREE.Color(0xf0b48a), low), new THREE.Color(0x7fa6c4)]
    const at3 = this.dome.geometry.getAttribute('position')
    const colors = new Float32Array(at3.count * 3)
    for (let i = 0; i < at3.count; i++) {
      const y = at3.getY(i) / 10
      const c = y < 0 ? tones[1].clone().lerp(tones[0], Math.min(1, -y * 9)) : tones[1].clone().lerp(tones[2], Math.min(1, y * 1.7))
      c.toArray(colors, i * 3)
    }
    this.dome.geometry.setAttribute('color', new THREE.BufferAttribute(colors, 3))
    this.pmrem ??= new THREE.PMREMGenerator(this.renderer)
    this.env?.dispose()
    this.env = this.pmrem.fromScene(this.domeScene)
    this.scene.environment = this.env.texture
    this.scene.environmentIntensity = 0.62
    this.paper()
    this.dirty = true
  }

  paper() {
    const c = new THREE.Color(this.time < 8 || this.time > 16.5 ? 0xd9cdc4 : 0xc6d4d6)
    this.scene.background = c
    const r = Math.hypot(this.size?.x ?? 50, this.size?.y ?? 50)
    this.scene.fog = new THREE.Fog(c, r * 1.8 + 120, r * 5.5 + 700)
  }

  /** Hides everything above a height in metres. `null` shows it all. */
  setCut(z) {
    this.cut.constant = z ?? 1e6
    for (const m of this.materials) {
      m.clippingPlanes = z === null ? null : [this.cut]
      m.clipShadows = true
      m.needsUpdate = true
    }
    this.dirty = true
  }

  setGhost(on) {
    for (const m of this.materials) {
      if (m.name === 'glass') continue
      const shell = !['partition', 'wood floor', 'stone floor', 'steel', 'core wall', 'grass', 'paving', 'earth', 'asphalt'].includes(m.name)
      m.transparent = on && shell
      m.opacity = on && shell ? 0.16 : 1
      m.depthWrite = !(on && shell)
      m.needsUpdate = true
    }
    this.dirty = true
  }

  above() {
    const r = Math.max(this.size.x / this.camera.aspect, this.size.y) * 0.56
    const d = r / Math.tan(((this.camera.fov / 2) * Math.PI) / 180)
    this.controls.target.set(this.mid.x, 0, -this.mid.y)
    this.camera.position.set(this.mid.x, d + Math.min(this.cut.constant, this.size.z), -this.mid.y + 0.01)
    this.controls.update()
    this.dirty = true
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

  mark(index) {
    this.edge.geometry.dispose()
    this.edge.geometry = new THREE.BufferGeometry()
    if (index !== null) {
      const e = this.model.elements[index]
      const parts = []
      for (let k = 2; k < e.length; k += 3) parts.push(this.model.meshes[e[k]].position.subarray(e[k + 1] * 3, (e[k + 1] + e[k + 2]) * 3))
      const all = new Float32Array(parts.reduce((n, p) => n + p.length, 0))
      let at = 0
      for (const p of parts) all.set(p, at), (at += p.length)
      this.edge.geometry.setAttribute('position', new THREE.BufferAttribute(all, 3))
      this.edge.rotation.x = -Math.PI / 2
      this.edge.material.opacity = 0.42
      this.edge.material.side = THREE.DoubleSide
      this.edge.material.clippingPlanes = [this.cut]
    }
    this.dirty = true
  }

  // Walking at eye height. The ground is found by looking straight down.
  enter() {
    const from = new THREE.Vector3(this.mid.x, 0, -this.box.min.y + 11)
    if (this.settlement) from.set(this.mid.x - 30, 0, -this.mid.y + 2)
    this.back = [this.camera.position.clone(), this.controls.target.clone(), this.camera.fov]
    this.walk = { yaw: this.settlement ? -Math.PI / 2 : 0, pitch: 0.03 }
    this.controls.enabled = false
    this.camera.fov = 66
    this.camera.near = 0.08
    this.camera.updateProjectionMatrix()
    this.camera.position.copy(from).setY(this.floor(from.x, 40, from.z) + 1.65)
    this.dirty = true
  }

  leave() {
    if (!this.walk) return
    this.walk = null
    this.keys.clear()
    const [p, t, fov] = this.back
    this.camera.position.copy(p)
    this.camera.fov = fov
    this.controls.target.copy(t)
    this.controls.enabled = true
    this.camera.updateProjectionMatrix()
    this.controls.update()
    this.dirty = true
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
      this.dirty = true
    })
  }

  step(dt) {
    const k = this.keys
    const { walk, camera } = this
    if (k.has('KeyQ')) walk.yaw += dt * 1.6
    if (k.has('KeyE')) walk.yaw -= dt * 1.6
    if (k.has('ArrowLeft')) walk.yaw += dt * 1.6
    if (k.has('ArrowRight')) walk.yaw -= dt * 1.6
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
    this.renderer.setSize(w, h, false)
    this.camera.aspect = w / h
    this.camera.updateProjectionMatrix()
    this.dirty = true
  }

  async glb() {
    const { GLTFExporter } = await import('three/addons/exporters/GLTFExporter.js')
    const g = new THREE.Group()
    g.rotation.x = -Math.PI / 2
    for (const m of this.meshes) {
      const plain = new THREE.BufferGeometry()
      plain.setAttribute('position', m.geometry.getAttribute('position'))
      plain.computeVertexNormals()
      const s = m.material
      g.add(new THREE.Mesh(plain, new THREE.MeshStandardMaterial({ name: s.name, color: s.color, roughness: s.roughness, metalness: s.metalness, side: THREE.DoubleSide, transparent: s.name === 'glass', opacity: s.name === 'glass' ? 0.46 : 1 })))
    }
    g.updateMatrixWorld(true)
    return new GLTFExporter().parseAsync(g, { binary: true })
  }
}
