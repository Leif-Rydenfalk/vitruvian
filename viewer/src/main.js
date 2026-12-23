import './style.css'
import { Stage } from './stage.js'

const $ = s => document.querySelector(s)
const metres = v => `${v.toFixed(1)} m`

// The core runs in a worker. Each call answers with a promise.
const worker = new Worker(new URL('./worker.js', import.meta.url), { type: 'module' })
const asked = new Map()
let calls = 0
worker.onmessage = ({ data: [id, out, bad] }) => {
  const [done, fail] = asked.get(id)
  asked.delete(id)
  bad ? fail(new Error(bad)) : done(out)
}
const ask = (name, ...args) => new Promise((...a) => {
  asked.set(++calls, a)
  worker.postMessage([calls, name, args])
})

const catalogue = await ask('load', new URL('core.wasm', document.baseURI).href).catch(e => {
  $('#tag').textContent = `The generator did not load (${e.message}). Reload the page to try again.`
  throw e
})
const { entries, styles, rules, house, families, frames, metals, designs, grammars, examples } = catalogue
const stage = new Stage($('#view'), $('#photo'), catalogue.materials, exposure)
const isHouse = e => e.group === 'Houses'
const styled = e => ['Homes', 'Houses', 'Work and public'].includes(e.group) && e.style
const planned = e => ['house', 'luxury', 'estate', 'farmhouse', 'student-house'].includes(e.id)

const start = Object.fromEntries(new URLSearchParams(location.hash.slice(1)))
const spec = {
  kind: entries.some(e => e.id === start.kind) ? start.kind : 'luxury',
  style: styles.includes(start.style) ? start.style : '',
  seed: Number.parseInt(start.seed) || 1,
  floors: Number.parseInt(start.floors) || 0,
  width: Number.parseInt(start.width) || 0,
  beds: Number.parseInt(start.beds) || 0,
  baths: Number.parseInt(start.baths) || 0,
  shape: start.shape ?? '',
  build: start.build ?? '',
  climate: start.climate ?? '',
  axis: start.axis ?? '',
  rooms: start.rooms ?? '',
  moves: start.moves ?? '',
  parts: start.parts ?? '',
}
// A link may ask for an hour of the day.
if (Number(start.sun)) $('#sun').value = start.sun
// ... and for a mood: red-moon, moonlight, mist, storm, dusk or day.
if (start.mood) stage.setMood(start.mood === 'day' ? '' : start.mood)
let entry
let model
let cut = null

// Index of types.
for (const group of new Set(entries.map(e => e.group))) {
  const h = document.createElement('h3')
  h.textContent = group
  $('#types').append(h)
  for (const e of entries.filter(e => e.group === group)) {
    const b = document.createElement('button')
    b.type = 'button'
    b.textContent = e.name
    b.title = e.place
    b.dataset.id = e.id
    b.onclick = () => {
      $('#index').classList.remove('open')
      choose(e.id)
    }
    $('#types').append(b)
  }
}
// Examples: real and proposed works, read as recipes of moves.
const like = id => examples.find(e => e[0] === id)
const kindFor = id => (/^bridge/.test(id) ? 'bridge' : ['arcology', 'sky-city', 'space-elevator'].includes(id) ? 'arcology' : id === 'estate' ? 'estate' : id === 'landmark' ? 'landmark' : entries.find(e => e.id === id)?.group === 'Castles and palaces' ? 'keep' : /^space/.test(id) ? 'space' : /^interior/.test(id) ? 'interior' : entries.find(e => e.id === id)?.group === 'Towers' ? 'tower' : 'house')
for (const [kind, title] of [['tower', 'After real towers'], ['house', 'After real houses'], ['bridge', 'After real bridges'], ['landmark', 'After real landmarks'], ['keep', 'After real castles and palaces'], ['arcology', 'After giants and visions'], ['space', 'After space studies'], ['interior', 'After great interiors']]) {
  const h = document.createElement('h3')
  h.textContent = title
  $('#types').append(h)
  for (const [id, name, place, type, floors, width] of examples.filter(e => kindFor(e[3]) === kind)) {
    const b = document.createElement('button')
    b.type = 'button'
    b.textContent = name
    b.title = place
    b.dataset.like = id
    b.onclick = () => {
      $('#index').classList.remove('open')
      choose(type, { floors, width, moves: `like:${id}`, style: kind === 'house' ? 'invented' : '' })
    }
    $('#types').append(b)
  }
}
$('#find').oninput = ev => {
  const q = ev.target.value.trim().toLowerCase()
  let head
  let any = false
  for (const el of $('#types').children) {
    if (el.tagName === 'H3') {
      if (head) head.hidden = !any
      head = el
      any = false
      continue
    }
    el.hidden = !`${el.textContent} ${el.title} ${head.textContent}`.toLowerCase().includes(q)
    any ||= !el.hidden
  }
  head.hidden = !any
}
for (const s of styles) $('#style').add(new Option(s === 'invented' ? 'Designed for this one' : s[0].toUpperCase() + s.slice(1).replace('-', ' '), s))

