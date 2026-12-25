// Floors and walls for somebody who walks: every triangle of the model, sorted
// into squares of two metres, so that a step only looks at what is near.
const CELL = 2

export class Ground {
  constructor(meshes, skip) {
    const parts = []
    let n = 0
    for (const m of meshes) {
      const p = m.geometry.getAttribute('position')
      if (!p || !m.visible || skip(m.material.name)) continue
      parts.push([p.array, m.matrixWorld.elements, p.count])
      n += p.count
    }
    const t = (this.t = new Float32Array(n * 3))
    let at = 0
    for (const [a, e, count] of parts) {
      for (let i = 0; i < count * 3; i += 3) {
        const x = a[i], y = a[i + 1], z = a[i + 2]
        t[at++] = e[0] * x + e[4] * y + e[8] * z + e[12]
        t[at++] = e[1] * x + e[5] * y + e[9] * z + e[13]
        t[at++] = e[2] * x + e[6] * y + e[10] * z + e[14]
      }
    }
    let x0 = Infinity, z0 = Infinity, x1 = -Infinity, z1 = -Infinity
    for (let i = 0; i < t.length; i += 3) {
      // The ground reaches far. What counts is where something stands on it.
      if (Math.abs(t[i]) > 400 || Math.abs(t[i + 2]) > 400) continue
      x0 = Math.min(x0, t[i]); x1 = Math.max(x1, t[i]); z0 = Math.min(z0, t[i + 2]); z1 = Math.max(z1, t[i + 2])
    }
    this.x0 = x0
    this.z0 = z0
    this.nx = Math.max(1, Math.ceil((x1 - x0) / CELL))
    this.nz = Math.max(1, Math.ceil((z1 - z0) / CELL))
    this.wide = []
    const start = (this.start = new Uint32Array(this.nx * this.nz + 1))
    const each = (i, put) => {
      const a = this.col(Math.min(t[i], t[i + 3], t[i + 6])), b = this.col(Math.max(t[i], t[i + 3], t[i + 6]))
      const c = this.row(Math.min(t[i + 2], t[i + 5], t[i + 8])), d = this.row(Math.max(t[i + 2], t[i + 5], t[i + 8]))
      if ((b - a + 1) * (d - c + 1) > 900) return false
      for (let r = c; r <= d; r++) for (let q = a; q <= b; q++) put(r * this.nx + q)
      return true
    }
    for (let i = 0; i < t.length; i += 9) if (!each(i, k => start[k + 1]++)) this.wide.push(i)
    for (let k = 0; k < start.length - 1; k++) start[k + 1] += start[k]
    const next = start.slice()
    this.list = new Uint32Array(start[start.length - 1])
    for (let i = 0; i < t.length; i += 9) each(i, k => (this.list[next[k]++] = i))
  }

  col(x) { return Math.max(0, Math.min(this.nx - 1, Math.floor((x - this.x0) / CELL))) }
  row(z) { return Math.max(0, Math.min(this.nz - 1, Math.floor((z - this.z0) / CELL))) }

  /** The highest surface under a point that is no higher than `from`. */
  below(x, z, from) {
    const t = this.t
    let best = -Infinity
    const look = i => {
      const ax = t[i], az = t[i + 2], bx = t[i + 3] - ax, bz = t[i + 5] - az, cx = t[i + 6] - ax, cz = t[i + 8] - az
      const d = bx * cz - cx * bz
      if (Math.abs(d) < 1e-9) return
      const u = ((x - ax) * cz - cx * (z - az)) / d, v = (bx * (z - az) - (x - ax) * bz) / d
      if (u < -1e-4 || v < -1e-4 || u + v > 1.0001) return
      const y = t[i + 1] + u * (t[i + 4] - t[i + 1]) + v * (t[i + 7] - t[i + 1])
      if (y <= from && y > best) best = y
    }
    const k = this.row(z) * this.nx + this.col(x)
    for (let j = this.start[k]; j < this.start[k + 1]; j++) look(this.list[j])
    for (const i of this.wide) look(i)
    return best
  }

