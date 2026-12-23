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

const mix = (a, b, t) => a + (b - a) * t
const step = (a, b, x) => {
  const t = Math.min(1, Math.max(0, (x - a) / (b - a)))
  return t * t * (3 - 2 * t)
}

/**
 * The moods a scene can be shown in. A model may ask for one by a fact, and
 * a link may ask for one by `mood=`. Each is a rule for the whole picture:
 * the colour of the sky at the top and at the rim, what rides in it, how
 * much cloud there is, how strong its light is and how far the exposure has
 * to open to see by it. `day` is the clear sky and is built elsewhere.
 */
export const MOODS = {
  'red-moon': { moon: [1, 0.17, 0.12], size: 0.125, halo: [0.95, 0.13, 0.1], zenith: [0.013, 0.009, 0.012], rim: [0.105, 0.025, 0.021], stars: 0.6, cloud: 0.8, lift: 2.5, power: 0.32, light: [1, 0.46, 0.38], fog: 0.00055 },
  moonlight: { moon: [0.96, 0.97, 1], size: 0.055, halo: [0.4, 0.52, 0.78], zenith: [0.008, 0.013, 0.032], rim: [0.05, 0.08, 0.13], stars: 1.5, cloud: 0.45, lift: 2.4, power: 0.38, light: [0.66, 0.77, 1], fog: 0.0004 },
  mist: { moon: [0.93, 0.95, 0.92], size: 0.07, halo: [0.6, 0.64, 0.66], zenith: [0.022, 0.025, 0.032], rim: [0.18, 0.19, 0.2], stars: 0.45, cloud: 0.95, lift: 2.2, power: 0.4, light: [0.82, 0.86, 0.94], fog: 0.0019 },
  storm: { moon: [0.52, 0.55, 0.64], size: 0.04, halo: [0.28, 0.32, 0.44], zenith: [0.013, 0.014, 0.02], rim: [0.075, 0.075, 0.09], stars: 0.15, cloud: 1.6, lift: 2.6, power: 0.32, light: [0.7, 0.75, 0.9], fog: 0.0011 },
  dusk: { moon: [1, 0.52, 0.2], size: 0.085, halo: [1, 0.38, 0.13], zenith: [0.02, 0.022, 0.048], rim: [0.34, 0.15, 0.085], stars: 0.35, cloud: 0.75, lift: 1.5, power: 0.62, light: [1, 0.68, 0.46], fog: 0.00075 },
}

/**
 * A night sky: a gradient from the zenith to the rim, stars thickening into
 * one band across it, cloud lit from the side the moon is on, and the moon
 * itself as a disc with its seas and a limb that falls away. It is built to
 * the same layout as `sky`, so everything else can use it unchanged.
 */