function choose(id, more) {
  Object.assign(spec, { kind: id, style: '', seed: 1, floors: 0, width: 0, beds: 0, baths: 0, shape: '', build: '', climate: '', axis: '', rooms: '', moves: '', parts: '' }, more)
  make(false)
}

function dial(key) {
  const [name, lo, hi, usual] = entry[key]
  const box = $(`#${key}-box`)
  box.hidden = !name
  if (!name) return
  const input = $(`#${key}`)
  Object.assign(input, { min: lo, max: hi })
  spec[key] = Math.min(hi, Math.max(lo, spec[key] || usual))
  input.value = spec[key]
  box.querySelector('span').textContent = name
  box.querySelector('output').textContent = spec[key]
}

const request = () => Object.fromEntries(Object.entries(spec).filter(([k, v]) => {
  if (!v) return false
  if (k === 'style') return styled(entry)
  if (k === 'parts') return entry.group === 'Composed'
  if (k === 'floors' || k === 'width') return entry[k][0]
  if (k === 'beds' || k === 'baths') return planned(entry)
  if (['shape', 'build', 'climate', 'axis', 'rooms'].includes(k)) return isHouse(entry)
  return true
}))

let turn = 0
async function make(keep) {
  entry = entries.find(e => e.id === spec.kind)
  dial('floors')
  dial('width')
  $('#style-box').hidden = !styled(entry)
  if (styled(entry)) spec.style ||= entry.style
  $('#style').value = spec.style
  $('#brief').hidden = !isHouse(entry)
  $('#recipe').hidden = entry.group !== 'Composed'
  for (const k of ['beds', 'baths']) {
    $(`#${k}`).value = spec[k] || ''
    $(`#${k}-box`).hidden = !planned(entry)
  }
  for (const k of ['shape', 'build', 'climate', 'axis']) $(`#${k}`).value = spec[k]
  drawExtras()
  drawParts()
  const now = ++turn
  const wanted = request()
  const after = words().filter(w => w.startsWith('like:')).map(w => like(w.slice(5))).filter(Boolean)
  const title = after.length ? after.map(e => e[1]).join(' × ') : entry.name
  $('#name h2').textContent = title
  $('#name p').textContent = after.length ? (after.length > 1 ? 'Crossed by the engine' : `Study after the work, ${after[0][2]}`) : entry.place
  for (const b of $('#types').querySelectorAll('button')) b.setAttribute('aria-current', after.length ? after.some(e => e[0] === b.dataset.like) : b.dataset.id === spec.kind)
  document.body.classList.add('busy')
  const made = await ask('build', wanted).catch(e => say(`This one could not be built (${e.message}). Try another variation.`))
  if (now !== turn) return
  stopDay()
  document.body.classList.remove('busy')
  if (!made) return
  model = made
  const took = model.took
  const back = keep && !stage.walk
  press('#ghost', false)
  if (stage.ghost) stage.setGhost(false)
  stage.show(model, back)
  history.replaceState(null, '', `#${new URLSearchParams(wanted)}`)
  document.title = `${title}, Vitruvian`
  cut = null
  $('#ruler').hidden = noRuler()
  $('#cut').max = stage.box.max.z.toFixed(2)
  $('#cut').value = $('#cut').max
  press('#walk', !!stage.walk)
  drawRooms()
  closePlan()
  $('#plan-of').disabled = !model.spaces.length
  for (const f of ['svg', 'dxf', 'gbxml', 'cityjson', 'rooms']) $(`#export [value=${f}]`).disabled = !model.spaces.length
  $('#live').hidden = !model.facts.some(f => f[0] === 'People who live here')
  drawRuler()
  const facts = model.facts.filter(f => ['Height', 'Rooms', 'Dwellings', 'Houses', 'Buildings', 'Lots'].includes(f[0])).map(f => `${f[0].toLowerCase()} ${f[1]}`)
  drawDesign()
  drawPanel()
  say(`${model.triangles.toLocaleString('en')} triangles in ${Math.round(took)} ms, ${facts.reverse().join(', ')}.`)
  const tested = model.checks.reduce((n, c) => n + c.tested, 0)
  const failed = model.checks.reduce((n, c) => n + c.failed, 0)
  $('#rules-open').textContent = failed ? `${failed} of ${tested} rule checks fail` : tested ? `All ${tested.toLocaleString('en')} rule checks pass` : 'Rules'
  $('#rules-open').classList.toggle('bad', failed > 0)
  $('#view').dataset.ready = spec.kind
}

