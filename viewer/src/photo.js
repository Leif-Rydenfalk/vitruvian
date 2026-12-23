// The photographic renderer: a path tracer on WebGPU. It draws over the live
// view when the camera rests. Loaded only where WebGPU is present.
import * as THREE from 'three/webgpu'
import { WebGPUPathTracer, OIDNDenoiser } from 'three-gpu-pathtracer/webgpu'
import { GenerateMeshBVHWorker } from 'three-mesh-bvh/worker'
import { initUNetFromURL } from 'oidn-webgpu'
import { develop } from './darkroom.js'
import weights from 'oidn-weights/rt_hdr_alb_nrm.tza?url'

// Each pass is a finished picture: a quick one first, then finer ones.
const PASSES = [[0.5, 14], [1, 32], [1, 160]]

export class Photo {
  /** Draws finished pictures on `canvas`. The tracer works out of sight. */
  constructor(canvas, say) {
    this.out = canvas
    this.paper = canvas.getContext('2d')
    this.canvas = document.createElement('canvas')
    this.say = say
    this.live = false
    this.turn = 0
  }

  async init() {
    // A device is made with WebGPU's own small limits unless larger ones are
    // asked for: 128 MB to a storage buffer. One scene of a large fusion holds
    // far more than that, every buffer past the limit is made in an error
    // state, and every bind group that holds one is invalid from then on. So
    // ask this adapter for everything it has.
    const adapter = navigator.gpu && (await navigator.gpu.requestAdapter())
    const requiredLimits = {}
    for (const k of ['maxStorageBufferBindingSize', 'maxBufferSize', 'maxStorageBuffersPerShaderStage']) {
      if (adapter?.limits[k] !== undefined) requiredLimits[k] = adapter.limits[k]
    }
    this.room = requiredLimits.maxStorageBufferBindingSize ?? 134217728
    this.renderer = new THREE.WebGPURenderer({ canvas: this.canvas, antialias: false, requiredLimits })
    await this.renderer.init()
    if (!this.renderer.backend.isWebGPUBackend) throw new Error('this browser has no WebGPU')
    // Should anything still be refused, this scene is given up at the first
    // word, rather than writing the same complaint every frame.
    this.renderer.backend.device?.addEventListener('uncapturederror', () => this.trouble())
    const t = (this.tracer = new WebGPUPathTracer(this.renderer))
    this.film = new THREE.RenderTarget(1, 1, { type: THREE.FloatType, depthBuffer: false })
    t.renderToCanvas = false
    t.fadeDuration = 1
    t.maxBounces = 7
    t.minSamples = 0
    t.renderDelay = 0
    t.dynamicLowRes = false
    t.targetFrameTime = 34
    t.setBVHWorker(GenerateMeshBVHWorker)
    const d = new OIDNDenoiser({ initUNetFromURL, auxWeightsUrl: weights })
    d.addEventListener('error', e => console.warn('denoiser', e.error))
    t.setDenoiser(d)
    t.addEventListener('progress', e => this.progress(e))
  }

  progress({ stage, progress, samples }) {
    if (!this.live) return
    const [, most] = PASSES[this.pass]
    const part = stage === 'rendering' ? Math.min(1, (samples?.avg ?? 0) / most) : 0
    this.say(stage, (this.pass + part) / PASSES.length)
  }

  begin(pass) {
    this.pass = pass
    this.tracer.renderScale = PASSES[pass][0]
    this.tracer.maxSamples = PASSES[pass][1]
    this.done = false
  }

  /** Gives up on this scene, once, and says why. */
  trouble(why = 'this picture asks more of the graphics card than it has') {
    if (this.sick === this.scene) return
    this.sick = this.scene
    this.live = false
    this.ready = false
    console.warn('No photograph of this one:', why)
    this.say('none', `No traced picture of this one: ${why}. The live view is unaffected.`)
  }

  /** How much room the geometry of a scene wants on the card. */
  weight(scene) {
    let bytes = 0
    scene.traverse(o => {
      if (!o.geometry) return
      for (const k in o.geometry.attributes) bytes += o.geometry.attributes[k].array.byteLength
    })
    return bytes
  }

  /** Takes over a stage's scene and view, and starts to expose. */
  async show(stage) {
    const scene = stage.forPhoto()
    if (this.sick === scene) return this.say('none')
    this.live = true
    this.turn++
    const { clientWidth: w, clientHeight: h } = stage.canvas.parentElement
    this.renderer.setPixelRatio(Math.min(1.5, devicePixelRatio))
    this.renderer.setSize(w, h, false)
    // The picture is taken at the exposure the live view is set to, so that
    // a dark mood stays dark instead of washing out to white.
    if (this.exposure) this.renderer.toneMappingExposure = this.exposure
    this.begin(0)
    const camera = stage.camera
    camera.updateMatrixWorld()
    if (this.scene !== scene) {
      this.scene = scene
      this.ready = false
      const bytes = this.weight(scene)
      if (bytes > this.room) {
        return this.trouble(`its ${Math.round(bytes / 1e6)} MB of geometry is past the ${Math.round(this.room / 1e6)} MB this card allows in one buffer`)
      }
      this.say('building', 0)
      await this.tracer.setScene(scene, camera)
      if (this.scene !== scene) return
      this.ready = true
    } else if (this.ready) {
      this.tracer.setCamera(camera)
      this.tracer.updateCamera()
    }
  }

  step() {
    if (!this.ready || !this.live || this.done || this.busy) return
    this.tracer.renderSample()
    if (this.tracer.complete) this.finish()
  }

  /** Reads the light off the GPU, develops it, and starts a finer pass. */
  async finish() {
    this.busy = true
    const scene = this.scene
    const turn = this.turn
    this.tracer.renderTo(this.film, { output: 'beauty' })
    const { width: w, height: h } = this.film
    const light = await this.renderer.readRenderTargetPixelsAsync(this.film, 0, 0, w, h)
    this.busy = false
    if (!this.live || scene !== this.scene || turn !== this.turn) return
    this.out.width = w
    this.out.height = h
    this.paper.putImageData(develop(light, w, h), 0, 0)
    this.out.classList.add('on')
    this.shown = this.pass
    if (this.pass + 1 < PASSES.length) this.begin(this.pass + 1)
    else (this.done = true), this.say('done')
  }

  stop() {
    this.live = false
  }
}
