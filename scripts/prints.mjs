// Prints a fingerprint of every type from the WebAssembly build, in the same
// form as `vitruvian prints`, so that the builds can be compared.
import { readFile } from 'node:fs/promises'
import { loadCore } from '../viewer/src/core.js'

const core = await loadCore(await readFile(process.argv[2]))
for (const { id } of core.catalogue.entries) {
  const m = core.build({ kind: id, seed: 1 })
  console.log(id, m.fingerprint, `triangles=${m.triangles}`)
}
