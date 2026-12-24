// Serves the viewer, and lets any AI system or program use the generator:
// tools over MCP at /vitruvian/mcp and plain addresses under /vitruvian/api.
// The same WebAssembly core runs here, in the browser and in the tests.
import wasm from './core.wasm'

const HOME = 'https://ce-net.com/vitruvian/'
const PROTOCOLS = ['2025-06-18', '2025-03-26', '2024-11-05']
// What the core calls each export, its file ending and its media type.
const FORMATS = {
  obj: [0, 'obj', 'model/obj'],
  ifc: [1, 'ifc', 'application/x-step'],
  svg: [2, 'svg', 'image/svg+xml'],
  dxf: [4, 'dxf', 'image/vnd.dxf'],
  stl: [5, 'stl', 'model/stl'],
  usda: [6, 'usda', 'model/vnd.usda'],
  gbxml: [7, 'xml', 'application/xml'],
  cityjson: [8, 'city.json', 'application/city+json'],
  rooms: [9, 'rooms.csv', 'text/csv'],
  quantities: [10, 'quantities.csv', 'text/csv'],
  structure: [13, 'structure.csv', 'text/csv'],
  services: [14, 'services.csv', 'text/csv'],
  report: [11, 'html', 'text/html'],
  living: [12, 'living.json', 'application/json'],
}
const CORS = { 'access-control-allow-origin': '*', 'access-control-allow-methods': 'GET, POST, OPTIONS', 'access-control-allow-headers': 'content-type, accept, authorization, mcp-session-id, mcp-protocol-version' }

let core = null
let catalogue = null
const text = n => new TextDecoder().decode(new Uint8Array(core.memory.buffer, core.output(), n))
function open() {
  // Its memory only grows, so a large one makes way for a new one.
  if (!core || core.memory.buffer.byteLength > 50e6) core = new WebAssembly.Instance(wasm, {}).exports
  catalogue ??= JSON.parse(text(core.catalogue_json()))
  return core
}

class Wrong extends Error {}
const WORDS = ['style', 'shape', 'build', 'rooms', 'moves', 'climate', 'axis', 'parts']
const NUMBERS = ['seed', 'floors', 'width', 'beds', 'baths']
/** Reads a request from a tool call or an address, and refuses what is unknown. */
function read(a) {
  open()
  const spec = { kind: String(a.kind ?? 'house') }
  if (!catalogue.entries.some(e => e.id === spec.kind)) throw new Wrong(`Unknown kind "${spec.kind.slice(0, 40)}". The catalogue tool lists every kind.`)
  for (const k of NUMBERS) {
    if (a[k] === undefined || a[k] === null || a[k] === '') continue
    const n = Number(a[k])
    if (!Number.isSafeInteger(n) || n < 0) throw new Wrong(`${k} must be a whole number from 0`)
    spec[k] = n
  }
  for (const k of WORDS) {
    if (a[k] === undefined || a[k] === null || a[k] === '') continue
    const s = String(a[k])
    if (s.length > 600 || !/^[\w:,*/+.@~ -]*$/.test(s)) throw new Wrong(`${k} may hold letters, digits and : , * / + . @ ~ - and at most 600 characters`)
    spec[k] = s
  }
  if (a.rules) {
    const s = String(a.rules)
    if (s.length > 300 || !/^[\w.,<>=*% -]*$/.test(s)) throw new Wrong('rules may hold letters, digits and . , < > = * % - and at most 300 characters')
    spec.rules = s
  }
  spec.seed ??= 1
  return spec
}
function make(spec) {
  const x = open()
  const ask = new TextEncoder().encode(Object.entries(spec).map(([k, v]) => `${k}=${v}`).join(';'))
  // Making room may move the memory, so it comes first.
  const at = x.input(ask.length)
  new Uint8Array(x.memory.buffer, at, ask.length).set(ask)
  const n = x.build()
  if (!n) throw new Wrong(`Nothing was built for ${spec.kind}`)
  return JSON.parse(text(n))
}
const query = spec => new URLSearchParams(spec).toString()
function describe(spec, full) {
  const m = make(spec)
  // The inspector measures the finished model on its own.
  m.facts = JSON.parse(text(core.inspect()))
  const failed = m.checks.filter(c => c.failed)
  const out = {
    title: m.title,
    request: spec,
    view: `${HOME}#${query(spec)}`,
    facts: Object.fromEntries(m.facts),
    checks: { rules: m.checks.length, failed: failed.map(c => ({ rule: c.rule, failed: c.failed, tested: c.tested, worst: c.worst })) },
    fingerprint: m.fingerprint,
  }
  if (m.asked?.length) out.asked = m.asked
  if (m.merged?.length) out.merged = m.merged.map(d => ({ rule: d.rule, outcome: d.kind, result: d.result, measured: d.built || undefined, wishes: d.sides.map(([type, wish, why]) => ({ type, wish, why })) }))
  if (!full) return out
  out.checks.all = m.checks
  out.rooms = m.spaces
  out.storeys = m.storeys
  out.files = Object.fromEntries(Object.keys(FORMATS).map(f => [f, `${HOME}api/file?format=${f}&${query(spec)}`]))
  out.note = 'A design study with measured rules. The structure is a first sizing. A licensed engineer, a licensed architect and the authority must approve it before anything is built.'
  return out
}

