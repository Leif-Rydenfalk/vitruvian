// How a thing is put together: go through the work step by step, pull the
// parts away from one another, and read what holds each of them.

import { $, el, count, many, sentence } from './dom.js'

export function initMaking(app) {
  let made = null
  let timer = 0
  let at = 0

  const word = key => app.words().find(w => w.startsWith(key))?.slice(key.length)
  /** Puts a word such as `step:4` in the request, or takes it out. */
  function set(key, value) {
    app.spec.moves = [...app.words().filter(w => !w.startsWith(key)), value !== null && key + value].filter(Boolean).join(',')
  }
  function stop() {
    clearInterval(timer)
    timer = 0
    $('#make-play').textContent = 'Watch it being built'
  }
  function step(n) {
    const all = made.stages.length
    set('step:', n >= all ? null : n)
    app.soon()
  }
  $('#make-step').oninput = e => {
    stop()
    step(Number(e.target.value))
  }
  $('#make-apart').oninput = e => {
    const v = Number(e.target.value)
    set('apart:', v ? v.toFixed(2) : null)
    app.soon()
  }
  $('#make-play').onclick = () => {
    if (timer) return stop()
    at = 1
    step(at)
    $('#make-play').textContent = 'Stop'
    timer = setInterval(() => {
      if (!made || at >= made.stages.length) return stop()
      step(++at)
    }, 1600)
  }

  /** Every way of joining that was used, why it holds, and which parts it holds. */
  function joints() {
    const by = new Map()
    for (const [a, b, how] of made.joints) {
      if (!by.has(how)) by.set(how, new Map())
      const pair = `${made.parts[a].name} to ${b < 0 || !made.parts[b] ? 'the ground' : made.parts[b].name}`
      by.get(how).set(pair, (by.get(how).get(pair) ?? 0) + 1)
    }
    return [...by].map(([how, pairs]) => {
      const n = [...pairs.values()].reduce((s, x) => s + x, 0)
      return el('details', {}, el('summary', {}, `${sentence(made.hows[how][0])} `, el('span', { className: 'count' }, count(n))),
        el('p', { className: 'note' }, made.hows[how][1]),
        el('ul', {}, [...pairs].sort((a, b) => b[1] - a[1]).slice(0, 12).map(([pair, k]) => el('li', {}, k > 1 ? `${sentence(pair)}, ${count(k)} times` : sentence(pair)))))
    })
  }
  const mass = kg => (kg >= 1000 ? `${count(Math.round(kg / 100) / 10)} t` : `${Math.max(1, Math.round(kg))} kg`)
  /** Like parts together, heaviest first. */
  function parts() {
    const by = new Map()
    for (const p of made.parts) {
      const key = `${p.name}|${p.mat}`
      const was = by.get(key) ?? [p.name, p.mat, 0, 0]
      was[2]++
      was[3] += p.kg
      by.set(key, was)
    }
    return [...by.values()].sort((a, b) => b[3] - a[3]).map(([name, mat, n, kg]) => el('tr', {}, el('td', {}, sentence(name)), el('td', {}, mat), el('td', {}, count(n)), el('td', {}, mass(kg))))
  }

  return {
    /** Runs after each new model. Asks the engine for the parts of what it just built. */
    async draw() {
      const model = app.model
      const out = await app.ask('made')
      if (model !== app.model) return
      made = out
      const some = !!made?.parts.length
      $('#t-making').hidden = !some
      if (!some) {
        stop()
        app.sheet.close('making')
        return
      }
      const all = made.stages.length
      const now = Math.min(all, Number(word('step:')) || all)
      $('#make-step').max = String(all)
      $('#make-step').value = String(now)
      $('#make-apart').value = word('apart:') ?? '0'
      $('#make-n').textContent = `Step ${now} of ${all}: ${made.stages[now - 1][0]}`
      $('#make-why').textContent = made.stages[now - 1][1]
      $('#make-steps').replaceChildren(...made.stages.map(([name], i) => el('li', {}, el('button', {
        type: 'button',
        'aria-current': i + 1 === now ? 'step' : null,
        onclick: () => {
          stop()
          step(i + 1)
        },
      }, name))))
      $('#make-sum').textContent = `${many(made.parts.length, 'part')} and ${many(made.joints.length, 'joint')}.${made.draught === null ? '' : ` It floats ${made.draught.toFixed(2)} m deep.`}`
      $('#make-joints').replaceChildren(...joints())
      $('#make-parts tbody').replaceChildren(...parts())
    },
  }
}
