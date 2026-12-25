// Runs the core off the page, and gives every vertex what a renderer needs.
import { loadCore } from './core.js'
import { span } from './textures.js'

let core
const GRAIN = new Set(['timber', 'dark timber', 'oak', 'door', 'red paint'])

/** Texture coordinates in real sizes, tangents and a tint for each vertex. */
function dress(name, { position: p, normal: n }) {
  const count = p.length / 3
  const uv = new Float32Array(count * 2), tangent = new Float32Array(count * 4), normal = new Float32Array(count * 3), color = new Float32Array(count * 3)
  const [w, h] = span(name)
  const wood = GRAIN.has(name)
  for (let t = 0; t < count; t += 3) {
    const a = t * 3
    const e = [p[a + 3] - p[a], p[a + 4] - p[a + 1], p[a + 5] - p[a + 2]], f = [p[a + 6] - p[a + 3], p[a + 7] - p[a + 4], p[a + 8] - p[a + 5]]
    const g = [p[a] - p[a + 6], p[a + 1] - p[a + 7], p[a + 2] - p[a + 8]]
    let nx = e[1] * f[2] - e[2] * f[1], ny = e[2] * f[0] - e[0] * f[2], nz = e[0] * f[1] - e[1] * f[0]
    const l = Math.hypot(nx, ny, nz) || 1
    nx /= l
    ny /= l
    nz /= l
    // Along the wall and up the slope, or north and east on a flat top.
    let u, v
    if (Math.abs(nz) > 0.93) (u = [1, 0, 0]), (v = [0, 1, 0])
    else {
      const k = Math.hypot(nx, ny)
      u = [-ny / k, nx / k, 0]
      v = [-(nz * nx) / k, -(nz * ny) / k, k]
    }
    if (wood) {
      // The grain runs along the longer edge of each piece.
      const s = [e, f, g].map(d => [Math.hypot(...d), d]).sort((x, y) => y[0] - x[0])
      const [long, d] = s[1]
      if (long > 1e-6 && !(s[2][0] > 0.55 && name !== 'oak' && name !== 'door')) {
        u = d.map(x => x / long)
        v = [ny * u[2] - nz * u[1], nz * u[0] - nx * u[2], nx * u[1] - ny * u[0]]
        if (v[2] < -1e-4 || (Math.abs(v[2]) < 1e-4 && v[0] + v[1] < 0)) v = v.map(x => -x)
        const m = Math.abs(u[0]) > Math.abs(u[1]) ? (Math.abs(u[0]) > Math.abs(u[2]) ? 0 : 2) : Math.abs(u[1]) > Math.abs(u[2]) ? 1 : 2
        if (u[m] < 0) u = u.map(x => -x)
      }
    }
    const hand = (u[1] * v[2] - u[2] * v[1]) * nx + (u[2] * v[0] - u[0] * v[2]) * ny + (u[0] * v[1] - u[1] * v[0]) * nz < 0 ? -1 : 1
    for (let k = t; k < t + 3; k++) {
      const x = p[k * 3], y = p[k * 3 + 1], z = p[k * 3 + 2]
      uv[k * 2] = (x * u[0] + y * u[1] + z * u[2]) / w
      uv[k * 2 + 1] = (x * v[0] + y * v[1] + z * v[2]) / h
      tangent.set(u, k * 4)
      tangent[k * 4 + 3] = hand
      const q = Math.hypot(n[k * 4], n[k * 4 + 1], n[k * 4 + 2]) || 1
      normal[k * 3] = n[k * 4] / q
      normal[k * 3 + 1] = n[k * 4 + 1] / q
      normal[k * 3 + 2] = n[k * 4 + 2] / q
      const s = n[k * 4 + 3] / 127
      color[k * 3] = 0.86 + 0.14 * s
      color[k * 3 + 1] = 0.86 + 0.12 * s
      color[k * 3 + 2] = 0.86 + 0.09 * s
    }
  }
  return { position: p, normal, uv, tangent, color }
}

const calls = {
  async load(url) {
    core = await loadCore(await (await fetch(url)).arrayBuffer())
    return core.catalogue
  },
  build(spec) {
    const t = performance.now()
    const model = core.build(spec)
    model.took = performance.now() - t
    model.meshes = model.meshes.map((m, i) => m && dress(core.catalogue.materials[i][0], m))
    return model
  },
  inspect: () => core.inspect(),
  obj: () => core.obj(),
  ifc: () => core.ifc(),
  plan: storey => core.plan(storey),
  living: () => core.living(),
  made: () => core.made(),
  file: kind => core.file(kind),
}
onmessage = async ({ data: [id, name, args] }) => {
  try {
    const out = await calls[name](...args)
    const move = out instanceof Uint8Array ? [out.buffer] : out?.meshes ? out.meshes.flatMap(m => (m ? Object.values(m).map(a => a.buffer) : [])) : []
    postMessage([id, out], move)
  } catch (e) {
    postMessage([id, null, e.message])
  }
}
