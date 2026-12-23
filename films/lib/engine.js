// The engine for films: real buildings from the real core, as three.js groups.
import * as THREE from 'three'
import { loadCore } from '../../viewer/src/core.js'

let core
export async function open() {
  core ??= await loadCore(await (await fetch('/core.wasm')).arrayBuffer())
  return core
}
const CLEAR = new Set(['glass', 'glazing', 'water'])
/** The data of a building: facts, checks, rooms, `merged` (how the rules argued) and meshes. */
export const data = async spec => (await open()).build(spec)
/**
 * Builds `{kind, seed, parts, moves, floors, width}` into a group, Y up, on the ground at the origin.
 * `group.userData.parts` lists the meshes with `userData.name` (the material's name) for own materials,
 * and `group.userData.model` holds the facts, checks and merged rules. `box` is its bounding box.
 */
export async function building(spec, { shadow = true } = {}) {
  const c = await open()
  const model = c.build(spec)
  const group = new THREE.Group()
  const turned = new THREE.Group()
  turned.rotation.x = -Math.PI / 2
  group.add(turned)
  const parts = []
  model.meshes.forEach((d, i) => {
    if (!d) return
    const { name, color } = c.catalogue.materials[i]
    const g = new THREE.BufferGeometry()
    g.setAttribute('position', new THREE.BufferAttribute(d.position, 3))
    g.setAttribute('normal', new THREE.BufferAttribute(d.normal, 4, true))
    const clear = CLEAR.has(name)
    const mat = new THREE.MeshStandardMaterial({ color, side: THREE.DoubleSide, roughness: clear ? 0.08 : /metal|steel|chrome|gold|bronze|titanium/.test(name) ? 0.35 : 0.85, metalness: /metal|steel|chrome|gold|bronze|titanium/.test(name) ? 0.85 : 0, transparent: name === 'glass', opacity: name === 'glass' ? 0.35 : 1 })
    if (name === 'lamp') mat.emissive = new THREE.Color(0xffd9a0), mat.emissiveIntensity = 3
    const mesh = new THREE.Mesh(g, mat)
    mesh.castShadow = shadow && !clear
    mesh.receiveShadow = shadow
    mesh.userData.name = name
    parts.push(mesh)
    turned.add(mesh)
  })
  const f = model.focus
  const box = f ? new THREE.Box3(new THREE.Vector3(f[0], f[2], -f[4]), new THREE.Vector3(f[3], f[5], -f[1])) : new THREE.Box3().setFromObject(group)
  group.userData = { model, parts, box }
  return group
}
/** Shows a building only up to a height, so that it can grow out of the ground. Needs renderer.localClippingEnabled. */
export function growTo(group, y) {
  group.userData.plane ??= new THREE.Plane(new THREE.Vector3(0, -1, 0), 0)
  group.userData.plane.constant = y
  for (const p of group.userData.parts) p.material.clippingPlanes = [group.userData.plane]
}
