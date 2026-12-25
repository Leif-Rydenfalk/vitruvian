// Rules: what the engine measured on this building, against the limit and its
// source, failures first; and the rules you ask for yourself, which send the
// engine looking for a variation that keeps them.

import { $, el, sentence, trim, count, many } from './dom.js'

const HOW = { checked: 'Measured on every model', built: 'Built into the generator', convention: 'Convention, without a primary source' }
const SIGNS = [['<', 'at most'], ['>', 'at least'], ['=', 'about']]
// Where in a model a rule was measured, when the parts say so by name.
const NEAR = {
  Stairs: ['stair', 'step', 'landing', 'handrail', 'rail'],
  Escape: ['door', 'stair', 'corridor', 'passage', 'exit'],
  Access: ['ramp', 'door', 'corridor', 'lift', 'landing'],
  Occupancy: ['door', 'room', 'hall'],
  Dwelling: ['window', 'room', 'bedroom', 'kitchen'],
  Roofs: ['roof', 'rafter', 'tile', 'ridge', 'eaves', 'chimney', 'gable', 'dormer'],
  Towers: ['core', 'column', 'floor', 'plate', 'mullion', 'spandrel'],
  Classical: ['column', 'capital', 'shaft', 'architrave', 'frieze', 'cornice', 'pediment', 'entablature'],
  Medieval: ['buttress', 'vault', 'arch', 'spire', 'tower', 'battlement', 'merlon', 'wall'],
  Ancient: ['step', 'terrace', 'ramp', 'wall', 'block'],
  'East Asia': ['bracket', 'eaves', 'rafter', 'post', 'roof'],
  Grounds: ['wall', 'gate', 'path', 'hedge', 'pool'],
  City: ['road', 'street', 'block', 'plot'],
  Space: ['hull', 'ring', 'arm', 'dock', 'panel'],
}

// How an argument between two books of rules ended, said plainly.
const ENDED = [
  ['agree', 'The books already agreed', 'Every book that cared asked for much the same thing.'],
  ['meet', 'Met in the middle', 'The books wanted different things, so the engine weighed them and settled between.'],
  ['move', 'Moved somewhere else', 'One wish could not be had here, so it was taken where it could: the same want, another place.'],
  ['add', 'Taken whole from one book', 'Only one book cared, so it got what it asked for.'],
  ['one room', 'One room doing two jobs', 'Two books wanted a room for the same purpose, so they share it.'],
  ['law', 'The law decided', 'A building rule settles this one, whatever the books wanted.'],
]

