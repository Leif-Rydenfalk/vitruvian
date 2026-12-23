import * as THREE from 'three'

// How each material looks up close. `p` picks a pattern in the shader, and
// `s` is its size in metres.
const LOOK = {
  stone: { p: 1, s: [0.75, 0.36], r: 0.95 }, limestone: { p: 1, s: [1.3, 0.55], r: 0.85 },
  marble: { p: 1, s: [1.9, 0.9], r: 0.45 }, brick: { p: 1, s: [0.225, 0.075], r: 0.92 },
  mudbrick: { p: 0, s: [1, 1], r: 1 }, concrete: { p: 1, s: [2.4, 1.2], r: 0.9 },
  timber: { p: 2, s: [0.16, 3], r: 0.8 }, 'dark timber': { p: 0, s: [1, 1], r: 0.75 },
  thatch: { p: 4, s: [0.05, 0.4], r: 1 }, 'clay tile': { p: 3, s: [0.24, 0.32], r: 0.85 },
  slate: { p: 3, s: [0.28, 0.24], r: 0.6 }, 'glazed tile': { p: 3, s: [0.26, 0.3], r: 0.25 },
  gold: { p: 3, s: [0.26, 0.3], r: 0.3 }, 'wood floor': { p: 2, s: [0.14, 1.6], r: 0.6 },
  'stone floor': { p: 1, s: [0.9, 0.9], r: 0.6 }, paving: { p: 1, s: [0.9, 0.6], r: 0.95 },
  steel: { p: 0, s: [1, 1], r: 0.35, m: 0.7 }, bronze: { p: 0, s: [1, 1], r: 0.4, m: 0.7 },
  grass: { p: 5, s: [1, 1], r: 1 }, earth: { p: 5, s: [1, 1], r: 1 }, crop: { p: 4, s: [0.7, 1], r: 1 },
  leaf: { p: 5, s: [1, 1], r: 1 }, snow: { p: 1, s: [0.9, 0.45], r: 0.8 }, water: { p: 0, s: [1, 1], r: 0.08, m: 0.1 },
}

const HEAD = /* glsl */ `
varying vec3 vAt; varying vec3 vFlat; varying float vTint;
`
const PATTERN = /* glsl */ `
float hash21(vec2 p) { p = fract(p * vec2(123.34, 456.21)); p += dot(p, p + 45.32); return fract(p.x * p.y); }
float soft(vec2 p) {
  vec2 i = floor(p), f = fract(p); f = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash21(i), hash21(i + vec2(1, 0)), f.x), mix(hash21(i + vec2(0, 1)), hash21(i + vec2(1, 1)), f.x), f.y);
}
// Shade of a course pattern: joints fade out before they can shimmer.
float pattern(vec3 at, vec3 n) {
  vec3 q = abs(n);
  vec2 uv = q.z > 0.92 ? at.xy : vec2(dot(at.xy, normalize(vec2(-n.y, n.x) + 1e-5)), at.z / max(sqrt(1.0 - n.z * n.z), 0.2));
  float grain = 0.93 + 0.14 * soft(uv * 1.7) * 0.6 + 0.06 * soft(uv * 9.0);
  if (uPattern < 0.5) return grain;
  if (uPattern > 4.5) return 0.78 + 0.3 * soft(at.xy * 0.35) + 0.18 * soft(at.xy * 3.1 + at.z);
  vec2 c = uv / uSize;
  float far = clamp(1.4 - 3.0 * max(fwidth(c.x), fwidth(c.y)), 0.0, 1.0);
  if (uPattern > 3.5) return grain * mix(1.0, 0.8 + 0.34 * hash21(floor(vec2(c.x, 1.0))) , far) * (0.94 + 0.1 * fract(uv.y / 0.45));
  float row = floor(c.y);
  if (uPattern > 1.5 && uPattern < 2.5) {
    float board = floor(c.x), g = fract(c.x);
    float gap = smoothstep(0.0, 0.05, g) * smoothstep(1.0, 0.95, g);
    return grain * mix(1.0, (0.86 + 0.24 * hash21(vec2(board, floor(c.y + board * 0.37)))) * mix(0.55, 1.0, gap), far);
  }
  c.x += 0.5 * mod(row, 2.0);
  vec2 f = fract(c); float id = hash21(vec2(floor(c.x), row));
  if (uPattern > 2.5) return grain * mix(1.0, (0.82 + 0.26 * id) * mix(0.55, 1.08, smoothstep(0.0, 0.3, f.y)) * (0.8 + 0.25 * sin(f.x * 3.14159)), far);
  vec2 w = vec2(0.012) / uSize;
  float joint = smoothstep(0.0, w.x, f.x) * smoothstep(1.0, 1.0 - w.x, f.x) * smoothstep(0.0, w.y, f.y) * smoothstep(1.0, 1.0 - w.y, f.y);
  return grain * mix(1.0, (0.88 + 0.2 * id) * mix(0.72, 1.0, joint), far);
}
`

export function makeMaterials(table) {
  return table.map(([name, rgb]) => {
    const look = LOOK[name] ?? { p: 0, s: [1, 1], r: 0.85 }
    const glass = name === 'glass'
    const mat = new THREE.MeshStandardMaterial({
      name, color: rgb, roughness: glass ? 0.06 : look.r, metalness: glass ? 0.25 : look.m ?? 0,
      side: THREE.DoubleSide, transparent: glass, opacity: glass ? 0.46 : 1, depthWrite: !glass, envMapIntensity: glass ? 1.6 : 1,
    })
    mat.userData.uniforms = { uPattern: { value: look.p }, uSize: { value: new THREE.Vector2(...look.s) } }
    mat.onBeforeCompile = sh => {
      Object.assign(sh.uniforms, mat.userData.uniforms)
      sh.vertexShader = 'attribute float tint;' + HEAD + sh.vertexShader.replace('#include <begin_vertex>',
        '#include <begin_vertex>\n vAt = position; vFlat = normal; vTint = tint;')
      sh.fragmentShader = HEAD + 'uniform float uPattern; uniform vec2 uSize;' + PATTERN + sh.fragmentShader
        .replace('#include <color_fragment>', '#include <color_fragment>\n diffuseColor.rgb *= pattern(vAt, normalize(vFlat)) * (1.0 + vTint * vec3(0.26, 0.2, 0.13));')
    }
    return mat
  })
}