const say = t => ($('#tag').textContent = t)
const press = (id, on) => $(id).setAttribute('aria-pressed', on)
const pressed = id => $(id).getAttribute('aria-pressed') === 'true'

// The section ruler, for what has storeys or stands up.
const noRuler = () => stage.settlement || stage.setting !== 'Earth' || kindOf() === 'interior' || kindOf() === 'bridge'
function drawRuler() {
  if (!model || noRuler()) return
  const svg = $('#ruler svg')
  const { clientWidth: w, clientHeight: h } = svg.parentElement
  const top = stage.box.max.z
  const y = z => 25 + (1 - Math.max(0, z) / top) * (h - 50)
  let out = `<path d="M${w - 12} ${y(0)}V${y(top)}"/>`
  const levels = model.storeys.length ? model.storeys.map(s => s[0]) : Array.from({ length: 11 }, (_, i) => (top * i) / 10)
  let said = 1e9
  levels.forEach((z, i) => {
    const label = said - y(z) > 13 && Math.abs(y(z) - y(cut ?? top) - (cut === null ? 6 : 0)) > 15
    if (label) said = y(z)
    out += `<path d="M${w - (label ? 24 : 17)} ${y(z)}H${w - 12}"/>`
    if (label) out += `<text x="${w - 28}" y="${y(z) + 4}" text-anchor="end">${model.storeys.length ? `Fl. ${i}` : metres(z)}</text>`
  })
  const at = cut ?? top
  out += `<path class="cutline" d="M4 ${y(at)}H${w}"/><text class="cuttext" x="6" y="${y(at) + (at > top * 0.95 ? 15 : -5)}">${metres(at)}</text>`
  svg.innerHTML = out
}
$('#cut').oninput = e => {
  const z = Number(e.target.value)
  cut = z >= stage.box.max.z - 0.06 ? null : z
  stage.setCut(cut)
  drawRuler()
  if (pressed('#plan-of')) drawPlan()
}
// Once the ruler is let go, the core cuts the model itself, so that walls and
// floors show their solid section.
$('#cut').onchange = async () => {
  const now = ++turn
  const box = stage.box
  const at = cut
  const made = await ask('build', at === null ? request() : { ...request(), cut: at.toFixed(2) })
  if (now !== turn) return
  stage.show(made, true)
  stage.box = box
  drawRuler()
}
addEventListener('resize', drawRuler)

const storeyAt = z => {
  let f = 0
  model.storeys.forEach((s, i) => s[0] <= z && (f = i))
  return f
}
async function drawPlan() {
  const f = cut === null ? 0 : storeyAt(cut)
  $('#plan div').innerHTML = await ask('plan', f)
  say(`Floor ${f}. Move the red line to see another storey.`)
}
function closePlan() {
  $('#plan').hidden = true
  press('#plan-of', false)
}
$('#plan-of').onclick = () => {
  if (pressed('#plan-of')) return closePlan()
  $('#plan').hidden = false
  press('#plan-of', true)
  drawPlan()
}