export function night(name, dir, { width = 1024 } = {}) {
  const k = MOODS[name] ?? MOODS.moonlight
  const height = width / 2
  const data = new Float32Array(width * height * 4)
  const size = k.size
  const lit = []
  for (let j = 0, p = 0; j < height; j++) {
    const phi = ((j + 0.5) / height - 0.5) * Math.PI
    const y = Math.sin(phi), r = Math.cos(phi)
    for (let i = 0; i < width; i++, p += 4) {
      const a = ((i + 0.5) / width - 0.5) * 2 * Math.PI
      const x = r * Math.cos(a), z = r * Math.sin(a)
      const up = Math.max(0, y)
      const low = Math.exp(-up * 3.4)
      let R = mix(k.zenith[0], k.rim[0], low)
      let G = mix(k.zenith[1], k.rim[1], low)
      let B = mix(k.zenith[2], k.rim[2], low)
      // Stars, thickest along one band of the sky and thinnest at the rim.
      if (y > -0.02) {
        const band = Math.exp(-Math.pow((x * 0.42 + y * 0.66 - z * 0.62) * 3.4, 2))
        const s = hash(i * 1.37 + 0.5, j * 2.11 + 0.5)
        const many = 0.0012 * k.stars * r * (1 + 2.2 * band) * Math.min(1, y * 7 + 0.1)
        if (s > 1 - many) {
          const b = (0.2 + 4.5 * Math.pow(hash(j + 0.3, i + 0.7), 9)) * k.stars
          const warm = hash(i + 9.1, j + 3.7)
          R += b * (0.72 + 0.38 * warm)
          G += b * 0.88
          B += b * (1.18 - 0.42 * warm)
        }
        const dust = band * Math.pow(cloud(x * 5 + 8, y * 5 + z * 4 + 8), 2) * 0.05 * k.stars
        R += dust * 0.9
        G += dust * 0.95
        B += dust
      }
      const cg = Math.min(1, Math.max(-1, x * dir.x + y * dir.y + z * dir.z))
      const off = Math.acos(cg)
      // The halo the moon wears, and the cloud it shines through.
      const halo = Math.exp(-off * 3.2) * 0.34 + Math.exp(-off * 16) * 0.5
      R += k.halo[0] * halo
      G += k.halo[1] * halo
      B += k.halo[2] * halo
      if (y > 0.005) {
        const q = 1 / (y + 0.1)
        const c = cloud(x * q * 1.1 + 3.1, z * q * 2.1 + 1.7)
        const d = Math.min(1, Math.max(0, (c - 0.52 + 0.14 * (k.cloud - 1)) * 3.2 * k.cloud)) * Math.min(1, y * 6)
        const edge = 0.1 + 0.95 * Math.pow(Math.max(0, cg), 5)
        R = mix(R, k.halo[0] * edge * 0.5 + k.zenith[0], d)
        G = mix(G, k.halo[1] * edge * 0.5 + k.zenith[1], d)
        B = mix(B, k.halo[2] * edge * 0.5 + k.zenith[2], d)
      }
      if (off < size) {
        // The disc: seas in blotches, and a rim that falls away.
        const t = off / size
        const limb = 0.52 + 0.48 * Math.sqrt(Math.max(0, 1 - t * t))
        const nx = x - dir.x * cg, ny = y - dir.y * cg, nz = z - dir.z * cg
        const sea = step(0.47, 0.6, cloud3(nx * 26 + 7, ny * 26 + 7, nz * 26 + 7, 4))
        const face = limb * (1 - 0.42 * sea) * 2.6
        R = k.moon[0] * face
        G = k.moon[1] * face
        B = k.moon[2] * face
        lit.push([p, r])
      }
      if (y < 0) {
        const t = Math.min(1, Math.max(0, -y - 0.1) * 7)
        R = mix(R, k.rim[0] * 0.3, t)
        G = mix(G, k.rim[1] * 0.3, t)
        B = mix(B, k.rim[2] * 0.3, t)
      }
      data[p] = R
      data[p + 1] = G
      data[p + 2] = B
      data[p + 3] = 1
    }
  }
  const t = new THREE.DataTexture(data, width, height, THREE.RGBAFormat, THREE.FloatType)
  t.mapping = THREE.EquirectangularReflectionMapping
  t.minFilter = t.magFilter = THREE.LinearFilter
  t.wrapS = THREE.RepeatWrapping
  t.needsUpdate = true
  t.userData = { sun: k.light, low: 0, night: k, lift: k.lift }
  return t
}

const noise3 = (x, y, z) => {
  const i = Math.floor(x), j = Math.floor(y), k = Math.floor(z)
  let u = x - i, v = y - j, w = z - k
  u = u * u * (3 - 2 * u)
  v = v * v * (3 - 2 * v)
  w = w * w * (3 - 2 * w)
  const h = (a, b, c) => {
    let n = Math.imul(i + a, 374761393) ^ Math.imul(j + b, 668265263) ^ Math.imul(k + c, 1274126177)
    n = Math.imul(n ^ (n >>> 13), 1103515245)
    return ((n ^ (n >>> 16)) >>> 0) / 4294967296
  }
  return mix(mix(mix(h(0, 0, 0), h(1, 0, 0), u), mix(h(0, 1, 0), h(1, 1, 0), u), v), mix(mix(h(0, 0, 1), h(1, 0, 1), u), mix(h(0, 1, 1), h(1, 1, 1), u), v), w)
}
const cloud3 = (x, y, z, n = 6) => {
  let s = 0
  let k = 0.5
  for (let i = 0; i < n; i++) {
    s += k * noise3(x, y, z)
    x = x * 2.03 + 11
    y = y * 2.03 + 7
    z = z * 2.03 + 5
    k *= 0.5
  }
  return s
}

/**
 * The sky away from Earth: `orbit` with the planet below, `Moon` with it far
 * off, or `Mars` with its dust. Same sunlight and same texture layout.
 */
