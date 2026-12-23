// Blades of grass near the building, as copies of one tuft.
import * as THREE from 'three'

const CELL = 0.5
const REACH = 26
const roll = n => {
  const s = Math.sin(n * 12.9898) * 43758.5453
  return s - Math.floor(s)
}

function tuft() {
  const pos = [], nor = [], col = [], uv = [], tan = []
  const n = 74
  for (let i = 0; i < n; i++) {
    const x = (roll(i) - 0.5) * CELL * 1.25, y = (roll(i + 200) - 0.5) * CELL * 1.25
    const a = roll(i + 400) * 6.283, h = 0.035 + 0.05 * roll(i + 600) ** 2, w = 0.0045 + 0.003 * roll(i + 800)
    const lean = h * (0.25 + 0.7 * roll(i + 900)), b = roll(i + 1000) * 6.283
    const dx = Math.cos(a) * w, dy = Math.sin(a) * w
    pos.push(x - dx, y - dy, -0.025, x + dx, y + dy, -0.025, x + lean * Math.cos(b), y + lean * Math.sin(b), h)
    const k = 0.85 + 0.4 * roll(i + 1300)
    for (let j = 0; j < 3; j++) {
      nor.push(0.3 * Math.cos(b), 0.3 * Math.sin(b), 0.95)
      const t = (j === 2 ? 1.25 : 0.62) * k
      col.push(t, t, t * 0.9)
      uv.push(roll(i + 1500), roll(i + 1600))
      tan.push(1, 0, 0, 1)
    }
  }
  const g = new THREE.BufferGeometry()
  const put = (k, a, n) => g.setAttribute(k, new THREE.BufferAttribute(new Float32Array(a), n))
  put('position', pos, 3)
  put('normal', nor, 3)
  put('color', col, 3)
  put('uv', uv, 2)
  put('tangent', tan, 4)
  return g
}
let one

/** Tufts on every free cell of flat grass around `mid`. */
export function lawn(meshes, mid, material) {
  const n = Math.ceil((REACH * 2) / CELL)
  const x0 = mid.x - REACH, y0 = mid.y - REACH
  const free = new Uint8Array(n * n)
  // Grass first, then everything that stands or lies on it.
  const over = (mesh, value) => {
    const p = mesh.geometry.getAttribute('position').array
    for (let i = 0; i < p.length; i += 9) {
      const lo = Math.min(p[i + 2], p[i + 5], p[i + 8]), hi = Math.max(p[i + 2], p[i + 5], p[i + 8])
      if (value ? lo < -0.06 || hi > 0.06 : lo > 0.35 || hi < -0.03) continue
      const [ax, ay, bx, by, cx, cy] = [p[i], p[i + 1], p[i + 3], p[i + 4], p[i + 6], p[i + 7]]
      const area = (bx - ax) * (cy - ay) - (by - ay) * (cx - ax)
      const pad = value ? 0 : 0.02
      const u0 = Math.max(0, Math.floor((Math.min(ax, bx, cx) - pad - x0) / CELL)), u1 = Math.min(n - 1, Math.floor((Math.max(ax, bx, cx) + pad - x0) / CELL))
      const v0 = Math.max(0, Math.floor((Math.min(ay, by, cy) - pad - y0) / CELL)), v1 = Math.min(n - 1, Math.floor((Math.max(ay, by, cy) + pad - y0) / CELL))
      if (value && Math.abs(area) < 1e-6) continue
      for (let v = v0; v <= v1; v++) {
        for (let u = u0; u <= u1; u++) {
          if (Math.abs(area) > 1e-6) {
            const x = x0 + (u + 0.5) * CELL, y = y0 + (v + 0.5) * CELL, e = value ? 0 : -0.5 * CELL
            const s = Math.sign(area)
            const side = (px, py, qx, qy) => (s * ((qx - px) * (y - py) - (qy - py) * (x - px))) / (Math.hypot(qx - px, qy - py) || 1)
            if (side(ax, ay, bx, by) < e || side(bx, by, cx, cy) < e || side(cx, cy, ax, ay) < e) continue
          }
          free[v * n + u] = value
        }
      }
    }
  }
  const is = m => m.material.name === 'grass'
  meshes.filter(is).forEach(m => over(m, 1))
  meshes.filter(m => !is(m) && m.material.name !== 'leaf').forEach(m => over(m, 0))
  const spots = []
  for (let v = 0; v < n; v++) for (let u = 0; u < n; u++) if (free[v * n + u]) spots.push([x0 + (u + 0.5) * CELL, y0 + (v + 0.5) * CELL, v * n + u])
  if (!spots.length) return null
  const mesh = new THREE.InstancedMesh((one ??= tuft()), material, spots.length)
  const m = new THREE.Matrix4(), q = new THREE.Quaternion(), up = new THREE.Vector3(0, 0, 1)
  spots.forEach(([x, y, i], k) => {
    const s = 0.8 + 0.5 * roll(i + 3)
    mesh.setMatrixAt(k, m.compose(new THREE.Vector3(x, y, -0.02), q.setFromAxisAngle(up, Math.floor(roll(i) * 4) * 1.5708), new THREE.Vector3(1, 1, s)))
  })
  mesh.receiveShadow = true
  return mesh
}
