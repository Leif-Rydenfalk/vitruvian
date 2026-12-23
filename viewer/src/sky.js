// A clear sky after Preetham, Shirley and Smits (1999), with thin cloud.
import * as THREE from 'three'

/** Light of the high sun on a surface that faces it. */
export const SUN = 7

const hash = (x, y) => {
  const s = Math.sin(x * 127.1 + y * 311.7) * 43758.5453
  return s - Math.floor(s)
}
const noise = (x, y) => {
  const i = Math.floor(x), j = Math.floor(y)
  let u = x - i, v = y - j
  u = u * u * (3 - 2 * u)
  v = v * v * (3 - 2 * v)
  const a = hash(i, j), b = hash(i + 1, j), c = hash(i, j + 1), d = hash(i + 1, j + 1)
  return a + (b - a) * u + (c - a) * v + (a - b - c + d) * u * v
}
const cloud = (x, y) => {
  let s = 0
  let k = 0.5
  for (let i = 0; i < 6; i++) {
    s += k * noise(x, y)
    x = x * 2.03 + 11
    y = y * 2.03 + 7
    k *= 0.5
  }
  return s
}

/** The sky as linear light, with the sun's own disc if `disc` is set. */
export function sky(dir, { disc = false, width = 1024, turbidity = 2.6 } = {}) {
  const height = width / 2
  const data = new Float32Array(width * height * 4)
  const T = turbidity
  const ts = Math.acos(Math.min(1, Math.max(0.02, dir.y)))
  const chi = (4 / 9 - T / 120) * (Math.PI - 2 * ts)
  const zY = Math.max(0.6, (4.0453 * T - 4.971) * Math.tan(chi) - 0.2155 * T + 2.4192)
  const t2 = ts * ts, t3 = t2 * ts
  const zx = T * T * (0.00166 * t3 - 0.00375 * t2 + 0.00209 * ts) + T * (-0.02903 * t3 + 0.06377 * t2 - 0.03202 * ts + 0.00394) + 0.11693 * t3 - 0.21196 * t2 + 0.06052 * ts + 0.25886
  const zy = T * T * (0.00275 * t3 - 0.0061 * t2 + 0.00317 * ts) + T * (-0.04214 * t3 + 0.0897 * t2 - 0.04153 * ts + 0.00516) + 0.15346 * t3 - 0.26756 * t2 + 0.0667 * ts + 0.26688
  const PY = [0.1787 * T - 1.463, -0.3554 * T + 0.4275, -0.0227 * T + 5.3251, 0.1206 * T - 2.5771, -0.067 * T + 0.3703]
  const Px = [-0.0193 * T - 0.2592, -0.0665 * T + 0.0008, -0.0004 * T + 0.2125, -0.0641 * T - 0.8989, -0.0033 * T + 0.0452]
  const Py = [-0.0167 * T - 0.2608, -0.095 * T + 0.0092, -0.0079 * T + 0.2102, -0.0441 * T - 1.6537, -0.0109 * T + 0.0529]
  const F = (p, ct, g, cg) => (1 + p[0] * Math.exp(p[1] / ct)) * (1 + p[2] * Math.exp(p[3] * g) + p[4] * cg * cg)
  const cs = Math.cos(ts)
  const base = [PY, Px, Py].map(p => F(p, 1, ts, cs))
  const low = 1 - Math.min(1, dir.y * 2.2)
  const sun = [1, 0.93 - 0.32 * low, 0.84 - 0.6 * low]
  // The disc is a little wide, so that it covers whole texels.
  const size = 0.0075
  const spots = []
  const ground = [0.17, 0.165, 0.14].map(v => v * (0.35 + 0.9 * dir.y))
  for (let j = 0, k = 0; j < height; j++) {
    const phi = ((j + 0.5) / height - 0.5) * Math.PI
    const y = Math.sin(phi), r = Math.cos(phi)
    for (let i = 0; i < width; i++, k += 4) {
      const a = ((i + 0.5) / width - 0.5) * 2 * Math.PI
      const x = r * Math.cos(a), z = r * Math.sin(a)
      const ct = Math.max(0.012, y)
      const cg = Math.min(1, Math.max(-1, x * dir.x + Math.max(0, y) * dir.y + z * dir.z)), g = Math.acos(cg)
      const Y = (zY * F(PY, ct, g, cg)) / base[0], cx = (zx * F(Px, ct, g, cg)) / base[1], cy = (zy * F(Py, ct, g, cg)) / base[2]
      const X = (cx / cy) * Y, Z = ((1 - cx - cy) / cy) * Y
      let R = 3.2406 * X - 1.5372 * Y - 0.4986 * Z, G = -0.9689 * X + 1.8758 * Y + 0.0415 * Z, B = 0.0557 * X - 0.204 * Y + 1.057 * Z
      const s = 0.052
      R = Math.max(0, R) * s * 0.72
      G = Math.max(0, G) * s * 1.02
      B = Math.max(0, B) * s * 1.04
      // Haze whitens the sky near the horizon.
      const haze = Math.exp(-Math.max(0, y) * 5.5) * 0.8
      const near = 0.62 + 0.5 * Math.pow(Math.max(0, cg), 3)
      R += (near * (0.77 + 0.25 * low) - R) * haze
      G += (near * (0.93 - 0.13 * low) - G) * haze
      B += (near * (1.03 - 0.37 * low) - B) * haze
      if (y > 0.01) {
        const q = 1 / (y + 0.12)
        const c = cloud(x * q * 1.1 + 3.1, z * q * 2.1 + 1.7)
        const d = Math.min(1, Math.max(0, (c - 0.5) * 3.4)) * Math.min(1, y * 6)
        const glow = 0.62 + 0.7 * Math.pow(Math.max(0, cg), 6)
        R += (glow * (1.02 - 0.0 * low) - R) * d * 0.8
        G += (glow * (0.99 - 0.18 * low) - G) * d * 0.8
        B += (glow * (0.97 - 0.36 * low) - B) * d * 0.8
      }
      if (y < 0) {
        const t = Math.min(1, Math.max(0, -y - 0.14) * 9)
        R += (ground[0] - R) * t
        G += (ground[1] - G) * t
        B += (ground[2] - B) * t
      }
      if (disc && Math.acos(Math.min(1, x * dir.x + y * dir.y + z * dir.z)) < size) spots.push([k, r])
      data[k] = R
      data[k + 1] = G
      data[k + 2] = B
      data[k + 3] = 1
    }
  }
  // The sun gives the same light however many texels its disc falls on.
  const solid = spots.reduce((a, [, r]) => a + r, 0) * ((Math.PI / height) * ((2 * Math.PI) / width))
  const lit = (SUN * (1 - 0.6 * low)) / solid
  for (const [k] of spots) for (let c = 0; c < 3; c++) data[k + c] += lit * sun[c]
  const t = new THREE.DataTexture(data, width, height, THREE.RGBAFormat, THREE.FloatType)
  t.mapping = THREE.EquirectangularReflectionMapping
  t.minFilter = t.magFilter = THREE.LinearFilter
  t.wrapS = THREE.RepeatWrapping
  t.needsUpdate = true
  t.userData = { sun, low }
  return t
}
