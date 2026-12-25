// The sheet itself: the title block, the tool rail, the keys, and the one
// opening move of the camera.

import { $, $$, el, count, press, pressed, calm } from './dom.js'
import { canBack, canForward, goBack, goForward, copyLink } from './store.js'

const SIZE = ['Height', 'Net floor area', 'Span', 'Lots', 'Buildings', 'Dwellings']
const TOOLS = [
  ['browse', '#t-browse', 'b'],
  ['fuse', '#t-fuse', 'f'],
  ['rules', '#t-rules', 'r'],
  ['inside', '#t-inside', 'i'],
  ['export', '#t-export', 'e'],
]
const KEYS = [
  ['B', 'Browse every type and real work'],
  ['F', 'Merge: the books of rules, and what is joined to it'],
  ['R', 'Rules: how they merged, what you ask for, what was measured'],
  ['I', 'Look inside: walk, section, plan, light'],
  ['E', 'Export'],
  ['S', 'Surprise me, keeping every lock'],
  ['N', 'The next seed'],
  ['W', 'Walk in, or come back out'],
  ['X', 'X-ray the shell'],
  ['P', 'Trace light for a finished picture'],
  ['H', 'Hide everything but the building'],
  ['D', 'Light or dark sheet'],
  ['← →', 'Back and forward through your designs'],
  ['W A S D', 'Walk, while inside. Shift to run, Space to jump, hold F to fly'],
  ['Esc', 'Close what is open'],
]