const REQUEST = {
  kind: { type: 'string', description: 'What to build, by the id that the catalogue tool gives, such as house, estate, tower-twist, bridge, metropolis or composed' },
  seed: { type: 'integer', minimum: 0, description: 'Another number gives another design. The same request always gives the same design.' },
  floors: { type: 'integer', minimum: 0, description: 'Storeys, or whatever the catalogue says this dial means for the kind' },
  width: { type: 'integer', minimum: 0, description: 'Width in metres, or whatever the catalogue says this dial means' },
  beds: { type: 'integer', minimum: 0, description: 'Bedrooms, for houses' },
  baths: { type: 'integer', minimum: 0, description: 'Bathrooms, for houses' },
  rooms: { type: 'string', description: 'Rooms to add to a house with their size in m2, such as library:16,gym' },
  moves: { type: 'string', description: 'Design moves to keep, separated by commas, or one design number. The catalogue tool lists them by family.' },
  climate: { type: 'string', enum: ['cold', 'mild', 'dry'] },
  parts: { type: 'string', description: 'For kind composed: any kinds on lots of their own, such as estate*2,tower-twist:5,house/thatch+chalk. A colon gives a seed, a star a count, a slash some moves. For kind merged: two to six of house, castle, villa, school, monastery and hospital, whose rules merge into one building, such as castle*1,villa*2. A star gives a weight, and ~plan*2, ~form*2, ~light*3 or ~make*4 after a type weighs one chapter of its rules. For kind fusion: kinds with a place, such as castle@sky,temple-ionic@roof. For kind art-tower and art-town: works of art whose rules merge, from rose-window, whiplash, great-wave, starry-night, kiss, bones, coral, arabesque, circuit, speed, op-waves and nautilus; art-tower also takes real towers such as gherkin and turning-torso. There, moves names the way they merge: together, rise, sides, strands, patches, around or graft.' },
  rules: { type: 'string', description: 'Rules that the finished building has to keep, separated by commas, such as height<180,area>20000,exits>=2. The engine searches for a size that keeps them and reports each one.' },
}
const TOOLS = [
  { name: 'catalogue', description: 'Every kind of architecture that can be generated, its dials, and the design moves that combine into billions of designs.', inputSchema: { type: 'object', properties: { group: { type: 'string', description: 'Only this group, such as Houses, Towers, Space or Settlements' } } } },
  { name: 'design', description: 'Designs one building, bridge, city or space structure. Gives its rooms, sizes, rule checks, a link to look at it in 3D, and links to IFC, DXF, USD, gbXML, CityJSON, STL, OBJ, schedules and a report.', inputSchema: { type: 'object', properties: REQUEST, required: ['kind'] } },
  { name: 'ideas', description: 'Several designs for one request, each with key figures and a 3D link. Whatever is fixed in the request stays fixed.', inputSchema: { type: 'object', properties: { ...REQUEST, count: { type: 'integer', minimum: 1, maximum: 6 } }, required: ['kind'] } },
  { name: 'living', description: 'A simulated day in a house: who is where, when and what they do, along paths that the doors and stairs allow. Habits are assumed.', inputSchema: { type: 'object', properties: REQUEST, required: ['kind'] } },
].map(t => ({ ...t, annotations: { readOnlyHint: true, idempotentHint: true, openWorldHint: false } }))

const RUN = {
  catalogue({ group }) {
    open()
    const entries = catalogue.entries.filter(e => !group || e.group.toLowerCase() === String(group).toLowerCase())
    if (!entries.length) throw new Wrong(`No group "${String(group).slice(0, 40)}". Groups: ${[...new Set(catalogue.entries.map(e => e.group))].join(', ')}`)
    return {
      kinds: entries.map(e => ({ id: e.id, name: e.name, group: e.group, about: e.place, floors: e.floors, width: e.width })),
      dials: 'floors and width each give a meaning, a least, a most and a usual value',
      moves: { house: catalogue.house, ...Object.fromEntries(catalogue.grammars.map(g => [g.id, { designs: g.count, families: g.families }])) },
    }
  },
  design: a => describe(read(a), true),
  ideas(a) {
    const spec = read(a)
    const n = Math.min(6, Math.max(1, Number(a.count) || 4))
    return Array.from({ length: n }, (_, i) => describe({ ...spec, seed: spec.seed + i }, false))
  },
  living(a) {
    const spec = read(a)
    make(spec)
    const people = JSON.parse(text(core.export_as(12, 0)))
    if (!people.length) throw new Wrong('Nobody lives in this kind. Try house, luxury or estate.')
    const clock = t => new Date(t * 1000).toISOString().slice(11, 16)
    return { view: `${HOME}#${query(spec)}`, people: people.map(p => ({ name: p.name, walked_m: p.walked, day: p.acts.map(([t, what, where]) => `${clock(t)} ${what}, ${where}`) })), note: 'Habits are assumed. Paths follow the plan.' }
  },
}

