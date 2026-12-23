import './style.css'
import { loadCore } from './core.js'
import { Stage } from './stage.js'

const $ = s => document.querySelector(s)
const metres = v => `${v.toFixed(1)} m`

const core = await fetch(new URL('core.wasm', document.baseURI)).then(r => r.arrayBuffer()).then(loadCore).catch(e => {
  $('#tag').textContent = `The generator did not load (${e.message}). Reload the page to try again.`
  throw e
})
const { entries, styles, rules } = core.catalogue
const stage = new Stage($('#view'), core.catalogue.materials)
const styled = e => ['Homes', 'Work and public'].includes(e.group) && e.style

const start = Object.fromEntries(new URLSearchParams(location.hash.slice(1)))
const spec = {
  kind: entries.some(e => e.id === start.kind) ? start.kind : 'tower-setback',
  style: styles.includes(start.style) ? start.style : '',
  seed: Number.parseInt(start.seed) || 1,
  floors: Number.parseInt(start.floors) || 0,
  width: Number.parseInt(start.width) || 0,
}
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
    const e = entries.find(x => x.id === el.dataset.id)
    el.hidden = !`${e.name} ${e.place} ${e.group}`.toLowerCase().includes(q)
    any ||= !el.hidden
  }
  head.hidden = !any
}
for (const s of styles) $('#style').add(new Option(s[0].toUpperCase() + s.slice(1).replace('-', ' '), s))

function choose(id) {
  Object.assign(spec, { kind: id, style: '', seed: 1, floors: 0, width: 0 })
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

function make(keep) {
  entry = entries.find(e => e.id === spec.kind)
  dial('floors')
  dial('width')
  $('#style-box').hidden = !styled(entry)
  if (styled(entry)) spec.style ||= entry.style
  $('#style').value = spec.style
  const ask = Object.fromEntries(Object.entries(spec).filter(([k, v]) => v && (k !== 'style' || styled(entry)) && (!['floors', 'width'].includes(k) || entry[k][0])))
  const t = performance.now()
  model = core.build(ask)
  const took = performance.now() - t
  stage.show(model, keep)
  history.replaceState(null, '', `#${new URLSearchParams(ask)}`)
  for (const b of $('#types').querySelectorAll('button')) b.setAttribute('aria-current', b.dataset.id === spec.kind)
  $('#name h2').textContent = entry.name
  $('#name p').textContent = entry.place
  document.title = `${entry.name}, Vitruvian`
  cut = null
  $('#ruler').hidden = stage.settlement
  $('#cut').max = stage.box.max.z.toFixed(2)
  $('#cut').value = $('#cut').max
  press('#ghost', false)
  press('#walk', false)
  $('#ghost').onclick.off?.()
  closePlan()
  $('#plan-of').disabled = !model.spaces.length
  $('#export [value=svg]').disabled = !model.spaces.length
  drawRuler()
  const facts = model.facts.filter(f => ['Height', 'Rooms', 'Dwellings', 'Houses', 'Buildings'].includes(f[0])).map(f => `${f[0].toLowerCase()} ${f[1]}`)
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

// The section ruler.
function drawRuler() {
  if (!model || stage.settlement) return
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
addEventListener('resize', drawRuler)

const storeyAt = z => {
  let f = 0
  model.storeys.forEach((s, i) => s[0] <= z && (f = i))
  return f
}
function drawPlan() {
  const f = cut === null ? 0 : storeyAt(cut)
  $('#plan div').innerHTML = core.plan(f)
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
$('#ghost').onclick.off = () => stage.setGhost(false)
$('#walk').onclick = () => {
  if (stage.walk) {
    stage.leave()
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
  cut = null
  $('#cut').value = $('#cut').max
  stage.setCut(null)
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
for (const b of document.querySelectorAll('[data-close]')) b.onclick = () => (b.dataset.close === 'plan' ? closePlan() : $('#rules').close())
$('#rules').onclick = e => e.target === $('#rules') && $('#rules').close()

$('#export').onchange = async e => {
  const type = e.target.value
  e.target.value = ''
  const data = {
    glb: () => stage.glb(), obj: () => core.obj(), ifc: () => core.ifc(),
    svg: () => core.plan(cut === null ? 0 : storeyAt(cut)),
    png: () => new Promise(done => stage.canvas.toBlob(done)),
  }[type]
  const a = document.createElement('a')
  a.href = URL.createObjectURL(new Blob([await data()]))
  a.download = `${spec.kind}-${spec.seed}.${type}`
  a.click()
  setTimeout(() => URL.revokeObjectURL(a.href), 5000)
  say(`Saved ${a.download}.`)
}

clock()
make(false)
// For tests and screenshots.
window.vitruvian = { core, stage, choose, spec, make }