export function initSheet(app) {
  let more = false
  let flying = 0

  // The switches lose their second word where there is no room for it.
  const narrow = matchMedia('(max-width: 760px)')
  const label = () => {
    const dark = document.documentElement.dataset.sheet === 'dark'
    $('#theme').textContent = narrow.matches ? (dark ? 'Light' : 'Dark') : dark ? 'Light sheet' : 'Dark sheet'
    $('#hide').textContent = narrow.matches ? 'Hide' : 'Hide chrome'
  }
  narrow.addEventListener('change', label)

  // ---- light and dark ---------------------------------------------------
  const sheet = want => {
    document.documentElement.dataset.sheet = want
    try {
      localStorage.setItem('vitruvian-sheet', want)
    } catch {}
    label()
  }
  let kept = null
  try {
    kept = localStorage.getItem('vitruvian-sheet')
  } catch {}
  sheet(kept ?? (matchMedia('(prefers-color-scheme: dark)').matches ? 'dark' : 'light'))
  $('#theme').onclick = () => sheet(document.documentElement.dataset.sheet === 'dark' ? 'light' : 'dark')

  // ---- drawers ----------------------------------------------------------
  let open = null
  function show(name) {
    if (name === 'browse') {
      shut()
      app.thumbs.wake(true)
      $('#browse').showModal()
      $('#find').focus()
      return
    }
    if (open === name) return shut()
    shut()
    open = name
    $(`#d-${name}`).hidden = false
    press($(TOOLS.find(t => t[0] === name)[1]), true)
    document.body.classList.add('drawered')
    document.body.classList.toggle('wide', $(`#d-${name}`).classList.contains('wide'))
    // The drawer's own name takes focus, not its first control: a select with
    // focus would swallow the next letter key as a jump to an option.
    const head = $(`#d-${name}`).querySelector('h2')
    head.tabIndex = -1
    head.focus({ preventScroll: true })
  }
  function shut() {
    if (!open) return
    $(`#d-${open}`).hidden = true
    press($(TOOLS.find(t => t[0] === open)[1]), false)
    open = null
    document.body.classList.remove('drawered', 'wide')
  }
  for (const [name, id] of TOOLS) $(id).onclick = () => show(name)
  for (const b of $$('[data-close]')) {
    const name = b.dataset.close
    if (name === 'plan') continue
    b.onclick = () => (name === 'browse' || name === 'help' ? $(`#${name}`).close() : shut())
  }
  $('#browse').onclose = () => {
    app.thumbs.wake(false)
    app.reshow()
    $('#t-browse').focus()
  }

  // ---- hide the chrome --------------------------------------------------
  const bare = on => {
    document.body.classList.toggle('bare', on)
    $('#show').hidden = !on
    if (on) shut()
    else $('#hide').focus()
  }
  $('#hide').onclick = () => bare(true)
  $('#show').onclick = () => bare(false)

  // ---- the title block --------------------------------------------------
  $('#block-more').onclick = () => {
    more = !more
    $('#block-more').setAttribute('aria-expanded', String(more))
    $('#block-more').textContent = more ? 'Less' : 'Details'
    $('#block').classList.toggle('open', more)
    draw()
  }
  $('#back').onclick = goBack
  $('#forward').onclick = goForward
  $('#again').onclick = () => {
    app.spec.seed += 1
    app.make(true)
  }
  $('#dice').onclick = () => app.compose.surprise()
  $('#link').onclick = async () => {
    const won = await copyLink(app.request())
    app.say(won ? 'A link to this design is on your clipboard.' : `Copy it from the address bar: ${location.href}`)
  }
  $('#photos').onclick = () => {
    app.stage.photoOn = !pressed($('#photos'))
    press($('#photos'), app.stage.photoOn)
    app.stage.moved()
    if (!app.stage.photoOn) $('#exposure').hidden = true
  }

  function cell(name, value, how) {
    const dd = el('dd', {}, value)
    if (how) dd.className = how
    return el('div', {}, el('dt', {}, name), dd)
  }
  function draw() {
    const model = app.model
    if (!model) return
    const fact = n => model.facts.find(f => f[0] === n)?.[1]
    const failed = model.checks.reduce((n, c) => n + c.failed, 0)
    const tested = model.checks.reduce((n, c) => n + c.tested, 0)
    const seen = Number(/finds (\d+) fault/.exec(fact('Status') ?? '')?.[1] ?? 0)
    const unmet = (model.asked ?? []).filter(a => !a.ok).length
    // A model whose structure was never calculated is a picture, and says so
    // before it says anything about rules it happens to keep.
    const picture = (fact('Structure verdict') ?? '').startsWith('Not calculated')
    const stamp = el('button', {
      type: 'button',
      className: `stamp${failed || unmet || seen || picture ? ' bad' : ''}`,
      onclick: () => show('rules'),
    }, picture ? 'a picture, not calculated' : unmet ? `${count(unmet)} of yours unmet` : failed ? `concept, ${count(failed)} of ${count(tested)} fail` : seen ? `concept, ${count(seen)} faults seen` : tested ? `all ${count(tested)} pass` : 'none to check')
    const cells = [cell('Type', app.entry.name), cell('Seed', String(app.spec.seed))]
    const size = SIZE.find(n => fact(n))
    if (size) cells.push(cell(size, fact(size)))
    cells.push(el('div', {}, el('dt', {}, 'Rules'), el('dd', {}, stamp)))
    if (more) {
      for (const [k, v] of model.facts) {
        if (k === size) continue
        cells.push(cell(k, k === 'Design number' ? v.split(' ')[0] : v))
      }
      cells.push(cell('Triangles', count(model.triangles)))
      cells.push(cell('Drawn in', `${Math.round(model.took)} ms`))
    }
    $('#block-facts').replaceChildren(...cells)
    $('#back').disabled = !canBack()
    $('#forward').disabled = !canForward()
  }

  // ---- the opening move -------------------------------------------------
  /** One slow rise onto the building, the first time it is shown. */
  function fly() {
    if (calm()) return
    const stage = app.stage
    const mid = stage.controls.target.clone()
    const end = stage.camera.position.clone()
    const d = end.clone().sub(mid)
    const turn = -0.5
    const start = mid.clone().add({
      x: (d.x * Math.cos(turn) - d.z * Math.sin(turn)) * 1.5,
      y: Math.max(d.y * 0.22, stage.size.z * 0.03),
      z: (d.x * Math.sin(turn) + d.z * Math.cos(turn)) * 1.5,
    })
    const run = ++flying
    const t0 = performance.now()
    const span = 3400
    const stop = () => (flying += 1)
    for (const ev of ['pointerdown', 'wheel', 'keydown']) addEventListener(ev, stop, { once: true, passive: true })
    const move = now => {
      if (run !== flying) return
      const k = Math.min(1, (now - t0) / span)
      const e = k < 0.5 ? 4 * k * k * k : 1 - (-2 * k + 2) ** 3 / 2
      stage.camera.position.set(start.x + (end.x - start.x) * e, start.y + (end.y - start.y) * e, start.z + (end.z - start.z) * e)
      stage.controls.target.copy(mid)
      stage.moved()
      if (k < 1) requestAnimationFrame(move)
    }
    requestAnimationFrame(move)
  }

  // ---- the keys ----------------------------------------------------------
  $('#help-body').append(
    el('p', {}, 'Vitruvian generates buildings and settlements from rules and a seed. Nothing is drawn by hand and no mesh or photograph is shipped with it: every picture here, thumbnails included, is made by the engine in this browser.'),
    el('h3', {}, 'Merging rules'),
    el('p', {}, 'A building type is a book: what it wants, how much, and why. A castle wants walls that stop a stone; a modern villa wants thin planes. Open Merge, put two to six books on the shelf, and the engine builds the one building that answers all of them at once — arguing each wish out and writing down how it was settled. Weigh a book higher and it wins more of those arguments.'),
    el('h3', {}, 'Keys'),
    el('dl', {}, ...KEYS.flatMap(([k, what]) => [el('dt', {}, k), el('dd', {}, what)])),
    el('h3', {}, 'Honest wording'),
    el('p', {}, 'This is a design study, not a permit check. Rules carry the source they come from, and the structure is a first sizing. A licensed engineer, a licensed architect and the authority must approve it before anything is built.'),
  )
  $('#helps').onclick = () => $('#help').showModal()

  addEventListener('keydown', e => {
    if (e.metaKey || e.ctrlKey || e.altKey) return
    // A letter typed into a text field belongs to the field. A letter typed at
    // a select would only jump between its options, which is worth less than a
    // shortcut that keeps working wherever the hand happens to be; the arrow
    // keys still belong to the select, since that is how it is operated.
    const field = e.target.matches?.('input, textarea') || e.target.isContentEditable
    const picker = e.target.matches?.('select')
    if (e.key === 'Escape') {
      if ($('#browse').open) return $('#browse').close()
      if ($('#help').open) return $('#help').close()
      if (document.body.classList.contains('bare')) return bare(false)
      if (!$('#plan').hidden) return app.inside.closePlan()
      return shut()
    }
    if (field || $('#browse').open || $('#help').open) return
    // Inside, the keys belong to the one who walks.
    if (app.stage.walk && e.key !== '?') return
    const k = e.key.toLowerCase()
    const act = go => {
      e.preventDefault()
      go()
    }
    if (k === '?') return act(() => $('#help').showModal())
    if (k === 'h') return act(() => bare(!document.body.classList.contains('bare')))
    if (k === 'd') return act(() => $('#theme').click())
    if (k === 'p') return act(() => $('#photos').click())
    if (k === 'n') return act(() => $('#again').click())
    if (k === 's') return act(() => $('#dice').click())
    if (k === 'x' && !app.stage.walk) return act(() => $('#ghost').click())
    if (k === 'w' && !app.stage.walk) return act(() => $('#walk').click())
    if (picker) return
    if (e.key === 'ArrowLeft' && !app.stage.walk) return goBack()
    if (e.key === 'ArrowRight' && !app.stage.walk) return goForward()
    const tool = TOOLS.find(t => t[2] === k)
    if (tool) {
      e.preventDefault()
      show(tool[0])
    }
  })

  // ---- what is being built ------------------------------------------------
  let since = 0
  let timer = 0
  return {
    draw,
    fly,
    show,
    busy(what) {
      document.body.classList.toggle('busy', !!what)
      $('#work').hidden = !what
      clearInterval(timer)
      if (!what) return
      since = performance.now()
      $('#work-what').textContent = what
      timer = setInterval(() => {
        const s = Math.round((performance.now() - since) / 1000)
        if (s >= 2) $('#work-what').textContent = `${what}, ${s} s`
      }, 500)
    },
    title(name, under) {
      $('#title').textContent = name
      $('#under').textContent = under
      document.title = `${name}, Vitruvian`
    },
  }
}
