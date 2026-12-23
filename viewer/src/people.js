import * as THREE from 'three'
import { mergeGeometries } from 'three/addons/utils/BufferGeometryUtils.js'

const COATS = [0xb5452f, 0x2f5d8a, 0xd9a23b, 0x4f7a4a, 0x7a4a78, 0xc97b63, 0x3d8c8c, 0x8a6d4b, 0x5b5f97, 0xa33b5a, 0x6a8f3c]
const part = (g, x, y, z) => g.toNonIndexed().translate(x, y, z)

/** People who walk through a day that the core has worked out. */
export class People {
  constructor(list) {
    this.list = list
    this.root = new THREE.Group()
    const body = mergeGeometries([
      part(new THREE.CapsuleGeometry(0.19, 0.42, 4, 12).rotateX(Math.PI / 2), 0, 0, 1.13),
      part(new THREE.CapsuleGeometry(0.085, 0.66, 3, 8).rotateX(Math.PI / 2), -0.1, 0, 0.42),
      part(new THREE.CapsuleGeometry(0.085, 0.66, 3, 8).rotateX(Math.PI / 2), 0.1, 0, 0.42),
    ])
    const head = part(new THREE.SphereGeometry(0.125, 16, 12), 0, 0, 1.63)
    const skin = new THREE.MeshStandardMaterial({ color: 0xb98a6a, roughness: 0.7 })
    this.figures = list.map((p, i) => {
      const color = COATS[i % COATS.length]
      const g = new THREE.Group()
      const coat = new THREE.Mesh(body, new THREE.MeshStandardMaterial({ color, roughness: 0.85 }))
      coat.castShadow = true
      g.add(coat, new THREE.Mesh(head, skin))
      g.userData.color = `#${color.toString(16).padStart(6, '0')}`
      this.root.add(g)
      return g
    })
    this.body = body
    this.head = head
  }

  /** Puts everyone where they are at a second of the day. */
  at(t) {
    this.list.forEach(({ line }, i) => {
      let lo = 0
      let hi = line.length / 4 - 1
      while (lo < hi) {
        const k = (lo + hi + 1) >> 1
        if (line[k * 4] <= t) lo = k
        else hi = k - 1
      }
      const a = lo * 4
      const b = Math.min(a + 4, line.length - 4)
      const k = line[b] > line[a] ? Math.min(1, (t - line[a]) / (line[b] - line[a])) : 0
      const g = this.figures[i]
      g.position.set(...[1, 2, 3].map(j => line[a + j] + (line[b + j] - line[a + j]) * k))
      const x = line[b + 1] - line[a + 1]
      const y = line[b + 2] - line[a + 2]
      if (Math.hypot(x, y) > 0.05) g.rotation.z = Math.atan2(y, x) - Math.PI / 2
    })
  }

  /** What someone is doing at a second of the day. */
  doing(i, t) {
    return this.list[i].acts.findLast(a => a[0] <= t) ?? this.list[i].acts[0]
  }

  dispose() {
    this.body.dispose()
    this.head.dispose()
  }
}
