// Fetches real New York lots with their shapes and zoning from the city's open
// data (MapPLUTO), and finds which of their sides face a street and how wide
// that street is. Owners and addresses are left out.
//   node scripts/lots.mjs            writes data/<area>.json
import fs from 'node:fs'

const SOURCE = 'https://services5.arcgis.com/GfwWNkhOj9bNBqoJ/arcgis/rest/services/MAPPLUTO/FeatureServer/0/query'
const AREAS = {
  midtown: ['Midtown West, Manhattan', 40.7572, -73.9905], 'upper-east': ['Upper East Side, Manhattan', 40.7745, -73.9560], harlem: ['East Harlem, Manhattan', 40.7985, -73.9390],
  'lower-east': ['Lower East Side, Manhattan', 40.7185, -73.9870], financial: ['Financial District, Manhattan', 40.7075, -74.0085], 'long-island-city': ['Long Island City, Queens', 40.7490, -73.9390],
  astoria: ['Astoria, Queens', 40.7690, -73.9190], jamaica: ['Jamaica, Queens', 40.7040, -73.7990], flushing: ['Flushing, Queens', 40.7600, -73.8290],
  williamsburg: ['Williamsburg, Brooklyn', 40.7135, -73.9580], 'downtown-brooklyn': ['Downtown Brooklyn', 40.6900, -73.9840], 'park-slope': ['Park Slope, Brooklyn', 40.6700, -73.9850],
  'east-new-york': ['East New York, Brooklyn', 40.6690, -73.8940], 'bay-ridge': ['Bay Ridge, Brooklyn', 40.6300, -74.0260], 'mott-haven': ['Mott Haven, Bronx', 40.8130, -73.9240],
  riverdale: ['Riverdale, Bronx', 40.8960, -73.9060], 'st-george': ['St George, Staten Island', 40.6400, -74.0810], 'forest-hills': ['Forest Hills, Queens', 40.7190, -73.8440],
}
const FOOT = 0.3048
const fields = 'BBL,ZoneDist1,ZoneDist2,Overlay1,SPDist1,HistDist,Landmark,LandUse,LotArea,BldgArea,NumFloors,ResidFAR,CommFAR,FacilFAR'

function simple(p, tol) {
  // Drops points that lie on the line between their neighbours.
  let out = p.slice()
  for (let again = true; again && out.length > 3;) {
    again = false
    for (let i = 0; i < out.length && out.length > 3; i++) {
      const [a, b, c] = [out.at(i - 1), out[i], out[(i + 1) % out.length]]
      const l = Math.hypot(c[0] - a[0], c[1] - a[1])
      const d = l < 1e-6 ? 0 : Math.abs((c[0] - a[0]) * (a[1] - b[1]) - (a[0] - b[0]) * (c[1] - a[1])) / l
      if (d < tol || Math.hypot(b[0] - a[0], b[1] - a[1]) < 0.25) out.splice(i--, 1), (again = true)
    }
  }
  return out
}
const area = p => p.reduce((s, a, i) => s + a[0] * p[(i + 1) % p.length][1] - p[(i + 1) % p.length][0] * a[1], 0) / 2
const inside = (p, x, y) => {
  let c = false
  for (let i = 0, j = p.length - 1; i < p.length; j = i++) if (p[i][1] > y !== p[j][1] > y && x < ((p[j][0] - p[i][0]) * (y - p[i][1])) / (p[j][1] - p[i][1]) + p[i][0]) c = !c
  return c
}

