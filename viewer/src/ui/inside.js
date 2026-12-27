// Look inside: orbit or walk, stand in a named room, cut a section, read the
// plan of a storey, move the sun, and let people live here for a day.

import { $, el, metres, sentence, press, pressed, calm } from './dom.js'

const RATE = 600
const oclock = t => `${String(Math.floor(t / 3600)).padStart(2, '0')}:${String(Math.floor(t / 60) % 60).padStart(2, '0')}`

export function initInside(app) {
  const stage = app.stage
  let cut = null
  let corner = 0
  let day = null

  // ---- the section ruler on the right edge ------------------------------
  const noRuler = () => stage.settlement || stage.setting !== 'Earth' || app.kindOf() === 'interior' || app.kindOf() === 'bridge'
  function drawRuler() {
    const model = app.model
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
  const storeyAt = z => {
    let f = 0
    app.model.storeys.forEach((s, i) => s[0] <= z && (f = i))
    return f
  }

  function slide(z) {
    cut = z >= stage.box.max.z - 0.06 ? null : z
    stage.setCut(cut)
    $('#cut').value = String(z)
    $('#cut-n').value = String(z)
    $('#cut-out').textContent = cut === null ? 'Whole' : metres(cut)
    drawRuler()
    if (pressed($('#plan-of'))) drawPlan()
  }
  // Once the ruler is let go, the core cuts the model itself, so walls and
  // floors show their solid section.
  async function settle() {
    const box = stage.box
    const at = cut
    const made = await app.build(at === null ? app.request() : { ...app.request(), cut: at.toFixed(2) })
    if (!made) return
    stage.show(made, true)
    stage.box = box
    drawRuler()
  }
  for (const id of ['#cut', '#cut-n']) {
    $(id).oninput = e => slide(Number(e.target.value))
    $(id).onchange = settle
  }
  addEventListener('resize', drawRuler)

  // ---- the plan ---------------------------------------------------------
  async function drawPlan() {
    const f = cut === null ? 0 : storeyAt(cut)
    $('#plan div').innerHTML = await app.ask('plan', f)
    app.say(`Floor ${f} in plan. Move the red line to read another storey.`)
  }
  function closePlan() {
    $('#plan').hidden = true
    press($('#plan-of'), false)
  }
  $('#plan-of').onclick = () => {
    if (pressed($('#plan-of'))) return closePlan()
    $('#plan').hidden = false
    press($('#plan-of'), true)
    drawPlan()
  }
  $('[data-close=plan]').onclick = closePlan

  // ---- orbit and walk ---------------------------------------------------
  function leaveWalk() {
    stage.leave()
    $('#room').value = ''
    $('#corner').hidden = true
    press($('#walk'), false)
    press($('#orbit'), true)
  }
  $('#walk').onclick = () => {
    if (stage.walk) {
      leaveWalk()
      return app.say('')
    }
    // A place without an outside is entered where it begins: in its hallway.
    const view = stage.indoors && app.model.facts.find(f => f[0] === 'View')?.[1].split(',').map(Number)
    if (view) return standAt([view[0], view[1], view[2], (Math.atan2(view[4] - view[1], view[3] - view[0]) * 180) / Math.PI - 90])
    closePlan()
    stage.enter()
    press($('#walk'), true)
    press($('#orbit'), false)
    $('#view').focus()
    app.say('W A S D to walk, click to look round with the mouse, Shift to run, Space to jump, hold F to fly.')
  }
  $('#orbit').onclick = () => {
    if (stage.walk) leaveWalk()
    app.say('')
  }
  $('#ghost').onclick = () => {
    const on = !pressed($('#ghost'))
    press($('#ghost'), on)
    stage.setGhost(on)
  }
  $('#reset').onclick = () => {
    if (stage.walk) leaveWalk()
    closePlan()
    $('#room').value = ''
    if (cut !== null) {
      slide(stage.box.max.z)
      settle()
    }
    drawRuler()
    stage.home()
  }

  // ---- rooms ------------------------------------------------------------
  function drawRooms() {
    const s = $('#room')
    s.replaceChildren(new Option('Choose a room…', ''))
    // Places the design itself says are worth standing in.
    const good = places()
    if (good.length) {
      const g = el('optgroup', { label: 'Good places' })
      good.forEach((p, i) => g.append(new Option(p.name, `place${i}`)))
      s.append(g)
    }
    const byFloor = new Map()
    app.model.spaces.forEach((r, i) => byFloor.set(r[1], [...(byFloor.get(r[1]) ?? []), [r, i]]))
    for (const [f, list] of [...byFloor].slice(0, 14)) {
      const g = el('optgroup', { label: f === 0 ? 'Ground floor' : `Floor ${f}` })
      for (const [r, i] of list.slice(0, 80)) g.append(new Option(`${sentence(r[0])}, ${Math.round(r[2])} m²`, i))
      s.append(g)
    }
    $('#room-box').hidden = !app.model.spaces.length
  }
  /** Facts that hold x y z and a heading, as `Park 1 from the floor` does. */
  function places() {
    return app.model.facts.flatMap(([name, text]) => {
      const n = String(text).trim().split(/\s+/).map(Number)
      return / (from|by) /.test(name) && n.length === 4 && n.every(Number.isFinite) ? [{ name, at: n }] : []
    })
  }
  function standAt([x, y, z, turn]) {
    closePlan()
    stage.stand(x, z, -y, (turn * Math.PI) / 180, -0.05, 74)
    press($('#walk'), true)
    press($('#orbit'), false)
    $('#corner').hidden = true
    $('#view').focus()
    app.say('W A S D to walk, click to look round with the mouse, Shift to run, Space to jump, hold F to fly.')
  }
  function visit(i, next) {
    corner = next ? corner + 1 : 0
    closePlan()
    stage.enterRoom(app.model.spaces[i], corner)
    press($('#walk'), true)
    press($('#orbit'), false)
    $('#corner').hidden = false
    app.say('Drag to look, W A S D to walk.')
  }
  $('#room').onchange = e => {
    const v = e.target.value
    if (v.startsWith('place')) standAt(places()[Number(v.slice(5))].at)
    else if (v) visit(Number(v))
  }
  $('#corner').onclick = () => visit(Number($('#room').value), true)

  // ---- the sun ----------------------------------------------------------
  const clock = () => {
    const t = Number($('#sun').value)
    $('#sun-box output').textContent = `${Math.floor(t)}:${String((t % 1) * 60).padStart(2, '0')}`
    stage.time = t
  }
  $('#sun').oninput = () => {
    clock()
    stage.light()
  }

  // ---- a day of living --------------------------------------------------
  function drawHour() {
    const t = day.t
    stage.people.at(t)
    stage.moved()
    $('#hour').textContent = oclock(t)
    $('#hours').value = t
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
    press($('#live'), false)
    $('#live').textContent = 'Let people live here'
  }
  $('#live').onclick = async () => {
    if (day) return stopDay()
    const list = await app.ask('living')
    if (!list.length) return app.say('Nobody lives here.')
    stage.setPeople(list)
    $('#people').replaceChildren(...list.map((p, i) => {
      const b = el('b', { title: `Walks ${p.walked} m in the day` }, p.name)
      b.style.setProperty('--coat', stage.people.figures[i].userData.color)
      return el('li', { title: `Walks ${p.walked} m in the day` }, b, el('span'))
    }))
    day = { sun: $('#sun').value, t: 6.9 * 3600, on: !calm(), last: performance.now() }
    $('#play').textContent = day.on ? 'Pause' : 'Play'
    $('#day').hidden = false
    press($('#live'), true)
    $('#live').textContent = 'Send them home'
    // The roof lifts off, as on a doll's house.
    const roof = app.model.storeys.at(-1)
    if (!stage.walk && roof) stage.setCut(roof[0] + Math.min(2.1, roof[1] * 0.75))
    drawHour()
    requestAnimationFrame(tick)
    app.say('People follow the doors and stairs of the plan. Their habits are assumed.')
  }
  $('#play').onclick = () => {
    day.on = !day.on
    $('#play').textContent = day.on ? 'Pause' : 'Play'
  }
  $('#hours').oninput = e => {
    day.t = Number(e.target.value)
    drawHour()
  }

  clock()
  return {
    stopDay,
    closePlan,
    cutAt: () => cut,
    storeyAt: () => (cut === null ? 0 : storeyAt(cut)),
    drawRuler,
    /** A fresh model: the section opens again and the rooms are relisted. */
    draw() {
      cut = null
      const top = stage.box.max.z.toFixed(2)
      for (const id of ['#cut', '#cut-n']) {
        $(id).max = top
        $(id).value = top
      }
      $('#cut-out').textContent = 'Whole'
      $('#ruler').hidden = noRuler()
      $('#cut-box').hidden = noRuler()
      press($('#walk'), !!stage.walk)
      press($('#orbit'), !stage.walk)
      press($('#ghost'), false)
      drawRooms()
      closePlan()
      $('#plan-of').disabled = !app.model.spaces.length
      $('#day-box').hidden = !app.model.facts.some(f => f[0] === 'People who live here')
      drawRuler()
    },
  }
}