// The brief of a house: rooms, outline and structure.
for (const k of ['beds', 'baths']) $(`#${k}`).onchange = e => {
  spec[k] = Number(e.target.value) || 0
  make(true)
}
for (const k of ['shape', 'build', 'climate', 'axis']) $(`#${k}`).onchange = e => {
  spec[k] = e.target.value
  make(true)
}

// The panel holds what can be asked for; it starts open where there is room.
let panel = innerWidth > 1500
function drawPanel() {
  const any = !$('#design').hidden || !$('#brief').hidden || !$('#recipe').hidden
  $('#design-of').hidden = !any
  $('#panel').hidden = !panel || !any
  press('#design-of', panel)
}
$('#design-of').onclick = () => {
  panel = !panel
  drawPanel()
}
$('[data-close=panel]').onclick = () => {
  panel = false
  drawPanel()
}

// The design: one move from each family, or a number for all of them.
const words = () => (spec.moves || '').split(',').filter(Boolean)
const sentence = t => t[0].toUpperCase() + t.slice(1)
const kinds = {
  tower: [...families.map(([name, ...list]) => ({ name, list })), { name: 'Frame', list: frames.map(f => [f, sentence(f)]) }],
  // The outline and plan line have controls of their own.
  house: house.map(([name, ...list], i) => ({ name, list, quiet: i < 2 })),
  ...Object.fromEntries(grammars.map(g => [g.id, g.families.map(([name, ...list]) => ({ name, list }))])),
}
const totals = { tower: designs, house: house.reduce((n, f) => n * (f.length - 1), 1), ...Object.fromEntries(grammars.map(g => [g.id, g.count])) }
// The grounds of an estate lead, and the villa's own moves follow.
kinds.estate = [...kinds.estate, ...kinds.house.map(f => ({ ...f }))]
totals.estate *= totals.house
const kindOf = () => kindFor(entry.id)
for (const kind in kinds) {
  for (const f of kinds[kind]) {
    if (f.quiet) continue
    f.label = document.createElement('label')
    f.select = document.createElement('select')
    f.label.append(f.name, f.select)
    f.select.add(new Option('Free', ''))
    for (const [id, text] of f.list) f.select.add(new Option(text, id))
    f.select.onchange = () => {
      const ids = f.list.map(l => l[0])
      spec.moves = [...words().filter(w => !ids.includes(w)), f.select.value].filter(Boolean).join(',')
      make(true)
    }
    $('#moves').append(f.label)
  }
}
const base = kind => (kind === 'estate' ? 'house' : kind)
function drawDesign() {
  const fact = model.facts.find(f => f[0] === 'Design number')
  $('#design').hidden = !fact
  if ($('#design').hidden) return
  const kind = kindOf()
  const number = Number(fact[1].split(' ')[0])
  $('#number').value = number.toLocaleString('en')
  for (const k in kinds) for (const f of kinds[k]) if (f.label) f.label.hidden = k !== kind
  // Any example of the same kind can be crossed with this one.
  const mates = words().filter(w => w.startsWith('like:')).map(w => w.slice(5))
  $('#cross').replaceChildren(new Option('Nothing', ''), ...examples.filter(e => kindFor(e[3]) === base(kind) && e[0] !== mates[0]).map(e => new Option(e[1], e[0])))
  $('#cross').value = mates[1] ?? ''
  $('#cross').classList.toggle('set', !!mates[1])
  // Take the number apart, last family first. A tower's frame and trim lead.
  let n = number - 1
  const sized = kind === 'tower' ? kinds.tower.slice(0, 7) : kinds[kind]
  const pick = []
  for (let f = sized.length - 1; f >= 0; f--) {
    pick[f] = n % sized[f].list.length
    n = Math.floor(n / sized[f].list.length)
  }
  if (kind === 'tower') pick[7] = Math.floor(n / metals)
  const fixed = words()
  const whole = fixed.some(w => /^\d+$/.test(w))
  kinds[kind].forEach(({ select, list }, f) => {
    if (!select) return
    select.options[0].text = whole ? list[pick[f]][1] : `Free: ${list[pick[f]][1].toLowerCase()}`
    select.value = list.map(l => l[0]).find(id => fixed.includes(id)) || ''
    select.classList.toggle('set', !!select.value)
  })
}
$('#cross').onchange = e => {
  const mates = words().filter(w => w.startsWith('like:'))
  const own = words().filter(w => !w.startsWith('like:') && !/^\d+$/.test(w))
  // A design without an example is crossed as the design that it is.
  const first = mates[0] ?? (own.length ? null : `like:${examples.find(x => kindFor(x[3]) === base(kindOf()) && x[0] !== e.target.value)[0]}`)
  spec.moves = [first, e.target.value && `like:${e.target.value}`, ...own].filter(Boolean).join(',')
  make(true)
}
const numbered = n => {
  spec.moves = n ? String(n) : ''
  if (base(kindOf()) === 'house') Object.assign(spec, { style: 'invented', shape: '', axis: '', build: '' })
  make(true)
}
$('#number').onchange = e => numbered(Math.min(Number(e.target.value.replace(/[^0-9]/g, '')), totals[kindOf()]))
$('#dice').onclick = () => numbered(1 + Math.floor(Math.random() * totals[kindOf()]))
const EXTRA = ['library', 'study', 'gym', 'home cinema', 'music room', 'playroom', 'nursery', 'studio', 'spa', 'wine cellar', 'garage', 'breakfast room', 'family room', 'drawing room', 'pantry', 'laundry', 'chapel', 'tatami room', 'workshop', 'shop']
for (const r of EXTRA) $('#extra').add(new Option(r[0].toUpperCase() + r.slice(1), r))
const extras = () => spec.rooms.split(',').filter(Boolean)
$('#extra').onchange = e => {
  spec.rooms = [...extras(), e.target.value].join(',')
  e.target.value = ''
  make(true)
}
function drawExtras() {
  $('#extras').replaceChildren(...extras().map((r, i) => {
    const b = document.createElement('button')
    b.type = 'button'
    b.textContent = `${r.split(':')[0]} ×`
    b.title = `Remove the ${r.split(':')[0]}`
    b.onclick = () => {
      spec.rooms = extras().filter((_, k) => k !== i).join(',')
      make(true)
    }
    return b
  }))
}