fs.mkdirSync('data', { recursive: true })
const ask = async q => {
  for (let n = 0; ; n++) {
    try {
      const j = await (await fetch(SOURCE, { method: 'POST', body: q, signal: AbortSignal.timeout(60000) })).json()
      if (j.features) return j
      throw new Error(JSON.stringify(j).slice(0, 200))
    } catch (e) {
      if (n > 5) throw e
      await new Promise(r => setTimeout(r, 1500 * (n + 1)))
    }
  }
}
const queue = Object.entries(AREAS)
const area_ = async ([id, [name, lat, lon]]) => {
  const box = [lon - 0.0036, lat - 0.0027, lon + 0.0036, lat + 0.0027]
  const got = []
  for (let from = 0; ; from += 2000) {
    const q = new URLSearchParams({ f: 'json', where: '1=1', outFields: fields, geometry: box.join(), geometryType: 'esriGeometryEnvelope', inSR: '4326', outSR: '2263', spatialRel: 'esriSpatialRelIntersects', resultOffset: String(from), resultRecordCount: '2000', orderByFields: 'BBL' })
    const j = await ask(q)
    got.push(...j.features)
    if (!j.exceededTransferLimit) break
  }
  let sum = [0, 0, 0]
  for (const f of got) for (const [x, y] of f.geometry?.rings?.[0] ?? []) sum = [sum[0] + x, sum[1] + y, sum[2] + 1]
  const o = [Math.round(sum[0] / sum[2]), Math.round(sum[1] / sum[2])]
  const lots = got.filter(f => f.geometry?.rings?.length).map(f => {
    let p = f.geometry.rings.reduce((a, b) => (Math.abs(area(b)) > Math.abs(area(a)) ? b : a)).map(([x, y]) => [(x - o[0]) * FOOT, (y - o[1]) * FOOT])
    if (Math.hypot(p[0][0] - p.at(-1)[0], p[0][1] - p.at(-1)[1]) < 0.01) p = p.slice(0, -1)
    if (area(p) < 0) p.reverse()
    p = simple(p, 0.12)
    return { a: f.attributes, p, b: [Math.min(...p.map(q => q[0])), Math.min(...p.map(q => q[1])), Math.max(...p.map(q => q[0])), Math.max(...p.map(q => q[1]))] }
  }).filter(l => area(l.p) > 15)
  const cells = new Map()
  const key = (x, y) => `${Math.floor(x / 20)},${Math.floor(y / 20)}`
  for (const l of lots) for (let x = l.b[0]; x < l.b[2] + 20; x += 20) for (let y = l.b[1]; y < l.b[3] + 20; y += 20) (cells.get(key(x, y)) ?? cells.set(key(x, y), []).get(key(x, y))).push(l)
  const taken = (x, y, me) => (cells.get(key(x, y)) ?? []).some(l => l !== me && inside(l.p, x, y))
  const out = lots.map(l => {
    const edges = l.p.map((a, i) => {
      const b = l.p[(i + 1) % l.p.length]
      const d = Math.hypot(b[0] - a[0], b[1] - a[1])
      const [nx, ny] = [(b[1] - a[1]) / d, -(b[0] - a[0]) / d]
      const widths = [0.2, 0.5, 0.8].map(t => {
        const [x, y] = [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
        if (taken(x + nx * 0.8, y + ny * 0.8, l) || taken(x + nx * 1.8, y + ny * 1.8, l)) return 0
        for (let r = 3; r < 60; r += 0.5) if (taken(x + nx * r, y + ny * r, l)) return r
        return 60
      }).sort((x, y) => x - y)
      return widths[1]
    })
    const r = v => Math.round(v * 100) / 100
    const t = l.a
    return [t.BBL, t.ZoneDist1 ?? '', [t.Overlay1, t.SPDist1 && `special ${t.SPDist1}`, t.ZoneDist2 && 'split', (t.HistDist || t.Landmark) && 'historic'].filter(Boolean).join(' '), +t.LandUse || 0, t.NumFloors || 0, Math.round(t.LotArea * FOOT * FOOT), Math.round(t.BldgArea * FOOT * FOOT), l.p.flatMap((q, i) => [r(q[0]), r(q[1]), Math.round(edges[i])])]
  })
  fs.writeFileSync(`data/${id}.json`, JSON.stringify({ name, lat, lon, source: 'NYC Department of City Planning, MapPLUTO', lots: out }).replaceAll('],[', '],\n['))
  console.log(id, out.length, 'lots, vacant', out.filter(l => l[3] === 11).length, 'districts', new Set(out.map(l => l[1])).size)
}
// Three at a time, which the city's server answers well.
await Promise.all([0, 1, 2].map(async () => {
  while (queue.length) await area_(queue.shift())
}))