export function initRules(app) {
  const { catalogue, spec } = app
  const measures = catalogue.measures ?? null
  let rows = []
  let seen = null

  // ---- the rules you ask for -------------------------------------------
  const can = !!measures
  $('#asks-note').textContent = can
    ? 'Each line is a measure of the finished building and a bound. The engine builds, measures and keeps trying until they all hold or its budget is spent.'
    : 'This build of the engine does not take rules of your own yet. Everything it measures by itself is below.'
  $('#ask-rows').hidden = !can
  $('#ask-do').hidden = !can

  const read = text =>
    (text || '')
      .split(',')
      .map(t => t.trim())
      .filter(Boolean)
      .map(t => {
        const i = [...t].findIndex(c => c === '<' || c === '>' || c === '=')
        if (i <= 0) return { left: t, sign: '>', right: '' }
        const sign = t[i]
        let right = t.slice(i + 1).trim()
        if (right.startsWith('=')) right = right.slice(1).trim()
        return { left: t.slice(0, i).trim(), sign, right }
      })
  const write = () => rows.filter(r => r.left && r.right).map(r => `${r.left}${r.sign}${r.right}`).join(',')

  /** Words that can follow a measure that ends in a dot. */
  function suggest(stem) {
    if (stem === 'share.') return catalogue.materials.map(m => m[0])
    if (stem === 'count.') return [...new Set((app.model?.names ?? []).map(n => n[1]))].sort()
    return [...new Set((app.model?.spaces ?? []).map(s => s[0]))].sort()
  }

  function askRow(row, i) {
    const pick = el('select', { 'aria-label': `Measure for rule ${i + 1}` })
    for (const [id, meaning, unit] of measures) pick.add(new Option(`${meaning}${unit ? ` (${unit})` : ''}`, id))
    const stem = measures.find(m => m[0].endsWith('.') && row.left.startsWith(m[0]))
    pick.value = stem ? stem[0] : row.left
    if (pick.value !== (stem ? stem[0] : row.left)) pick.add(new Option(row.left, row.left, true, true))
    const sign = el('select', { 'aria-label': `Bound for rule ${i + 1}` })
    for (const [v, t] of SIGNS) sign.add(new Option(t, v))
    sign.value = row.sign
    const value = el('input', { type: 'text', value: row.right, inputMode: 'text', 'aria-label': `Value for rule ${i + 1}`, placeholder: '120' })
    const drop = el('button', { type: 'button', 'aria-label': `Remove rule ${i + 1}`, title: 'Remove this rule', onclick: () => { rows.splice(i, 1); drawAsks() } }, '×')
    const node = el('div', { className: 'ask' }, pick, sign, value, drop)

    let word = null
    if (stem) {
      const list = el('datalist', { id: `words-${i}` })
      for (const w of suggest(stem[0]).slice(0, 200)) list.append(new Option(w))
      word = el('input', { type: 'text', value: row.left.slice(stem[0].length), list: `words-${i}`, 'aria-label': `Which one, for rule ${i + 1}`, placeholder: stem[0] === 'share.' ? 'glass' : 'library' })
      node.append(el('div', { className: 'where' }, el('label', {}, sentence(stem[1].split(', such as')[0]), word), list))
    }
    const keep = () => {
      row.left = stem ? stem[0] + (word.value.trim() || '') : pick.value
      row.sign = sign.value
      row.right = value.value.trim()
    }
    pick.onchange = () => { row.left = pick.value; drawAsks() }
    sign.onchange = keep
    value.onchange = keep
    value.oninput = keep
    if (word) word.oninput = keep

    // What the engine found for this line, last time it looked.
    const said = (app.model?.asked ?? []).find(a => a.text.replace(/\s/g, '') === `${row.left}${row.sign}${row.right}`.replace(/\s/g, ''))
    if (said) {
      const unit = measures.find(m => m[0] === said.measure || (m[0].endsWith('.') && said.measure.startsWith(m[0])))?.[2] ?? ''
      const text = said.sign === 'not understood'
        ? 'Not understood, so it was skipped.'
        : said.value === null
          ? 'This one cannot be measured on this type.'
          : `${said.ok ? 'Met' : 'Not met'}: ${trim(said.value)}${unit ? ` ${unit}` : ''}, ${said.sign} ${said.bound === null ? '—' : trim(said.bound)}${unit ? ` ${unit}` : ''}.`
      node.append(el('p', { className: `verdict${said.ok ? '' : ' bad'}` }, text))
    }
    return node
  }

  function drawAsks() {
    if (!can) return
    $('#ask-rows').replaceChildren(...rows.map(askRow))
    $('#ask-run').disabled = !rows.some(r => r.left && r.right)
    $('#ask-clear').disabled = !rows.length && !spec.rules
    const asked = app.model?.asked ?? []
    const where = app.model?.facts.find(f => f[0] === 'Found at')?.[1]
    const how = app.model?.facts.find(f => f[0] === 'Rules asked for')?.[1]
    $('#asks-found').textContent = how ? `${sentence(how)}${where ? `. Found at ${where}.` : '.'}` : ''
    $('#asks-found').classList.toggle('bad', asked.some(a => !a.ok))
  }

  if (can) {
    $('#ask-add').onclick = () => {
      rows.push({ left: measures[0][0], sign: '<', right: '' })
      drawAsks()
      $('#ask-rows').lastElementChild?.querySelector('input')?.focus()
    }
    $('#ask-run').onclick = () => {
      spec.rules = seen = write()
      app.make(true)
    }
    $('#ask-clear').onclick = () => {
      rows = []
      spec.rules = seen = ''
      drawAsks()
      app.make(true)
    }
  }

  // ---- what the engine measured ----------------------------------------
  /** The parts a rule is about, named after the rule's own words. */
  function elements(rule) {
    const model = app.model
    if (!model) return []
    const keys = new Set(NEAR[rule.topic] ?? [])
    // The id names the thing exactly: `stair.riser`, `room.glazing`.
    for (const w of rule.id.toLowerCase().split(/[^a-z]+/)) if (w.length > 2) keys.add(w)
    const hit = []
    model.elements.forEach((e, i) => {
      const name = model.names[e[0]][1].toLowerCase()
      for (const k of keys) {
        if (name.includes(k) || k.includes(name)) {
          hit.push(i)
          return
        }
      }
    })
    return hit
  }

  function row(rule, got) {
    const bad = got && got.failed > 0
    const unit = rule.unit && rule.unit !== 'ratio' ? ` ${rule.unit}` : ''
    const limit = `limit ${rule.low ? 'at most' : 'at least'} ${trim(rule.bound)}${unit}`
    const node = el(
      'div',
      { className: `rule${bad ? ' bad' : ''}` },
      el('p', { className: 'what' }, rule.text),
      el('p', { className: 'src' }, `${HOW[rule.use]}. ${rule.source}`),
      got
        ? el('p', { className: 'num' },
            el('b', {}, bad ? `${count(got.failed)} of ${count(got.tested)} fail` : `${count(got.tested)} pass`),
            `worst ${trim(got.worst)}${unit} · ${limit}`)
        : el('p', { className: 'num' }, limit),
    )
    if (got) {
      const hits = elements(rule)
      if (hits.length) {
        node.append(el('button', {
          type: 'button',
          className: 'where',
          onclick: () => {
            app.stage.mark(hits)
            app.say(`${many(hits.length, 'part')} this rule was measured on ${hits.length === 1 ? 'is' : 'are'} marked in red.`)
          },
        }, `Show the ${many(hits.length, 'part')}`))
      }
    }
    return node
  }

  function drawChecks() {
    const model = app.model
    const got = Object.fromEntries((model?.checks ?? []).map(c => [c.rule, c]))
    const here = catalogue.rules.filter(r => got[r.id])
    const topics = [...new Set(here.map(r => r.topic))]
    const mine = []
    const fact = n => model?.facts.find(f => f[0] === n)?.[1]
    if (fact('Status')) mine.push(el('p', { className: 'note' }, `${fact('Status')}.`))
    for (const [name, title] of [['Structure verdict', 'Does it stand'], ['Structure', 'What carries it'], ['Foundation', 'Foundation'], ['Mended', 'Changed so that it stands'], ['Inspector', 'Inspector'], ['Structure unsolved', 'What does not stand']]) {
      if (fact(name)) mine.push(el('p', { className: 'note' }, el('b', {}, `${title}: `), fact(name)))
    }
    const failing = here.filter(r => got[r.id].failed > 0)
    if (failing.length) {
      mine.push(el('h4', {}, 'Not kept'))
      for (const r of failing) mine.push(row(r, got[r.id]))
    }
    for (const t of topics) {
      const list = here.filter(r => r.topic === t && !got[r.id].failed)
      if (!list.length) continue
      mine.push(el('h4', {}, t))
      for (const r of list) mine.push(row(r, got[r.id]))
    }
    if (!here.length) mine.push(el('p', { className: 'note' }, 'Nothing was measured on this one: it has no rooms, stairs or storeys to measure.'))
    $('#checks').replaceChildren(...mine)
    const rest = []
    for (const t of new Set(catalogue.rules.map(r => r.topic))) {
      const list = catalogue.rules.filter(r => r.topic === t && !got[r.id])
      if (!list.length) continue
      rest.push(el('h4', {}, t))
      for (const r of list) rest.push(row(r, null))
    }
    $('#rest').replaceChildren(...rest)
  }

  // ---- how the books of rules were merged ------------------------------
  function verdict(v) {
    const sides = el('ul', { className: 'sides' }, ...v.sides.map(([who, wish, why]) =>
      el('li', {}, el('b', {}, who), ` wants ${wish}`, why ? el('i', {}, ` — ${why}`) : '')))
    // The outcome leads with its value; whatever follows the first full stop
    // is the engine explaining itself, and reads quieter.
    const dot = v.result.indexOf('. ')
    const out = el('p', { className: 'num' },
      el('b', {}, (dot > 0 ? v.result.slice(0, dot) : v.result) || '—'),
      dot > 0 ? v.result.slice(dot + 2) : '',
      v.built ? el('span', { className: 'built' }, `built ${v.built}`) : '')
    return el('div', { className: 'rule verdict' }, el('p', { className: 'what' }, v.rule), sides, out)
  }
  function drawMerged() {
    const list = app.model?.merged ?? []
    $('#merged').hidden = !list.length
    $('#merged-count').textContent = list.length ? many(list.length, 'argument') : ''
    if (!list.length) return
    const out = []
    for (const [kind, title, what] of ENDED) {
      const here = list.filter(v => v.kind === kind)
      if (!here.length) continue
      out.push(el('h4', {}, title, el('span', { className: 'count' }, `${count(here.length)}`)))
      out.push(el('p', { className: 'note' }, what))
      for (const v of here) out.push(verdict(v))
    }
    // Anything the engine calls something new still gets shown.
    const rest = list.filter(v => !ENDED.some(e => e[0] === v.kind))
    for (const kind of new Set(rest.map(v => v.kind))) {
      out.push(el('h4', {}, sentence(kind)))
      for (const v of rest.filter(v => v.kind === kind)) out.push(verdict(v))
    }
    $('#merged-body').replaceChildren(...out)
  }

  return {
    draw() {
      drawMerged()
      // A link or a surprise may have written the rules; read them back.
      if (can && (spec.rules || '') !== seen) {
        seen = spec.rules || ''
        rows = read(seen)
      }
      drawAsks()
      drawChecks()
    },
  }
}