// The recipe of a composed scene. Until something is added, the engine picks.
const recipe = () => spec.parts.split(',').filter(Boolean)
for (const group of new Set(entries.map(e => e.group))) {
  if (['Settlements', 'Space', 'Composed'].includes(group)) continue
  const g = document.createElement('optgroup')
  g.label = group
  for (const e of entries.filter(e => e.group === group)) g.append(new Option(e.name, e.id))
  $('#part').append(g)
}
const written = () => model?.facts.find(f => f[0] === 'Recipe')?.[1] ?? ''
$('#part').onchange = e => {
  spec.parts = [...(recipe().length ? recipe() : written().split(',').filter(Boolean)), e.target.value].join(',')
  e.target.value = ''
  make(true)
}
$('#clear-parts').onclick = () => {
  spec.parts = ''
  make(false)
}
function drawParts() {
  $('#clear-parts').hidden = !recipe().length
  $('#parts').replaceChildren(...recipe().map((r, i) => {
    const b = document.createElement('button')
    const name = entries.find(e => e.id === r.split(/[*:/]/)[0])?.name ?? r
    b.type = 'button'
    b.textContent = `${name} ×`
    b.title = `Remove the ${name.toLowerCase()}`
    b.onclick = () => {
      spec.parts = recipe().filter((_, k) => k !== i).join(',')
      make(false)
    }
    return b
  }))
}

