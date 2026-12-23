// Fuse: what the building is, what is joined to it, which real works stand
// behind it, and the words of its grammar. A lock holds a word through every
// surprise; everything unlocked follows the seed.

import { $, el, sentence, count, many, padlock, press, pressed } from './dom.js'

const PLACES = [
  ['', "Engine's choice"],
  ['roof', 'On the roof'],
  ['sky', 'In the sky'],
  ['ground', 'On the ground'],
]
const EXTRA = ['library', 'study', 'gym', 'home cinema', 'music room', 'playroom', 'nursery', 'studio', 'spa', 'wine cellar', 'garage', 'breakfast room', 'family room', 'drawing room', 'pantry', 'laundry', 'chapel', 'tatami room', 'workshop', 'shop']
const BRIEF = [
  ['shape', 'Outline', [['', 'Usual'], ['free', 'Free'], ['block', 'Block'], ['L', 'L shape'], ['U', 'U shape'], ['court', 'Courtyard']]],
  ['axis', 'Plan line', [['', 'Any'], ['straight', 'Straight'], ['angled', 'Angled'], ['curved', 'Curved']]],
  ['build', 'Structure', [['', 'Usual'], ['timber frame', 'Timber frame'], ['brick', 'Brick'], ['stone', 'Stone'], ['earth', 'Earth'], ['solid timber panels', 'Solid timber panels'], ['concrete', 'Concrete'], ['steel frame', 'Steel frame']]],
  ['climate', 'Climate', [['', 'Any'], ['cold', 'Cold, with snow'], ['mild', 'Mild'], ['dry', 'Dry']]],
]
const PART = /^([a-z0-9-]+)(?::(\d+))?(?:\*(\d+))?(?:\/([^@]*))?(?:@(roof|sky|ground).*)?$/
// What a chapter of a book is about, in the words a reader would use.
const CHAPTER = { plan: 'Rooms and plan', form: 'Shape', light: 'Glass', make: 'Materials' }
// Weights the engine accepts, as stops a slider can rest on.
const STOPS = [0.05, 0.1, 0.25, 0.5, 0.75, 1, 1.5, 2, 3, 4, 6, 8, 12, 20]
const CHAPTER_STOPS = [0, ...STOPS]
const nearest = (list, v) => list.reduce((best, x, i) => (Math.abs(x - v) < Math.abs(list[best] - v) ? i : best), 0)
const times = v => `×${v < 1 ? v : Math.round(v * 100) / 100}`

/** `castle*2~make*4~light*3` as something to edit. */
function readBook(text) {
  const bits = text.trim().split('~')
  const [id, k] = bits[0].split('*')
  const out = { id: id.trim(), weight: Number(k) || 1, chapters: {} }
  for (const bit of bits.slice(1)) {
    const [name, n] = bit.split('*')
    if (name.trim()) out.chapters[name.trim()] = n === undefined ? 1 : Number(n) || 0
  }
  return out
}
const writeBook = b =>
  `${b.id}*${b.weight}${Object.entries(b.chapters).filter(([, v]) => v !== 1).map(([c, v]) => `~${c}*${v}`).join('')}`

/** `castle*2@sky` and the like, read back into something to edit. */
function readPart(text) {
  const m = PART.exec(text.trim())
  if (!m) return { kind: text.trim(), many: 1, place: '', rest: '' }
  return { kind: m[1], own: m[2] || '', many: Number(m[3] || 1), rest: m[4] || '', place: m[5] || '' }
}
const writePart = p =>
  `${p.kind}${p.own ? `:${p.own}` : ''}${p.many > 1 ? `*${p.many}` : ''}${p.rest ? `/${p.rest}` : ''}${p.place ? `@${p.place}` : ''}`