export function heavens(kind, dir, { disc = false, width = 2048 } = {}) {
  const height = width / 2
  const data = new Float32Array(width * height * 4)
  const mars = kind === 'Mars'
  const low = mars ? 0.35 : 0
  const sun = mars ? [1, 0.86, 0.7] : [1, 0.98, 0.95]
  // The planet, as seen: where its middle is, and how wide it looks.
  const c = new THREE.Vector3(...(kind === 'orbit' ? [0.42, -0.72, -0.62] : [0.5, 0.3, -0.8])).normalize()
  const wide = kind === 'orbit' ? 0.86 : 0.05
  const D = 1 / Math.sin(wide)
  const soil = mars ? [0.3, 0.155, 0.085] : [0.2, 0.2, 0.2]
  const spots = []
  const size = 0.0075
  for (let j = 0, k = 0; j < height; j++) {
    const phi = ((j + 0.5) / height - 0.5) * Math.PI
    const y = Math.sin(phi), r = Math.cos(phi)
    for (let i = 0; i < width; i++, k += 4) {
      const a = ((i + 0.5) / width - 0.5) * 2 * Math.PI
      const x = r * Math.cos(a), z = r * Math.sin(a)
      const cg = Math.min(1, Math.max(-1, x * dir.x + y * dir.y + z * dir.z))
      let R = 0, G = 0, B = 0
      if (mars) {
        // Dust scatters red forward and leaves blue around the sun.
        const haze = 0.42 + 0.5 * Math.exp(-Math.max(0, y) * 3.2)
        const near = Math.pow(Math.max(0, cg), 24)
        R = haze * 0.78 + near * 0.35
        G = haze * 0.56 + near * 0.5
        B = haze * 0.38 + near * 0.72
      } else {
        const s = hash(i * 1.37 + 0.5, j * 2.11 + 0.5)
        // Fewer texels near the poles, where they crowd together.
        if (s > 1 - 0.0016 * r) {
          const b = 0.25 + 5 * Math.pow(hash(j + 0.3, i + 0.7), 9)
          const warm = hash(i + 9.1, j + 3.7)
          R = b * (0.75 + 0.35 * warm)
          G = b * 0.88
          B = b * (1.15 - 0.4 * warm)
        }
        const band = Math.exp(-Math.pow((x * 0.5 + y * 0.62 - z * 0.6) * 4.2, 2))
        const dust = band * Math.pow(cloud(x * 5 + 8, y * 5 + z * 4 + 8), 2) * 0.1
        R += dust
        G += dust * 0.9
        B += dust * 0.95
        const q = x * c.x + y * c.y + z * c.z
        const off = Math.acos(Math.min(1, Math.max(-1, q))) - wide
        if (off < 0) {
          const b = D * q
          const t = b - Math.sqrt(Math.max(0, 1 - D * D + b * b))
          const nx = x * t - c.x * D, ny = y * t - c.y * D, nz = z * t - c.z * D
          const day = step(-0.08, 0.35, nx * dir.x + ny * dir.y + nz * dir.z)
          const f = kind === 'orbit' ? 1 : 0.6
          const land = step(0.5, 0.56, cloud3(nx * 2.6 * f + 20, ny * 2.6 * f + 20, nz * 2.6 * f + 20))
          const dry = cloud3(nx * 8 + 40, ny * 8 + 40, nz * 8 + 40, 4)
          const w = cloud3(nx * 5 + 1.6 * cloud3(nx * 3 + 9, ny * 3 + 9, nz * 3 + 9, 3) + 60, ny * 9 + 60, nz * 5 + 60, 7)
          const white = step(0.47, 0.68, w)
          const rim = Math.pow(1 - Math.max(0, -(nx * x + ny * y + nz * z)), 3)
          R = mix(mix(0.012, mix(0.09, 0.32, dry), land), 0.92, white)
          G = mix(mix(0.05, mix(0.13, 0.25, dry), land), 0.94, white)
          B = mix(mix(0.16, mix(0.05, 0.13, dry), land), 0.97, white)
          R = mix(R, 0.3, rim * 0.8) * day * 0.95
          G = mix(G, 0.55, rim * 0.8) * day * 0.95
          B = mix(B, 1.05, rim * 0.8) * day * 0.95
        } else if (kind === 'orbit') {
          const lit = step(-0.35, 0.5, (x - c.x * q) * dir.x + (y - c.y * q) * dir.y + (z - c.z * q) * dir.z)
          const glow = Math.exp(-off * 42) * lit
          R += glow * 0.16
          G += glow * 0.42
          B += glow * 1.05
        }
      }
      if (kind !== 'orbit' && y < 0) {
        const t = Math.min(1, -y * 30)
        const e = 0.3 + 0.9 * dir.y
        R = mix(R, soil[0] * e, t)
        G = mix(G, soil[1] * e, t)
        B = mix(B, soil[2] * e, t)
      }
      if (cg > Math.cos(size)) spots.push([k, r])
      data[k] = R
      data[k + 1] = G
      data[k + 2] = B
      data[k + 3] = 1
    }
  }
  const solid = spots.reduce((a, [, r]) => a + r, 0) * ((Math.PI / height) * ((2 * Math.PI) / width))
  const lit = disc ? (SUN * (1 - 0.6 * low)) / solid : 6
  for (const [k] of spots) for (let q = 0; q < 3; q++) data[k + q] += lit * sun[q]
  const t = new THREE.DataTexture(data, width, height, THREE.RGBAFormat, THREE.FloatType)
  t.mapping = THREE.EquirectangularReflectionMapping
  t.minFilter = t.magFilter = THREE.LinearFilter
  t.wrapS = THREE.RepeatWrapping
  t.needsUpdate = true
  t.userData = { sun, low }
  return t
}