// A day of living, on a clock that runs faster than ours.
const RATE = 600
let day = null
const oclock = t => `${String(Math.floor(t / 3600)).padStart(2, '0')}:${String(Math.floor(t / 60) % 60).padStart(2, '0')}`
function drawHour() {
  const t = day.t
  stage.people.at(t)
  stage.moved()
  $('#hour').textContent = oclock(t)
  $('#hours').value = t
  // The sky follows, a quarter of an hour at a time.
  const sun = Math.min(17.5, Math.max(6.5, Math.round(t / 900) / 4))
  if (sun !== stage.time) {
    $('#sun').value = sun
    clock()
    stage.light()
  }
  for (const [i, li] of [...$('#people').children].entries()) {
    const [, what, where] = stage.people.doing(i, t)
    const text = `${what}, ${where}`
    if (li.lastChild.textContent !== text) li.lastChild.textContent = text
  }
}
function tick(now) {
  if (!day) return
  if (day.on) {
    day.t = (day.t + (Math.min(100, now - day.last) / 1000) * RATE) % 86400
    drawHour()
  }
  day.last = now
  requestAnimationFrame(tick)
}
function stopDay() {
  if (!day) return
  $('#sun').value = day.sun
  day = null
  stage.setPeople(null)
  stage.setCut(null)
  clock()
  stage.light()
  $('#day').hidden = true
  press('#live', false)
}
$('#live').onclick = async () => {
  if (day) {
    stopDay()
    return
  }
  const list = await ask('living')
  if (!list.length) return say('Nobody lives here.')
  stage.setPeople(list)
  $('#people').replaceChildren(...list.map((p, i) => {
    const li = document.createElement('li')
    const b = document.createElement('b')
    b.textContent = p.name
    b.style.setProperty('--coat', stage.people.figures[i].userData.color)
    li.title = `Walks ${p.walked} m in the day`
    li.append(b, document.createElement('span'))
    return li
  }))
  day = { sun: $('#sun').value, t: 6.9 * 3600, on: !matchMedia('(prefers-reduced-motion: reduce)').matches, last: performance.now() }
  $('#play').textContent = day.on ? 'Pause' : 'Play'
  $('#day').hidden = false
  panel = false
  drawPanel()
  press('#live', true)
  // The roof lifts off, as on a doll's house.
  const roof = model.storeys.at(-1)
  if (!stage.walk && roof) stage.setCut(roof[0] + Math.min(2.1, roof[1] * 0.75))
  drawHour()
  requestAnimationFrame(tick)
  say('People follow the doors and stairs of the plan. Their habits are assumed.')
}
$('#play').onclick = () => {
  day.on = !day.on
  $('#play').textContent = day.on ? 'Pause' : 'Play'
}
$('#hours').oninput = e => {
  day.t = Number(e.target.value)
  drawHour()
}

// The ideas wall: many designs that keep whatever has been fixed. Helpers
// build them side by side, away from the model that exports come from.
let helpers = null
let wall = 0
function helper() {
  const w = new Worker(new URL('./worker.js', import.meta.url), { type: 'module' })
  const wait = new Map()
  let n = 0
  w.onmessage = ({ data: [id, out, bad] }) => {
    const [done, fail] = wait.get(id)
    wait.delete(id)
    bad ? fail(new Error(bad)) : done(out)
  }
  const call = (name, ...args) => new Promise((...a) => {
    wait.set(++n, a)
    w.postMessage([n, name, args])
  })
  const ready = call('load', new URL('core.wasm', document.baseURI).href)
  return async spec => (await ready, call('build', spec))
}
async function ideas(count = 12) {
  const run = ++wall
  helpers ??= Array.from({ length: Math.min(3, Math.max(1, (navigator.hardwareConcurrency || 2) - 1)) }, helper)
  const seed = $('#wall').childElementCount
  const base = request()
  // A whole number would fix everything, so the wall looks past it.
  const moves = (base.moves || '').split(',').filter(w => w && !/^\d+$/.test(w)).join(',')
  const jobs = Array.from({ length: count }, (_, i) => ({ ...base, moves, seed: spec.seed + 1 + seed + i }))
  const cards = jobs.map(job => {
    const b = document.createElement('button')
    b.type = 'button'
    b.className = 'idea'
    b.append(document.createElement('canvas'), document.createElement('span'))
    b.lastChild.textContent = 'Designing'
    b.disabled = true
    b.onclick = () => {
      Object.assign(spec, job)
      $('#ideas').close()
      make(false)
    }
    $('#wall').append(b)
    return b
  })
  $('#more-ideas').disabled = true
  let next = 0
  let brush = Promise.resolve()
  await Promise.all(helpers.map(async build => {
    while (next < jobs.length && run === wall) {
      const i = next++
      const made = await build(jobs[i]).catch(() => null)
      if (run !== wall) return
      if (!made) {
        cards[i].remove()
        continue
      }
      // One at a time in front of the camera.
      await (brush = brush.then(async () => {
        if (run !== wall) return
        const picture = await stage.snap(made)
        if (run !== wall) return
        cards[i].firstChild.replaceWith(picture)
        const fact = n => made.facts.find(f => f[0] === n)?.[1]
        const bad = made.checks.reduce((n, c) => n + c.failed, 0)
        cards[i].lastChild.textContent = [fact('Net floor area') ?? fact('Height'), fact('Rooms') && `${fact('Rooms')} rooms`, bad ? `${bad} checks fail` : ''].filter(Boolean).join(', ')
        cards[i].disabled = false
      }))
    }
  }))
  if (run === wall) $('#more-ideas').disabled = false
}
$('#ideas-of').onclick = () => {
  stopDay()
  $('#wall').replaceChildren()
  const kept = words().filter(w => !/^\d+$/.test(w)).length
  $('#ideas-note').textContent = `${entry.name}. ${kept ? 'Your fixed choices stay, and the rest varies.' : 'Fix choices in the design panel to narrow these down.'}`
  $('#ideas').showModal()
  ideas()
}
$('#more-ideas').onclick = () => ideas()
$('#ideas').onclose = () => {
  wall++
  stage.photoOn = pressed('#photos')
  stage.show(model, false)
}