export function initCompose(app) {
  const { catalogue, spec } = app
  const { entries, styles, house, families, frames, grammars, designs, metals, examples } = catalogue

  // Every grammar the engine has, as families of words.
  const kinds = {
    tower: [...families.map(([name, ...list]) => ({ name, list })), { name: 'Frame', list: frames.map(f => [f, sentence(f)]) }],
    // A house keeps its outline and plan line in the brief, not here.
    house: house.map(([name, ...list], i) => ({ name, list, quiet: i < 2 })),
    ...Object.fromEntries(grammars.map(g => [g.id, g.families.map(([name, ...list]) => ({ name, list }))])),
  }
  const totals = { tower: designs, house: house.reduce((n, f) => n * (f.length - 1), 1), ...Object.fromEntries(grammars.map(g => [g.id, g.count])) }
  if (kinds.estate && kinds.house) {
    kinds.estate = [...kinds.estate, ...kinds.house.map(f => ({ ...f }))]
    totals.estate *= totals.house
  }
  const base = kind => (kind === 'estate' ? 'house' : kind)
  const grafts = entries.filter(e => !['Settlements', 'Space', 'Composed', 'Interiors'].includes(e.group))
  let hostLock = true

  /** A select of types, in the engine's own groups. */
  function typeSelect(list, label) {
    const s = el('select', { 'aria-label': label })
    if (label === 'Add something to join') s.add(new Option('Add a building…', ''))
    for (const group of new Set(list.map(e => e.group))) {
      const g = el('optgroup', { label: group })
      for (const e of list.filter(e => e.group === group)) g.append(new Option(e.name, e.id))
      s.append(g)
    }
    return s
  }

  // What it is.
  const hostPick = typeSelect(entries, 'What this is')
  hostPick.onchange = () => {
    const to = entries.find(e => e.id === hostPick.value)
    const parts = to.id === 'merged' ? 'castle*1,villa*1~make*4~light*3' : to.group === 'Composed' ? spec.parts : ''
    app.choose(hostPick.value, { rules: spec.rules, parts })
  }
  const hostKey = el('button', {
    type: 'button',
    className: 'lock',
    title: 'Hold this type through a surprise',
    'aria-pressed': 'true',
    'aria-label': 'Hold this type',
    onclick: () => {
      hostLock = !hostLock
      press(hostKey, hostLock)
      hostKey.replaceChildren(padlock(hostLock))
    },
  }, padlock(true))
  $('#host-row').append(hostPick, hostKey)

  // Sizes, where the type has them.
  const dials = {}
  for (const key of ['floors', 'width']) {
    const input = el('input', { type: 'range', id: key })
    const out = el('output')
    const name = el('span')
    const box = el('label', {}, name, input, out)
    input.oninput = () => {
      spec[key] = Number(input.value)
      out.textContent = input.value
      app.soon()
    }
    input.onchange = () => {
      app.stage.home()
      app.remember(true)
    }
    dials[key] = { box, input, out, name }
    $('#sizes').append(box)
  }

  // ---- books of rules, for a merged building ---------------------------
  const books = catalogue.books ?? []
  const chapters = catalogue.chapters ?? []
  const bookName = id => books.find(b => b[0] === id)?.[1] ?? id
  // With nothing asked for, the engine reads a castle and a villa; so does this.
  const shelf = () =>
    (spec.parts || 'castle*1,villa*1')
      .split(',')
      .filter(Boolean)
      .map(readBook)
      .filter(b => books.some(x => x[0] === b.id))
      .slice(0, 6)
  const keepBooks = list => {
    spec.parts = list.map(writeBook).join(',')
    app.make(false)
  }
  const bookAdd = $('#book-add')
  for (const [id, name] of books) bookAdd.add(new Option(name, id))
  bookAdd.onchange = () => {
    if (!bookAdd.value) return
    const list = shelf()
    if (!list.some(b => b.id === bookAdd.value)) list.push({ id: bookAdd.value, weight: 1, chapters: {} })
    bookAdd.value = ''
    keepBooks(list)
  }
  $('#book-why').onclick = () => app.sheet.show('rules')

  /** Two to four books, weighed at random: a shelf nobody would have chosen. */
  function newShelf() {
    const pool = books.map(b => b[0]).sort(() => Math.random() - 0.5)
    const n = 2 + Math.floor(Math.random() * Math.min(3, pool.length - 1))
    return pool.slice(0, n).map(id => `${id}*${STOPS[3 + Math.floor(Math.random() * 8)]}`).join(',')
  }

  /** One book: how much it counts, and the four chapters behind a flap. */
  function bookRow(b, i, list) {
    const name = el('b', {}, bookName(b.id))
    const slide = el('input', { type: 'range', min: 0, max: STOPS.length - 1, step: 1, value: nearest(STOPS, b.weight), 'aria-label': `How much the ${bookName(b.id).toLowerCase()} counts` })
    const out = el('output', {}, times(b.weight))
    slide.oninput = () => (out.textContent = times(STOPS[Number(slide.value)]))
    slide.onchange = () => {
      b.weight = STOPS[Number(slide.value)]
      keepBooks(list)
    }
    const drop = el('button', {
      type: 'button',
      className: 'drop',
      title: list.length < 3 ? 'The engine needs at least two books' : `Take the ${bookName(b.id).toLowerCase()} off the shelf`,
      disabled: list.length < 3,
      onclick: () => keepBooks(list.filter((_, k) => k !== i)),
    }, 'Remove')
    const scale = el('p', { className: 'scale' }, el('span', {}, 'gives way'), el('span', {}, 'insists'))
    const fine = el('div', { className: 'fine', hidden: true })
    for (const c of chapters) {
      const v = b.chapters[c] ?? 1
      const s = el('input', { type: 'range', min: 0, max: CHAPTER_STOPS.length - 1, step: 1, value: nearest(CHAPTER_STOPS, v) })
      const o = el('output', {}, times(v))
      s.oninput = () => (o.textContent = times(CHAPTER_STOPS[Number(s.value)]))
      s.onchange = () => {
        b.chapters[c] = CHAPTER_STOPS[Number(s.value)]
        keepBooks(list)
      }
      fine.append(el('label', {}, CHAPTER[c] ?? sentence(c), s, o))
    }
    const tune = el('button', {
      type: 'button',
      className: 'tune',
      'aria-expanded': 'false',
      onclick: () => {
        fine.hidden = !fine.hidden
        tune.setAttribute('aria-expanded', String(!fine.hidden))
        tune.textContent = fine.hidden ? 'Fine tune' : 'Done'
      },
    }, 'Fine tune')
    return el('div', { className: 'book' }, name, out, slide, scale, tune, drop, fine)
  }

  /** The shelf drawn as one bar: how loudly each book argues, side by side. */
  function balance(list) {
    const all = list.reduce((s, b) => s + b.weight, 0)
    return el('div', { className: 'balance' }, ...list.map(b =>
      el('span', { style: `flex: ${b.weight}` }, el('i', {}), `${bookName(b.id)} ${Math.round((b.weight / all) * 100)}%`)))
  }

  function drawBooks() {
    const on = spec.kind === 'merged'
    $('#books').hidden = !on || !books.length
    if ($('#books').hidden) return
    const list = shelf()
    $('#book-rows').replaceChildren(balance(list), ...list.map((b, i) => bookRow(b, i, list)))
    bookAdd.disabled = list.length >= 6
    bookAdd.options[0].text = list.length >= 6 ? 'Six books is the most it reads' : 'Add a book…'
    const verdicts = app.model?.merged ?? []
    const how = app.model?.facts.find(f => f[0] === 'Rules merged')
    $('#book-sum').textContent = how ? `${sentence(how[1])}.` : ''
    $('#book-why').hidden = !verdicts.length
    $('#book-why').textContent = `Read all ${many(verdicts.length, 'argument')}`
  }

  // Joined to it.
  const adder = typeSelect(grafts, 'Add something to join')
  adder.id = 'graft-add'
  $('#graft-add').replaceWith(adder)
  adder.onchange = () => {
    if (!adder.value) return
    const pick = adder.value
    adder.value = ''
    const now = recipe()
    const host = entries.find(e => e.id === spec.kind)
    if (host.group !== 'Composed') {
      const keep = grafts.some(e => e.id === spec.kind) ? [spec.kind] : []
      app.choose('fusion', { parts: [...keep, pick].join(','), rules: spec.rules, seed: spec.seed })
      return
    }
    spec.parts = [...now, pick].join(',')
    app.make(false)
  }
  const written = () => app.model?.facts.find(f => f[0] === 'Recipe')?.[1] ?? ''
  const recipe = () => (spec.parts ? spec.parts.split(',').filter(Boolean) : written().split(',').filter(Boolean))

  function drawGrafts() {
    // Some types are also books of rules, under the same name. Where the name
    // matches, the type on screen really is the book, so the offer is honest.
    const asBook = books.find(b => b[0] === spec.kind && b[1] === entries.find(e => e.id === spec.kind)?.name)
    $('#as-book').hidden = !asBook
    if (asBook) {
      const rest = books.filter(b => b[0] !== asBook[0])
      const other = rest[(spec.seed + asBook[0].length) % rest.length]
      $('#as-book-note').textContent = `Joining puts two buildings on one site. Merging puts both books of rules into one building: the ${asBook[1].toLowerCase()} and the ${other[1].toLowerCase()} argue out every wish, and what they settle on is what gets built.`
      $('#as-book-go').textContent = `Merge with the ${other[1].toLowerCase()}`
      $('#as-book-go').onclick = () =>
        app.choose('merged', { rules: spec.rules, parts: `${asBook[0]}*1,${other[0]}*1` })
    }
    $('#graft').hidden = spec.kind === 'merged'
    if ($('#graft').hidden) return
    const host = entries.find(e => e.id === spec.kind)
    const own = !!spec.parts
    const list = recipe()
    $('#graft-note').textContent = host.group !== 'Composed'
      ? grafts.some(e => e.id === spec.kind)
        ? 'Add a second building and the engine fuses them: this type becomes one of the parts.'
        : 'Add a building and the engine starts a fusion. This type cannot be a part of one, so it is left behind.'
      : own
        ? 'The engine grafts these onto the host and settles the ground between them.'
        : list.length
          ? 'The seed wrote this recipe. Change a row and it becomes yours.'
          : 'Nothing is grafted on yet. Add a building and the engine finds it a place.'
    const rows = list.map((text, i) => {
      const p = readPart(text)
      const name = entries.find(e => e.id === p.kind)?.name ?? p.kind
      const change = () => {
        const list = recipe()
        list[i] = writePart(p)
        spec.parts = list.join(',')
        app.make(false)
      }
      const kind = typeSelect(grafts, `Part ${i + 1}`)
      kind.value = p.kind
      if (kind.value !== p.kind) kind.add(new Option(name, p.kind, true, true))
      kind.onchange = () => ((p.kind = kind.value), change())
      const place = el('select', { 'aria-label': `Where part ${i + 1} goes` })
      for (const [v, t] of PLACES) place.add(new Option(t, v))
      place.value = p.place
      place.onchange = () => ((p.place = place.value), change())
      const many = el('select', { 'aria-label': `How many of part ${i + 1}` })
      for (let n = 1; n <= 8; n++) many.add(new Option(`×${n}`, n))
      many.value = String(Math.min(8, p.many))
      many.onchange = () => ((p.many = Number(many.value)), change())
      const drop = el('button', {
        type: 'button',
        title: `Take the ${name.toLowerCase()} out`,
        'aria-label': `Remove ${name}`,
        onclick: () => {
          const list = recipe().filter((_, k) => k !== i)
          spec.parts = list.join(',')
          app.make(false)
        },
      }, '×')
      return el('div', { className: 'graft' }, kind, place, many, drop)
    })
    $('#graft-rows').replaceChildren(...rows)
    $('#graft').hidden = false
  }

  // After real works.
  const likeA = $('#like-a')
  const likeB = $('#like-b')
  const mates = () => app.words().filter(w => w.startsWith('like:')).map(w => w.slice(5))
  function crossed(a, b) {
    const own = app.words().filter(w => !w.startsWith('like:') && !/^\d+$/.test(w))
    spec.moves = [a && `like:${a}`, b && `like:${b}`, ...own].filter(Boolean).join(',')
    app.make(true)
  }
  likeA.onchange = () => crossed(likeA.value, likeA.value ? likeB.value : '')
  likeB.onchange = () => {
    const a = likeA.value || examples.find(x => app.kindFor(x[3]) === base(app.kindOf()) && x[0] !== likeB.value)?.[0] || ''
    crossed(a, likeB.value)
  }

  // Words, one row per family, each with its lock.
  for (const kind in kinds) {
    for (const f of kinds[kind]) {
      if (f.quiet) continue
      f.select = el('select')
      f.select.add(new Option('Free', ''))
      for (const [id, text] of f.list) f.select.add(new Option(text, id))
      f.key = el('button', { type: 'button', className: 'lock', 'aria-pressed': 'false' }, padlock(false))
      f.row = el('div', { className: 'word' }, el('label', {}, f.name, f.select), f.key)
      f.select.onchange = () => {
        const ids = f.list.map(l => l[0])
        spec.moves = [...app.words().filter(w => !ids.includes(w) && !/^\d+$/.test(w)), f.select.value].filter(Boolean).join(',')
        app.make(true)
      }
      f.key.onclick = () => {
        const ids = f.list.map(l => l[0])
        const kept = app.words().filter(w => !ids.includes(w) && !/^\d+$/.test(w))
        spec.moves = pressed(f.key) ? kept.join(',') : [...kept, f.now].filter(Boolean).join(',')
        app.make(true)
      }
      $('#words-rows').append(f.row)
    }
  }
  $('#number').onchange = () => {
    const kind = app.kindOf()
    const n = Math.min(Number($('#number').value.replace(/[^0-9]/g, '')) || 0, totals[kind] ?? 1)
    numbered(n)
  }
  function numbered(n) {
    spec.moves = n ? String(n) : ''
    if (base(app.kindOf()) === 'house') Object.assign(spec, { style: 'invented', shape: '', axis: '', build: '' })
    app.make(true)
  }

  // The brief of a house.
  const briefRows = []
  for (const [key, name, list] of BRIEF) {
    const s = el('select')
    for (const [v, t] of list) s.add(new Option(t, v))
    s.onchange = () => {
      spec[key] = s.value
      app.make(true)
    }
    briefRows.push({ key, select: s, box: el('label', {}, name, s) })
  }
  for (const [key, name, most] of [['beds', 'Bedrooms', 8], ['baths', 'Bathrooms', 6]]) {
    const s = el('select')
    s.add(new Option('Usual', ''))
    for (let n = 1; n <= most; n++) s.add(new Option(String(n), n))
    s.onchange = () => {
      spec[key] = Number(s.value) || 0
      app.make(true)
    }
    briefRows.unshift({ key, select: s, box: el('label', {}, name, s) })
  }
  const styleBox = (() => {
    const s = el('select', { id: 'style' })
    for (const v of styles) s.add(new Option(v === 'invented' ? 'Designed for this one' : sentence(v.replace('-', ' ')), v))
    s.onchange = () => {
      spec.style = s.value
      app.make(true)
    }
    return { key: 'style', select: s, box: el('label', {}, 'Style', s) }
  })()
  const extraPick = el('select', { 'aria-label': 'Add a room' })
  extraPick.add(new Option('Add a room…', ''))
  for (const r of EXTRA) extraPick.add(new Option(sentence(r), r))
  extraPick.onchange = () => {
    if (!extraPick.value) return
    spec.rooms = [...extras(), extraPick.value].join(',')
    extraPick.value = ''
    app.make(true)
  }
  const extrasBox = el('div', { className: 'row wrap' })
  const extras = () => (spec.rooms || '').split(',').filter(Boolean)
  $('#brief-rows').append(styleBox.box, ...briefRows.map(r => r.box), extraPick, extrasBox)

  function drawBrief() {
    const entry = app.entry
    const housely = app.isHouse(entry)
    const roomy = app.planned(entry)
    styleBox.box.hidden = !app.styled(entry)
    styleBox.select.value = spec.style || entry.style || ''
    for (const r of briefRows) {
      r.box.hidden = r.key === 'beds' || r.key === 'baths' ? !roomy : !housely
      r.select.value = spec[r.key] || ''
    }
    extraPick.hidden = !housely
    extrasBox.hidden = !housely
    extrasBox.replaceChildren(...extras().map((r, i) =>
      el('button', {
        type: 'button',
        title: `Remove the ${r.split(':')[0]}`,
        onclick: () => {
          spec.rooms = extras().filter((_, k) => k !== i).join(',')
          app.make(true)
        },
      }, `${r.split(':')[0]} ×`)))
    $('#brief').hidden = !housely && !app.styled(entry)
  }

  function drawWords() {
    const kind = app.kindOf()
    const fact = app.model?.facts.find(f => f[0] === 'Design number')
    for (const k in kinds) for (const f of kinds[k]) if (f.row) f.row.hidden = k !== kind
    $('#words').hidden = !fact || !kinds[kind]
    if ($('#words').hidden) return
    const number = Number(fact[1].split(' ')[0])
    $('#number').value = number.toLocaleString('en')
    $('#number-box').lastChild.title = `1 to ${count(totals[kind] ?? 0)}`
    $('#words-count').textContent = `${count(totals[kind] ?? 0)} in this grammar`
    // Take the number apart, last family first. A tower's frame and trim lead.
    let n = number - 1
    const sized = kind === 'tower' ? kinds.tower.slice(0, 7) : kinds[kind]
    const pick = []
    for (let f = sized.length - 1; f >= 0; f--) {
      pick[f] = n % sized[f].list.length
      n = Math.floor(n / sized[f].list.length)
    }
    if (kind === 'tower') pick[7] = Math.floor(n / metals)
    const fixed = app.words()
    const whole = fixed.some(w => /^\d+$/.test(w))
    kinds[kind].forEach((f, i) => {
      if (!f.select) return
      const now = f.list[pick[i]] ?? f.list[0]
      f.now = now?.[0]
      f.select.options[0].text = whole ? now[1] : `Free: ${now[1].toLowerCase()}`
      f.select.value = f.list.map(l => l[0]).find(id => fixed.includes(id)) || ''
      const shut = !!f.select.value
      f.row.classList.toggle('set', shut)
      press(f.key, shut)
      f.key.replaceChildren(padlock(shut))
      f.key.title = shut ? `Let ${f.name.toLowerCase()} follow the seed` : `Hold ${now[1].toLowerCase()}`
      f.key.setAttribute('aria-label', f.key.title)
    })
  }

  function drawAfter() {
    const kind = base(app.kindOf())
    const list = examples.filter(e => app.kindFor(e[3]) === kind)
    const [a, b] = mates()
    $('#after').hidden = !list.length
    if (!list.length) return
    likeA.replaceChildren(new Option('Nothing', ''), ...list.map(e => new Option(e[1], e[0])))
    likeB.replaceChildren(new Option('Crossed with nothing', ''), ...list.filter(e => e[0] !== a).map(e => new Option(e[1], e[0])))
    likeA.value = a ?? ''
    likeB.value = b ?? ''
    likeB.disabled = !a
  }

  return {
    draw() {
      hostPick.value = spec.kind
      drawBooks()
      drawGrafts()
      drawAfter()
      drawWords()
      drawBrief()
      for (const key of ['floors', 'width']) {
        const [name, lo, hi, usual] = app.entry[key]
        const d = dials[key]
        d.box.hidden = !name
        if (!name) continue
        Object.assign(d.input, { min: lo, max: hi })
        spec[key] = Math.min(hi, Math.max(lo, spec[key] || usual))
        d.input.value = spec[key]
        d.name.textContent = name
        d.out.textContent = spec[key]
      }
    },
    /** A new design that keeps every lock. */
    surprise() {
      const locked = app.words().filter(w => !/^\d+$/.test(w))
      const seed = 1 + Math.floor(Math.random() * 99999)
      if (!hostLock) {
        const pool = Math.random() < 0.4 ? entries.filter(e => e.group === 'Composed') : entries
        const to = pool[Math.floor(Math.random() * pool.length)]
        app.choose(to.id, { seed, rules: spec.rules, parts: to.id === 'merged' ? newShelf() : '' })
        return
      }
      // A held merge still gets a new shelf: that is where its variety lives.
      if (spec.kind === 'merged' && books.length > 1) spec.parts = newShelf()
      spec.moves = locked.join(',')
      spec.seed = seed
      app.make(false)
    },
    totals,
  }
}