const json = (body, status = 200) => Response.json(body, { status, headers: { ...CORS, 'cache-control': 'no-store' } })
function answer(m) {
  const reply = result => ({ jsonrpc: '2.0', id: m.id, result })
  const bad = (code, message) => ({ jsonrpc: '2.0', id: m?.id ?? null, error: { code, message } })
  if (m?.jsonrpc !== '2.0' || typeof m.method !== 'string') return bad(-32600, 'invalid request')
  if (m.id === undefined) return null
  const p = m.params ?? {}
  if (m.method === 'ping') return reply({})
  if (m.method === 'tools/list') return reply({ tools: TOOLS })
  if (m.method === 'initialize') return reply({
    protocolVersion: PROTOCOLS.includes(p.protocolVersion) ? p.protocolVersion : PROTOCOLS[0],
    capabilities: { tools: {} },
    serverInfo: { name: 'vitruvian', title: 'Vitruvian, a generator of architecture', version: '1.0.0' },
    instructions: 'Call catalogue to see the kinds and design moves, then design or ideas. Give the person the view link, which opens the same design in 3D. Report failed checks plainly. This is a design study, not a permit check.',
  })
  if (m.method !== 'tools/call') return bad(-32601, `method ${m.method} not found`)
  if (!Object.hasOwn(RUN, p.name)) return bad(-32602, 'unknown tool')
  try {
    return reply({ content: [{ type: 'text', text: JSON.stringify(RUN[p.name](p.arguments ?? {})) }] })
  } catch (e) {
    return reply({ isError: true, content: [{ type: 'text', text: failure(e) }] })
  }
}
function failure(e) {
  if (e instanceof Wrong) return e.message
  // A core that has stopped cannot be used again.
  core = null
  console.error(e)
  return 'This design could not be built here. Open it in the viewer instead, which has more room.'
}

export default {
  async fetch(request, env) {
    const url = new URL(request.url)
    const path = url.pathname.replace(/^\/vitruvian/, '')
    if (path === '') return Response.redirect(`${url.origin}/vitruvian/${url.search}`, 301)
    if (!url.pathname.startsWith('/vitruvian/')) return fetch(request)
    if (path !== '/mcp' && !path.startsWith('/api/')) {
      url.pathname = path
      return env.ASSETS.fetch(new Request(url, request))
    }
    if (request.method === 'OPTIONS') return new Response(null, { status: 204, headers: CORS })
    if (path === '/mcp' && request.method === 'GET') {
      if (!(request.headers.get('accept') ?? '').includes('text/html')) return new Response('POST JSON-RPC here', { status: 405, headers: { ...CORS, allow: 'POST' } })
      url.pathname = '/ai'
      return env.ASSETS.fetch(new Request(url, request))
    }
    const { success } = await env.LIMIT.limit({ key: request.headers.get('cf-connecting-ip') ?? 'unknown' })
    if (!success) return json({ error: 'Too many designs in one minute. Try again shortly.' }, 429)

    if (path === '/mcp') {
      if (request.method !== 'POST') return new Response(null, { status: 405, headers: { ...CORS, allow: 'POST' } })
      const body = await request.text()
      if (body.length > 20000) return json({ jsonrpc: '2.0', id: null, error: { code: -32600, message: 'too large' } }, 413)
      let m
      try {
        m = JSON.parse(body)
      } catch {
        return json({ jsonrpc: '2.0', id: null, error: { code: -32700, message: 'parse error' } }, 400)
      }
      const out = answer(m)
      return out ? json(out) : new Response(null, { status: 202, headers: CORS })
    }
    if (request.method !== 'GET') return new Response(null, { status: 405, headers: { ...CORS, allow: 'GET' } })
    const a = Object.fromEntries(url.searchParams)
    try {
      const name = path.slice(5)
      if (name === 'file') {
        if (!Object.hasOwn(FORMATS, a.format)) throw new Wrong(`format is one of ${Object.keys(FORMATS).join(', ')}`)
        const [id, end, type] = FORMATS[a.format]
        const spec = read(a)
        make(spec)
        if (a.format === 'report') core.inspect()
        const n = core.export_as(id, Math.trunc(Number(a.storey)) || 0)
        if (!n) throw new Wrong('This kind has nothing to write in that format')
        const bytes = new Uint8Array(core.memory.buffer, core.output(), n).slice()
        const shown = a.format === 'report' || a.format === 'svg' ? 'inline' : 'attachment'
        return new Response(bytes, { headers: { ...CORS, 'content-type': type, 'x-content-type-options': 'nosniff', 'content-security-policy': "default-src 'none'; style-src 'unsafe-inline'; img-src data:", 'content-disposition': `${shown}; filename="${spec.kind}-${spec.seed}.${end}"`, 'cache-control': 'public, max-age=3600' } })
      }
      if (!Object.hasOwn(RUN, name)) return json({ error: `Use ${Object.keys(RUN).join(', ')} or file` }, 404)
      return json(RUN[name](a))
    } catch (e) {
      return json({ error: failure(e) }, e instanceof Wrong ? 400 : 503)
    }
  },
}