// Rooms to stand in.
function drawRooms() {
  const s = $('#room')
  s.replaceChildren(new Option('Choose a room', ''))
  const byFloor = new Map()
  model.spaces.forEach((r, i) => byFloor.set(r[1], [...(byFloor.get(r[1]) ?? []), [r, i]]))
  for (const [f, list] of [...byFloor].slice(0, 12)) {
    const g = document.createElement('optgroup')
    g.label = f === 0 ? 'Ground floor' : `Floor ${f}`
    for (const [r, i] of list.slice(0, 60)) g.append(new Option(`${r[0][0].toUpperCase()}${r[0].slice(1)}, ${Math.round(r[2])} m²`, i))
    s.append(g)
  }
  $('#room-box').hidden = !model.spaces.length
}
let corner = 0
function visit(i, next) {
  corner = next ? corner + 1 : 0
  closePlan()
  stage.enterRoom(model.spaces[i], corner)
  press('#walk', true)
  $('#corner').hidden = false
  say('Drag to look, W A S D to walk.')
}
$('#room').onchange = e => e.target.value && visit(Number(e.target.value))
$('#corner').onclick = () => visit(Number($('#room').value), true)

// The path tracer reports how far along the picture is.
function exposure(stage, part) {
  const bar = $('#exposure')
  bar.hidden = stage === 'none' || stage === 'done'
  bar.value = stage === 'rendering' ? part : 0
  bar.title = { building: 'Preparing the picture', compiling: 'Preparing the picture', rendering: 'Tracing light', denoising: 'Removing noise' }[stage] ?? ''
}
$('#photos').onclick = () => {
  stage.photoOn = !pressed('#photos')
  press('#photos', stage.photoOn)
  stage.moved()
  if (!stage.photoOn) $('#exposure').hidden = true
}

// Controls.
let queued = 0
const soon = () => {
  cancelAnimationFrame(queued)
  queued = requestAnimationFrame(() => make(true))
}
for (const key of ['floors', 'width']) {
  $(`#${key}`).oninput = e => {
    spec[key] = Number(e.target.value)
    soon()
  }
  $(`#${key}`).onchange = () => stage.home()
}
$('#style').onchange = e => {
  spec.style = e.target.value
  make(true)
}
$('#again').onclick = () => {
  spec.seed += 1
  make(true)
}
const clock = () => {
  const t = Number($('#sun').value)
  $('#sun + output').textContent = `${Math.floor(t)}:${String((t % 1) * 60).padStart(2, '0')}`
  stage.time = t
}
$('#sun').oninput = () => {
  clock()
  stage.light()
}
$('#ghost').onclick = () => {
  const on = !pressed('#ghost')
  press('#ghost', on)
  stage.setGhost(on)
}
$('#walk').onclick = () => {
  if (stage.walk) {
    stage.leave()
    $('#room').value = ''
    $('#corner').hidden = true
    press('#walk', false)
    return say('')
  }
  closePlan()
  stage.enter()
  press('#walk', true)
  $('#view').focus()
  say('W A S D to walk, drag to look, Shift to run.')
}
$('#reset').onclick = () => {
  if (stage.walk) $('#walk').click()
  closePlan()
  $('#room').value = ''
  if (cut !== null) {
    cut = null
    $('#cut').value = $('#cut').max
    stage.setCut(null)
    $('#cut').onchange()
  }
  drawRuler()
  stage.home()
}
$('#open-index').onclick = () => $('#index').classList.add('open')

