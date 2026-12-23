// Builds on real lots: every lot of data/*.json, or one in `of`, goes through
// the engine, and the finished building is measured against its district.
//   node scripts/land.mjs core.wasm out.json [part of]
import fs from 'node:fs'
import { loadCore } from '../viewer/src/core.js'

const [wasm, out, part = '0', of = '1'] = process.argv.slice(2)
const core = await loadCore(fs.readFileSync(wasm))
const outline = l => l[7].join('_')
const rows = []
let n = 0
for (const f of fs.readdirSync('data').filter(f => f.endsWith('.json')).sort()) {
  const d = JSON.parse(fs.readFileSync(`data/${f}`))
  for (const l of d.lots) {
    if (n++ % +of !== +part) continue
    const ask = { kind: 'city-lot', seed: String(l[0] % 1000 + 1), parts: `${l[1].replaceAll('/', '|')}~${outline(l)}` }
    const t = performance.now()
    let m
    try { m = core.build(ask) } catch (e) { rows.push([f, l[0], l[1], l[2], 'crash', String(e).slice(0, 90)]); continue }
    const fact = k => m.facts.find(x => x[0] === k)?.[1] ?? ''
    const bad = m.checks.filter(c => c.failed)
    const state = fact('Not built') ? 'open' : bad.length ? 'fails' : 'passes'
    rows.push([f, l[0], l[1], l[2], state, state === 'open' ? fact('Not built') : state === 'fails' ? bad.map(c => `${c.rule} ${c.worst}`).join('; ') : fact('New building'), Math.round(performance.now() - t), m.checks.reduce((a, c) => a + c.tested, 0), l[3] === 11, l[5], +fact('Homes') || 0])
  }
}
fs.writeFileSync(out, JSON.stringify(rows))
const count = {}
for (const r of rows) count[r[4]] = (count[r[4]] ?? 0) + 1
console.log(count)
const why = {}
for (const r of rows) if (r[4] !== 'passes') for (const w of String(r[5]).split('; ')) { const k = r[4] + ': ' + w.replace(/ [\d.e-]+$/, ''); why[k] = (why[k] ?? 0) + 1 }
console.log(Object.entries(why).sort((a, b) => b[1] - a[1]).slice(0, 25))
