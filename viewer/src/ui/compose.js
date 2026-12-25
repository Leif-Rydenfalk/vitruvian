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
// The two types that are built from books of art, not of buildings.
const ARTY = new Set(['art-tower', 'art-town'])
// One room under the rules of several styles at once.
const INSIDE = 'room-merge'
const ROOMS = ['in-great-hall', 'in-library', 'in-dining', 'in-living', 'in-bar', 'in-throne', 'in-bedchamber', 'in-kitchen', 'in-reception', 'in-music', 'in-pool', 'in-chapel']
// A small drawing of each way of merging: 32 by 32, the figure in the middle.
const SIGN = {
  together: 'M5 16a7 7 0 1 0 14 0 7 7 0 1 0-14 0M13 16a7 7 0 1 0 14 0 7 7 0 1 0-14 0',
  rise: 'M13 26v-6l6-4v-6M19 10l-3-3 3-3 3 3zM10 26h12M13 20h6',
  sides: 'M16 5v22M8 27V9l8-4M24 27V12l-8-7M11 13h2M11 17h2M11 21h2',
  strands: 'M12 27c8-5-8-11 0-16M20 27c-8-5 8-11 0-16M12 19h8M12 13h8',
  patches: 'M7 25V7h18v18zM7 15h8V7M15 15h10M15 15v10',
  around: 'M16 5l10 6v10l-10 6-10-6V11zM16 11a5 5 0 1 0 0 10 5 5 0 0 0 0-10',
  settle: 'M5 27V5h22v22zM10 27v-8h12v8M16 5v14',
  fill: 'M4 27V5h24v22zM10 27v-7a3 3 0 0 1 3-3h6a3 3 0 0 1 3 3v7zM10 22h12',
  graft: 'M16 27V13M16 13c0-5 4-6 8-8M16 18c0-4-3-5-6-6M13 11a3 3 0 1 1 6 0 3 3 0 0 1-6 0',
}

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
    const parts =
      to.id === 'merged' ? 'castle*1,villa*1~make*4~light*3'
      : ARTY.has(to.id) ? 'rose-window*1,circuit*1'
      : to.id === INSIDE ? 'as-gothic*1,as-hightech*1'
      : to.group === 'Composed' ? spec.parts
      : ''
    app.choose(hostPick.value, { rules: spec.rules, parts, moves: ARTY.has(to.id) ? 'rise' : to.id === INSIDE ? 'in-library,settle' : '' })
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

  // ---- every number a rule draws, as a slider of its own ------------------
  const asked = () => new Map((spec.set || '').split(',').filter(Boolean).map(p => p.split('=')))
  const setRows = new Map()
  let setKind = ''
  const setTo = (id, value) => {
    const map = asked()
    if (value === null) map.delete(id)
    else map.set(id, value)
    spec.set = [...map].map(p => p.join('=')).join(',')
  }
  $('#set-clear').onclick = () => {
    spec.set = ''
    app.soon()
    app.remember(true)
  }
  const drawSet = () => {
    const list = app.entry.dials ?? []
    $('#set').hidden = !list.length
    if (setKind !== spec.kind) {
      setKind = spec.kind
      setRows.clear()
      const groups = new Map()
      for (const [id, group, label, lo, hi, step] of list) {
        const input = el('input', { type: 'range', min: lo, max: hi, step, 'aria-label': label })
        const out = el('output')
        const free = el('button', { type: 'button', className: 'plain', title: 'Let the rule choose' }, '×')
        input.oninput = () => {
          setTo(id, input.value)
          out.textContent = input.value
          app.soon()
        }
        input.onchange = () => app.remember(true)
        free.onclick = () => {
          setTo(id, null)
          app.soon()
          app.remember(true)
        }
        if (!groups.has(group)) groups.set(group, [])
        groups.get(group).push(el('div', { className: 'set-row' }, el('label', {}, el('span', {}, label), input, out), free))
        setRows.set(id, { input, out, free, step })
      }
      $('#set-rows').replaceChildren(...[...groups].map(([name, rows], i) => el('details', i ? {} : { open: true }, el('summary', {}, name), ...rows)))
    }
    const fact = app.model?.facts.find(f => f[0] === 'Set by the rules')?.[1] ?? ''
    const drawn = new Map(fact.split(',').filter(Boolean).map(p => p.split('=')))
    const map = asked()
    for (const [id, row] of setRows) {
      const mine = map.has(id)
      const value = map.get(id) ?? drawn.get(id)
      row.free.hidden = !mine
      row.input.classList.toggle('mine', mine)
      if (value !== undefined && document.activeElement !== row.input) row.input.value = value
      row.out.textContent = value === undefined ? 'free' : String(Number(Number(value).toFixed(2)))
    }
    $('#set-clear').hidden = !map.size
  }

  // ---- shelves of rules: of building types, and of works of art ---------
  const books = catalogue.books ?? []
  const chapters = catalogue.chapters ?? []
  const art = catalogue.art ?? []
  const looks = catalogue.looks ?? []
  const waysOf = (kind = spec.kind) => (ARTY.has(kind) ? catalogue.ways ?? [] : kind === INSIDE ? catalogue.mixes ?? [] : [])
  // A way of merging, and for a room also which room it is.
  const anyWay = kind => {
    const list = waysOf(kind)
    if (!list.length) return ''
    const way = list[Math.floor(Math.random() * list.length)][0]
    return kind === INSIDE ? `${ROOMS[Math.floor(Math.random() * ROOMS.length)]},${way}` : way
  }
  const towers = examples.filter(e => e[3] === 'tower')

  /** What can stand on the shelf of a type, and what each one is called. */
  const kept = (kind = spec.kind) => (ARTY.has(kind) ? [...art, ...towers.map(e => [e[0], e[1], e[2]])] : kind === INSIDE ? looks : books)
  const bookName = id => kept().find(b => b[0] === id)?.[1] ?? id
  const first = () => (ARTY.has(spec.kind) ? 'rose-window*1,circuit*1' : spec.kind === INSIDE ? 'as-gothic*1,as-hightech*1' : 'castle*1,villa*1')
  // With nothing asked for the engine chooses for itself; so does this, out loud.
  const shelf = () =>
    (spec.parts || first())
      .split(',')
      .filter(Boolean)
      .map(readBook)
      .filter(b => kept().some(x => x[0] === b.id))
      .slice(0, 6)
  const keepBooks = list => {
    spec.parts = list.map(writeBook).join(',')
    app.make(false)
  }
  const bookAdd = $('#book-add')
  bookAdd.onchange = () => {
    if (!bookAdd.value) return
    const list = shelf()
    if (!list.some(b => b.id === bookAdd.value)) list.push({ id: bookAdd.value, weight: 1, chapters: {} })
    bookAdd.value = ''
    keepBooks(list)
  }
  $('#book-why').onclick = () => app.sheet.show('rules')

  /** Two to four of them, weighed at random: a shelf nobody would have chosen. */
  function newShelf(kind = spec.kind) {
    const pool = kept(kind).map(b => b[0]).sort(() => Math.random() - 0.5)
    const n = 2 + Math.floor(Math.random() * Math.min(3, pool.length - 1))
    return pool.slice(0, n).map(id => `${id}*${STOPS[3 + Math.floor(Math.random() * 8)]}`).join(',')
  }

  /** The seven ways of merging, each drawn as what it does. */
  function drawWays() {
    const ways = waysOf()
    const on = ways.length > 0
    $('#ways').hidden = !on
    if (!on) return
    const here = spec.moves.split(',').map(w => w.trim())
    const chosen = ways.find(w => here.includes(w[0]))
    $('#way-rows').replaceChildren(...ways.map(([id, what, how]) => {
      const svg = document.createElementNS('http://www.w3.org/2000/svg', 'svg')
      svg.setAttribute('viewBox', '0 0 32 32')
      svg.setAttribute('aria-hidden', 'true')
      const path = document.createElementNS('http://www.w3.org/2000/svg', 'path')
      path.setAttribute('d', SIGN[id] ?? '')
      svg.append(path)
      return el('button', {
        type: 'button',
        className: 'way',
        role: 'radio',
        'aria-checked': String(chosen?.[0] === id),
        title: how || what,
        onclick: () => {
          // The other words, such as which room it is, stay.
          spec.moves = [...here.filter(w => w && !ways.some(x => x[0] === w)), id].join(',')
          app.make(false)
        },
      }, svg, el('b', {}, what), how ? el('i', {}, how) : '')
    }))
  }

  /** One book: how much it counts, and the four chapters behind a flap. */
  function bookRow(b, i, list) {
    const arty = ARTY.has(spec.kind) || spec.kind === INSIDE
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
    // Only a building type has chapters; a work of art is read whole.
    return arty
      ? el('div', { className: 'book' }, name, out, slide, scale, drop)
      : el('div', { className: 'book' }, name, out, slide, scale, tune, drop, fine)
  }

  /** The shelf drawn as one bar: how loudly each book argues, side by side. */
  function balance(list) {
    const all = list.reduce((s, b) => s + b.weight, 0)
    return el('div', { className: 'balance' }, ...list.map(b =>
      el('span', { style: `flex: ${b.weight}` }, el('i', {}), `${bookName(b.id)} ${Math.round((b.weight / all) * 100)}%`)))
  }

  function drawBooks() {
    const arty = ARTY.has(spec.kind)
    const on = (spec.kind === 'merged' && books.length) || (arty && art.length) || (spec.kind === INSIDE && looks.length)
    $('#books').hidden = !on
    if (!on) return
    $('#books-head').textContent = arty ? 'Books of art' : spec.kind === INSIDE ? 'Books of style' : 'Books of rules'
    $('#books-note').textContent = arty
      ? spec.kind === 'art-town'
        ? 'A work of art is a book too: what its shapes want, how strongly, and why. Put two to six of them on the shelf and the engine grows a whole town under their rules — and a real tower can join, bringing the rules it was built by.'
        : 'A work of art is a book too: what its shapes want, how strongly, and why. Put two to six of them on the shelf and the engine grows a tower that keeps all of them — and a real tower can join, bringing the rules it was built by.'
      : spec.kind === INSIDE
      ? 'A style is a book about the inside: the walls, the ceiling, the floor, the timber, the cloth, how a chair stands and how much is carved. Put two to four of them on the shelf and the engine furnishes one room under all of them.'
      : 'Each type is a book of wishes, each with a reason. The engine reads two to six books at once and builds the one answer that holds them together.'
    const list = shelf()
    const most = spec.kind === INSIDE ? 4 : 6
    $('#book-rows').replaceChildren(balance(list), ...list.map((b, i) => bookRow(b, i, list)))
    // The adder carries whatever this type can read.
    const have = [...bookAdd.options].slice(1).map(o => o.value).join()
    const want = kept().map(b => b[0]).join()
    if (have !== want) {
      bookAdd.length = 1
      let group = null
      for (const [id, name, place] of kept()) {
        const real = towers.some(e => e[0] === id)
        if (real && !group) {
          group = document.createElement('optgroup')
          group.label = 'Real towers'
          bookAdd.add(group)
        }
        const o = new Option(real ? `${name}, ${place}` : name, id)
        if (real) group.append(o)
        else bookAdd.add(o)
      }
    }
    bookAdd.disabled = list.length >= most
    const word = arty ? 'works' : 'books'
    bookAdd.options[0].text = list.length >= most ? `${most === 6 ? 'Six' : 'Four'} ${word} is the most it reads` : `Add a ${arty ? 'work' : 'book'}…`
    drawWays()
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
    $('#graft').hidden = spec.kind === 'merged' || ARTY.has(spec.kind) || spec.kind === INSIDE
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
      drawSet()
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
        const shelves = to.id === 'merged' || ARTY.has(to.id) || to.id === INSIDE
        app.choose(to.id, {
          seed,
          rules: spec.rules,
          parts: shelves ? newShelf(to.id) : '',
          moves: anyWay(to.id),
        })
        return
      }
      // A held merge still gets a new shelf: that is where its variety lives.
      if (spec.kind === 'merged' || ARTY.has(spec.kind) || spec.kind === INSIDE) spec.parts = newShelf()
      if (waysOf().length) {
        locked.length = 0
        locked.push(anyWay(spec.kind))
      }
      spec.moves = locked.join(',')
      spec.seed = seed
      app.make(false)
    },
    totals,
  }
}
