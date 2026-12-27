import { notes } from './ui/notes.js'
import './style.css'
import { Stage } from './stage.js'
import { $, el, count, sentence, pressed } from './ui/dom.js'
import { readHash, remember, onRestore } from './ui/store.js'
import { Thumbs } from './ui/thumbs.js'
import { initGallery } from './ui/gallery.js'
import { initCompose } from './ui/compose.js'
import { initRules } from './ui/rules.js'
import { initInside } from './ui/inside.js'
import { initExport } from './ui/exports.js'
import { initSheet } from './ui/sheet.js'

// The design the page opens on, when a link does not ask for another: the
// rules of a castle and of a modern villa, read at once.
const HERO = { kind: 'merged', seed: 1, parts: 'castle*1,villa*1~make*4~light*3' }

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
  $('#title').textContent = 'The generator did not load'
  $('#under').textContent = `${e.message}. Reload the page to try again.`
  throw e
})
const { entries, styles } = catalogue
const stage = new Stage($('#view'), $('#photo'), catalogue.materials, exposure)

const isHouse = e => e.group === 'Houses'
const styled = e => ['Homes', 'Houses', 'Work and public'].includes(e.group) && e.style
const planned = e => ['house', 'luxury', 'estate', 'farmhouse', 'student-house'].includes(e.id)
// Which grammar a type speaks. A type that owns one speaks its own.
const GRAMMAR = new Set(catalogue.grammars.map(g => g.id))
const kindFor = id =>
  GRAMMAR.has(id) ? id
  : entries.find(e => e.id === id)?.group === 'Composed' ? id
  : /^bridge/.test(id) ? 'bridge'
  : ['arcology', 'sky-city', 'space-elevator'].includes(id) ? 'arcology'
  : id === 'estate' ? 'estate'
  : id === 'landmark' ? 'landmark'
  : entries.find(e => e.id === id)?.group === 'Castles and palaces' ? 'keep'
  : /^space/.test(id) ? 'space'
  : /^interior/.test(id) ? 'interior'
  : entries.find(e => e.id === id)?.group === 'Towers' ? 'tower'
  : 'house'

const BLANK = { style: '', seed: 1, floors: 0, width: 0, beds: 0, baths: 0, shape: '', build: '', climate: '', axis: '', rooms: '', moves: '', parts: '', rules: '', set: '', mood: '', land: '' }
const fromLink = link => ({
  kind: entries.some(e => e.id === link.kind) ? link.kind : HERO.kind,
  style: styles.includes(link.style) ? link.style : '',
  seed: Number.parseInt(link.seed) || 1,
  floors: Number.parseInt(link.floors) || 0,
  width: Number.parseInt(link.width) || 0,
  beds: Number.parseInt(link.beds) || 0,
  baths: Number.parseInt(link.baths) || 0,
  shape: link.shape ?? '',
  build: link.build ?? '',
  climate: link.climate ?? '',
  axis: link.axis ?? '',
  rooms: link.rooms ?? '',
  moves: link.moves ?? '',
  parts: link.parts ?? '',
  land: link.land ?? '',
  rules: link.rules ?? '',
  set: link.set ?? '',
  // red-moon, moonlight, mist, storm, dusk or day: how it is shown, not what is built
  mood: link.mood ?? '',
})

const start = readHash()
const spec = fromLink(Object.keys(start).length ? start : HERO)
if (Number(start.sun)) $('#sun').value = start.sun

let entry = entries.find(e => e.id === spec.kind)
let model = null
let turn = 0
let first = true

const say = t => ($('#tag').textContent = t)
const words = () => (spec.moves || '').split(',').filter(Boolean)
const like = id => catalogue.examples.find(e => e[0] === id)

/** Only what this type can answer for. Anything else would be noise in a link. */
const request = () => Object.fromEntries(Object.entries(spec).filter(([k, v]) => {
  if (!v || k === 'mood') return false
  if (k === 'style') return styled(entry)
  if (k === 'set') return Boolean(entry.dials)
  if (k === 'parts') return ['Composed', 'Grown'].includes(entry.group)
  if (k === 'floors' || k === 'width') return entry[k][0]
  if (k === 'beds' || k === 'baths') return planned(entry)
  if (['shape', 'build', 'climate', 'axis', 'rooms'].includes(k)) return isHouse(entry)
  return true
}))

const app = {
  catalogue,
  stage,
  spec,
  ask,
  say,
  words,
  request,
  isHouse,
  styled,
  planned,
  kindFor,
  kindOf: () => kindFor(entry.id),
  get entry() {
    return entry
  },
  get model() {
    return model
  },
  make,
  choose,
  build,
  soon,
  remember: push => remember({ ...request(), ...(spec.mood && { mood: spec.mood }) }, push),
  reshow: () => {
    stage.photoOn = pressed($('#photos'))
    if (!model) return
    stage.show(model, false)
    app.inside.draw()
  },
}

