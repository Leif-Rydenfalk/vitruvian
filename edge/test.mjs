// Runs the worker with a real core: node edge/test.mjs <core.wasm>
import fs from 'node:fs'
import assert from 'node:assert/strict'
import { registerHooks } from 'node:module'

const file = process.argv[2]
globalThis.CORE = new WebAssembly.Module(fs.readFileSync(file))
registerHooks({
  resolve: (s, c, next) => (s === './core.wasm' ? { url: 'core:wasm', shortCircuit: true, format: 'module' } : next(s, c)),
  load: (u, c, next) => (u === 'core:wasm' ? { source: 'export default globalThis.CORE', format: 'module', shortCircuit: true } : next(u, c)),
})
const { default: worker } = await import('./worker.js')
const env = { LIMIT: { limit: async () => ({ success: true }) }, ASSETS: { fetch: async r => new Response(new URL(r.url).pathname) } }
const go = (path, init) => worker.fetch(new Request(`https://ce-net.com${path}`, init), env)
const call = async (method, params, id = 1) => (await go('/vitruvian/mcp', { method: 'POST', body: JSON.stringify({ jsonrpc: '2.0', id, method, params }) })).json()
const tool = async (name, args) => (await call('tools/call', { name, arguments: args })).result
const read = r => JSON.parse(r.content[0].text)

assert.equal((await call('initialize', { protocolVersion: '2025-06-18' })).result.serverInfo.name, 'vitruvian')
assert.equal((await call('tools/list')).result.tools.length, 4)
assert.equal((await go('/vitruvian/mcp', { method: 'POST', body: '{"jsonrpc":"2.0","method":"notifications/initialized"}' })).status, 202)
assert.equal((await go('/vitruvian/mcp', { method: 'POST', body: '{' })).status, 400)
assert.equal((await go('/vitruvian')).status, 301)
assert.equal(await (await go('/vitruvian/assets/a.js')).text(), '/assets/a.js')
assert.ok(read(await tool('catalogue', {})).kinds.length > 40)
assert.ok((await tool('catalogue', { group: 'nothing' })).isError)
for (const kind of read(await tool('catalogue', {})).kinds) {
  const t = performance.now()
  const d = read(await tool('design', { kind: kind.id }))
  assert.ok(d.facts.Height, kind.id)
  const ms = performance.now() - t
  if (ms > 2500) console.log(kind.id, Math.round(ms), 'ms')
}
const two = [read(await tool('design', { kind: 'house', seed: 7 })), read(await tool('design', { kind: 'house', seed: 7 }))]
assert.deepEqual(two[0], two[1])
assert.equal(read(await tool('ideas', { kind: 'tower', count: 3 })).length, 3)
assert.ok(read(await tool('living', { kind: 'house' })).people.length > 0)
for (const bad of [{ kind: 'castle;x' }, { kind: 'house', seed: -1 }, { kind: 'house', seed: 1.5 }, { kind: 'house', moves: 'a;kind=b' }, { kind: 'house', rooms: 'x'.repeat(700) }]) assert.ok((await tool('design', bad)).isError, JSON.stringify(bad))
for (const f of ['obj', 'ifc', 'svg', 'dxf', 'stl', 'usda', 'gbxml', 'cityjson', 'rooms', 'quantities', 'structure', 'report', 'living']) {
  const r = await go(`/vitruvian/api/file?kind=house&seed=2&format=${f}`)
  const n = (await r.arrayBuffer()).byteLength
  assert.ok(r.status === 200 && n > 100, f)
}
assert.equal((await go('/vitruvian/api/file?kind=house&format=toString')).status, 400)
assert.equal((await go('/vitruvian/api/constructor')).status, 404)
const merged = read(await tool('design', { kind: 'merged', parts: 'castle*1,villa*1~make*4~light*3', seed: 3 }))
assert.ok(merged.merged.length > 15 && merged.checks.failed.length === 0)
const grown = read(await tool('design', { kind: 'art-tower', parts: 'gherkin,coral', moves: 'graft', seed: 4 }))
assert.ok(grown.merged.length > 5 && grown.checks.failed.length === 0)
const ruled = performance.now()
assert.equal(read(await tool('design', { kind: 'tower', rules: 'height<180,height>140,exits>=2' })).asked.length, 3)
console.log('rules', Math.round(performance.now() - ruled), 'ms')
console.log('worker ok')