  /** How far one sees from a point in a direction. */
  sight(o, d, far) {
    const t = this.t, seen = new Set()
    const flat = Math.hypot(d.x, d.z)
    let best = far
    for (let s = 0; s <= far; s += CELL / 4) {
      if (s > best + CELL) break
      const k = this.row(o.z + d.z * s) * this.nx + this.col(o.x + d.x * s)
      if (seen.has(k)) continue
      seen.add(k)
      for (let j = this.start[k]; j < this.start[k + 1]; j++) best = Math.min(best, cross(t, this.list[j], o, d))
      if (flat < 1e-6) break
    }
    return best
  }

  /** Pushes a standing body, feet at y, out of the walls round it. */
  push(at, y, r, low = 0.5, high = 1.7) {
    const t = this.t
    for (let round = 0; round < 3; round++) {
      let hit = false
      for (let c = this.col(at.x - r); c <= this.col(at.x + r); c++) {
        for (let d = this.row(at.z - r); d <= this.row(at.z + r); d++) {
          const k = d * this.nx + c
          for (let j = this.start[k]; j < this.start[k + 1]; j++) hit = this.off(t, this.list[j], at, y + low, y + high, r) || hit
        }
      }
      if (!hit) return
    }
  }

  // Only what stands upright is a wall. The triangle is cut at the height of
  // the body, and the cut is a line on the floor to keep away from.
  off(t, i, at, lo, hi, r) {
    const y0 = Math.min(t[i + 1], t[i + 4], t[i + 7]), y1 = Math.max(t[i + 1], t[i + 4], t[i + 7])
    if (y1 < lo || y0 > hi || y1 - y0 < 0.02) return false
    const ux = t[i + 3] - t[i], uy = t[i + 4] - t[i + 1], uz = t[i + 5] - t[i + 2]
    const vx = t[i + 6] - t[i], vy = t[i + 7] - t[i + 1], vz = t[i + 8] - t[i + 2]
    const nx = uy * vz - uz * vy, ny = uz * vx - ux * vz, nz = ux * vy - uy * vx
    if (Math.abs(ny) > 0.75 * Math.hypot(nx, ny, nz)) return false
    let hit = false
    for (const h of [Math.max(lo, y0 + 0.005), (Math.max(lo, y0) + Math.min(hi, y1)) / 2, Math.min(hi, y1 - 0.005)]) {
      const p = []
      for (let e = 0; e < 3; e++) {
        const a = i + e * 3, b = i + ((e + 1) % 3) * 3
        const s = (h - t[a + 1]) / (t[b + 1] - t[a + 1])
        if (s >= 0 && s <= 1) p.push(t[a] + s * (t[b] - t[a]), t[a + 2] + s * (t[b + 2] - t[a + 2]))
      }
      if (p.length < 4) continue
      const dx = p[2] - p[0], dz = p[3] - p[1]
      const s = Math.max(0, Math.min(1, ((at.x - p[0]) * dx + (at.z - p[1]) * dz) / (dx * dx + dz * dz || 1)))
      const ox = at.x - p[0] - s * dx, oz = at.z - p[1] - s * dz, l = Math.hypot(ox, oz)
      if (l < r && l > 1e-6) {
        at.x += (ox / l) * (r - l)
        at.z += (oz / l) * (r - l)
        hit = true
      }
    }
    return hit
  }
}

// Where a ray meets a triangle, or never.
function cross(t, i, o, d) {
  const ax = t[i], ay = t[i + 1], az = t[i + 2]
  const ux = t[i + 3] - ax, uy = t[i + 4] - ay, uz = t[i + 5] - az, vx = t[i + 6] - ax, vy = t[i + 7] - ay, vz = t[i + 8] - az
  const px = d.y * vz - d.z * vy, py = d.z * vx - d.x * vz, pz = d.x * vy - d.y * vx
  const det = ux * px + uy * py + uz * pz
  if (Math.abs(det) < 1e-10) return Infinity
  const sx = o.x - ax, sy = o.y - ay, sz = o.z - az
  const a = (sx * px + sy * py + sz * pz) / det
  if (a < 0 || a > 1) return Infinity
  const qx = sy * uz - sz * uy, qy = sz * ux - sx * uz, qz = sx * uy - sy * ux
  const b = (d.x * qx + d.y * qy + d.z * qz) / det
  if (b < 0 || a + b > 1) return Infinity
  const s = (vx * qx + vy * qy + vz * qz) / det
  return s > 0 ? s : Infinity
}
