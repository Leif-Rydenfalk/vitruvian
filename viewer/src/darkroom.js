// Turns measured light into a picture, as a camera and its film would.

const CURVE = 4096
const film = new Uint8Array(CURVE + 1)
// Filmic contrast (Narkowicz's fit of the ACES curve), then sRGB.
for (let i = 0; i <= CURVE; i++) {
  const x = 12 * (i / CURVE) ** 2.4
  const y = Math.min(1, (x * (2.51 * x + 0.03)) / (x * (2.43 * x + 0.59) + 0.14))
  film[i] = 255 * (y <= 0.0031308 ? 12.92 * y : 1.055 * y ** (1 / 2.4) - 0.055) + 0.5
}
const GAMMA = 1 / 2.4
const tone = v => film[Math.min(CURVE, ((v / 12) ** GAMMA * CURVE) | 0)]

/** Small blurred copy of the bright parts, for the glow of a lens. */
function glow(light, w, h, gain) {
  const k = 8, gw = Math.ceil(w / k), gh = Math.ceil(h / k)
  let a = new Float32Array(gw * gh * 3), b = new Float32Array(gw * gh * 3)
  for (let y = 0; y < h; y++) {
    for (let x = 0; x < w; x++) {
      const i = (y * w + x) * 4, o = (((y / k) | 0) * gw + ((x / k) | 0)) * 3
      for (let c = 0; c < 3; c++) a[o + c] += Math.min(14, Math.max(0, light[i + c] * gain - 1)) / (k * k)
    }
  }
  for (let pass = 0; pass < 3; pass++) {
    for (const [sx, sy] of [[1, 0], [0, 1]]) {
      const r = 3 + pass * 3
      for (let y = 0; y < gh; y++) {
        for (let x = 0; x < gw; x++) {
          for (let c = 0; c < 3; c++) {
            let s = 0
            for (let d = -r; d <= r; d++) {
              const u = Math.min(gw - 1, Math.max(0, x + d * sx)), v = Math.min(gh - 1, Math.max(0, y + d * sy))
              s += a[(v * gw + u) * 3 + c]
            }
            b[(y * gw + x) * 3 + c] = s / (2 * r + 1)
          }
        }
      }
      ;[a, b] = [b, a]
    }
  }
  return { a, gw, gh, k }
}

/** `light` is linear RGBA. Returns picture data. */
export function develop(light, w, h) {
  // The meter: mean log light, the middle counting most, highlights capped.
  let sum = 0, all = 0, mr = 0, mg = 0, mb = 0
  for (let y = 0; y < h; y += 3) {
    for (let x = 0; x < w; x += 3) {
      const i = (y * w + x) * 4, u = x / w - 0.5, v = y / h - 0.5
      const k = 1.25 - 1.8 * (u * u + v * v)
      const l = 0.2126 * light[i] + 0.7152 * light[i + 1] + 0.0722 * light[i + 2]
      sum += k * Math.log(Math.min(60, Math.max(0.0008, l)))
      all += k
      const q = k / (l + 0.02)
      mr += q * light[i]
      mg += q * light[i + 1]
      mb += q * light[i + 2]
    }
  }
  const gain = Math.min(60, Math.max(0.1, 0.23 / Math.exp(sum / all)))
  // Eyes adapt to most of a colour cast, though not to all of it.
  const mid = (mr + mg + mb) / 3
  const part = v => Math.min(1.35, Math.max(0.74, (mid / v) ** 0.5)) * gain
  const gr = part(mr), gg = part(mg), gb = part(mb)
  const { a, gw, gh, k } = glow(light, w, h, gain)
  const out = new ImageData(w, h)
  const d = out.data
  for (let y = 0; y < h; y++) {
    const v = y / h - 0.5
    const fy = Math.min(gh - 1.001, Math.max(0, y / k - 0.5)), y0 = fy | 0, ty = fy - y0
    for (let x = 0; x < w; x++) {
      const i = (y * w + x) * 4, u = x / w - 0.5
      const dim = 1 - 0.34 * (u * u + v * v)
      const fx = Math.min(gw - 1.001, Math.max(0, x / k - 0.5)), x0 = fx | 0, tx = fx - x0
      const o = (y0 * gw + x0) * 3, n = o + gw * 3
      const halo = c => (a[o + c] * (1 - tx) + a[o + 3 + c] * tx) * (1 - ty) + (a[n + c] * (1 - tx) + a[n + 3 + c] * tx) * ty
      const r = Math.max(0, light[i] * gr + 0.07 * halo(0)) * dim, g = Math.max(0, light[i + 1] * gg + 0.07 * halo(1)) * dim, b = Math.max(0, light[i + 2] * gb + 0.07 * halo(2)) * dim
      // Bright colours wash out towards white, as on film.
      const l = 0.2126 * r + 0.7152 * g + 0.0722 * b, t = Math.min(0.75, l * 0.055)
      d[i] = tone(r + (l - r) * t)
      d[i + 1] = tone(g + (l - g) * t)
      d[i + 2] = tone(b + (l - b) * t)
      d[i + 3] = 255
    }
  }
  return out
}