// Helpers build the thumbnails, side by side, away from the model that the
// exports come from.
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
  return async want => (await ready, call('build', want))
}
let drawer = null
app.thumbs = new Thumbs({
  build: want => (drawer ??= helper())(want),
  snap: made => stage.snap(made),
  version: `1|${catalogue.entries.length}|${catalogue.rules.length}|${catalogue.designs}`,
})

app.sheet = initSheet(app)
app.compose = initCompose(app)
app.rules = initRules(app)
app.inside = initInside(app)
app.out = initExport(app)
app.gallery = initGallery(app)

function choose(id, more) {
  Object.assign(spec, { kind: id }, BLANK, more)
  entry = entries.find(e => e.id === spec.kind)
  make(false)
}

/** Keeps the sizes inside what this type allows. */
function clamp() {
  for (const key of ['floors', 'width']) {
    const [name, lo, hi, usual] = entry[key]
    if (!name) continue
    spec[key] = Math.min(hi, Math.max(lo, spec[key] || usual))
  }
}

/** Builds one model off the page. Returns null if something newer was asked for. */
async function build(wanted) {
  const now = ++turn
  const made = await ask('build', wanted).catch(e => {
    say(`This one could not be built (${e.message}). Try another variation.`)
    return null
  })
  return now === turn ? made : null
}

async function make(keep, push = true) {
  entry = entries.find(e => e.id === spec.kind) ?? entry
  clamp()
  const wanted = request()
  const after = words().filter(w => w.startsWith('like:')).map(w => like(w.slice(5))).filter(Boolean)
  const title = after.length ? after.map(e => e[1]).join(' × ') : entry.name
  app.sheet.title(title, after.length
    ? after.length > 1 ? 'Crossed by the engine' : `Study after the work, ${after[0][2]}`
    : entry.place)
  app.sheet.busy(spec.rules ? 'Searching for a design that keeps your rules' : 'Designing')
  const now = ++turn
  const made = await ask('build', wanted).catch(e => {
    say(`This one could not be built (${e.message}). Try another variation.`)
    return null
  })
  // A newer request owns the screen, and its own progress.
  if (now !== turn) return
  app.sheet.busy(false)
  if (!made) return
  app.inside.stopDay()
  model = made
  // A merged building is named after the books it kept.
  const from = made.facts.find(f => f[0] === 'Merged from')
  if (from && !after.length) app.sheet.title(from[1], 'Every rule of both books, in one building')
  if (stage.ghost) stage.setGhost(false)
  stage.asked = spec.mood || undefined
  stage.show(model, keep && !stage.walk)
  remember({ ...wanted, ...(spec.mood && { mood: spec.mood }) }, push)
  app.inside.draw()
  app.compose.draw()
  app.rules.draw()
  app.out.draw()
  app.gallery.draw()
  app.sheet.draw()
  const facts = model.facts.filter(f => ['Height', 'Rooms', 'Dwellings', 'Houses', 'Buildings', 'Lots'].includes(f[0])).map(f => `${f[0].toLowerCase()} ${f[1]}`)
  say(`${count(model.triangles)} triangles in ${Math.round(model.took)} ms, ${facts.reverse().join(', ')}.`)
  $('#view').dataset.ready = spec.kind
  // The inspector walks through it once it is on the screen.
  ask('inspect').then(facts => {
    if (now !== turn) return
    model.facts = facts
    app.rules.draw()
    app.sheet.draw()
  }, () => {})
  if (first) {
    first = false
    app.sheet.fly()
  }
}

let queued = 0
function soon() {
  cancelAnimationFrame(queued)
  queued = requestAnimationFrame(() => make(true, false))
}

onRestore(link => {
  Object.assign(spec, BLANK, fromLink(link))
  make(false, false)
})

// The path tracer reports how far along the picture is.
function exposure(which, part) {
  const bar = $('#exposure')
  bar.hidden = which === 'none' || which === 'done'
  bar.value = which === 'rendering' ? part : 0
  bar.title = { building: 'Preparing the picture', compiling: 'Preparing the picture', rendering: 'Tracing light', denoising: 'Removing noise' }[which] ?? ''
  if (which === 'none' && typeof part === 'string') say(part)
}

// A click names the part under the pointer.
let down
$('#view').addEventListener('pointerdown', e => (down = [e.clientX, e.clientY]))
$('#view').addEventListener('pointerup', e => {
  if (!down || stage.walk || Math.hypot(e.clientX - down[0], e.clientY - down[1]) > 4) return
  const hit = stage.pick(e.clientX, e.clientY)
  stage.mark(hit ? hit.index : null)
  say(hit ? `${sentence(hit.name)}: ${hit.kind}, ${hit.material}${model.storeys.length ? `, floor ${hit.storey}` : ''}.` : '')
})

notes(app)
make(false)
// For tests and screenshots.
window.vitruvian = { ask, stage, choose, spec, make, app }