// A click names the part under the pointer.
let down
$('#view').addEventListener('pointerdown', e => {
  down = [e.clientX, e.clientY]
  $('#index').classList.remove('open')
})
$('#view').addEventListener('pointerup', e => {
  if (!down || stage.walk || Math.hypot(e.clientX - down[0], e.clientY - down[1]) > 4) return
  const hit = stage.pick(e.clientX, e.clientY)
  stage.mark(hit ? hit.index : null)
  say(hit ? `${hit.name[0].toUpperCase()}${hit.name.slice(1)}: ${hit.kind}, ${hit.material}${model.storeys.length ? `, floor ${hit.storey}` : ''}.` : '')
})

// The rule book, with what was measured here.
$('#rules-open').onclick = () => {
  const got = Object.fromEntries(model.checks.map(c => [c.rule, c]))
  const how = { checked: 'Measured on each model', built: 'Built into the generator', convention: 'Convention, without a primary source' }
  const row = r => {
    const c = got[r.id]
    const said = c ? `<dd class="got ${c.failed ? 'bad' : ''}">${c.failed ? `${c.failed} of ${c.tested} fail` : `${c.tested} pass`}<br>${r.low ? 'most' : 'least'} ${+c.worst.toFixed(2)}${r.unit === 'ratio' ? '' : ` ${r.unit}`}</dd>` : ''
    return `<dl><dt>${r.text}</dt><dd>${how[r.use]}. ${r.source}</dd>${said}</dl>`
  }
  const here = rules.filter(r => got[r.id])
  let html = '<p>Modern rules come mainly from the 2021 International Building Code and the 2010 ADA Standards. Old buildings follow Vitruvius, the 1916 New York zoning resolution and others. This is a design study, and not a permit check: local codes differ.</p>'
  if (here.length) html += `<h3>Measured on this ${entry.name.toLowerCase()}</h3>${here.map(row).join('')}`
  for (const t of new Set(rules.map(r => r.topic))) {
    const rest = rules.filter(r => r.topic === t && !got[r.id])
    if (rest.length) html += `<h3>${t}</h3>${rest.map(row).join('')}`
  }
  $('#rules-body').innerHTML = html
  $('#rules').showModal()
}
for (const [name, close] of [['plan', closePlan], ['rules', () => $('#rules').close()], ['ideas', () => $('#ideas').close()]]) $(`[data-close=${name}]`).onclick = close
$('#ideas').onclick = e => e.target === $('#ideas') && $('#ideas').close()
$('#rules').onclick = e => e.target === $('#rules') && $('#rules').close()

$('#export').onchange = async e => {
  const type = e.target.value
  e.target.value = ''
  const files = { stl: [5, 'stl'], usda: [6, 'usda'], dxf: [4, 'dxf'], gbxml: [7, 'xml'], cityjson: [8, 'city.json'], rooms: [9, 'rooms.csv'], bill: [10, 'quantities.csv'], report: [11, 'report.html'] }
  const data = files[type] ? () => ask('file', files[type][0]) : {
    glb: () => stage.glb(), obj: () => ask('obj'), ifc: () => ask('ifc'),
    svg: () => ask('plan', cut === null ? 0 : storeyAt(cut)),
    png: () => stage.picture(),
  }[type]
  const a = document.createElement('a')
  a.href = URL.createObjectURL(new Blob([await data()]))
  a.download = `${spec.kind}-${spec.seed}.${files[type]?.[1] ?? type}`
  a.click()
  setTimeout(() => URL.revokeObjectURL(a.href), 5000)
  say(`Saved ${a.download}.`)
}

clock()
make(false)
// For tests and screenshots.
window.vitruvian = { ask, stage, choose, spec, make }
