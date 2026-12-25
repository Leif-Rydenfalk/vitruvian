// The only file that touches the WebAssembly core. It knows nothing of three.js.

export async function loadCore(bytes) {
  const { instance } = await WebAssembly.instantiate(bytes, {})
  const x = instance.exports
  const text = n => new TextDecoder().decode(new Uint8Array(x.memory.buffer, x.output(), n))
  const catalogue = JSON.parse(text(x.catalogue_json()))

  return {
    catalogue,
    /** Builds `{kind, style, seed, floors, width}` and returns the scene. */
    build(spec) {
      const request = new TextEncoder().encode(Object.entries(spec).map(([k, v]) => `${k}=${v}`).join(';'))
      // Making room may move the memory, so it comes first.
      const at = x.input(request.length)
      new Uint8Array(x.memory.buffer, at, request.length).set(request)
      const n = x.build()
      if (!n) throw new Error(`Unknown type: ${spec.kind}`)
      const scene = JSON.parse(text(n))
      scene.meshes = catalogue.materials.map((_, m) => {
        const count = x.vertices(m)
        const light = count && x.lights(m)
        return count && {
          ...(light && { lit: new Uint8Array(x.memory.buffer, light, count * 3).slice() }),
          position: new Float32Array(x.memory.buffer, x.positions(m), count * 3).slice(),
          normal: new Int8Array(x.memory.buffer, x.normals(m), count * 4).slice(),
        }
      })
      return scene
    },
    /** Has the inspector walk through the last design. Gives its facts, with the verdict. */
    inspect: () => JSON.parse(text(x.inspect())),
    obj: () => text(x.export_as(0, 0)),
    ifc: () => text(x.export_as(1, 0)),
    plan: storey => text(x.export_as(2, storey)),
    mtl: () => text(x.export_as(3, 0)),
    living: () => JSON.parse(text(x.export_as(12, 0))),
    /** The bytes of an export, by the number that the core gives it. */
    file(kind) {
      const n = x.export_as(kind, 0)
      return new Uint8Array(x.memory.buffer, x.output(), n).slice()
    },
  }
}
