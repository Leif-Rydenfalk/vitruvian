// Browse: every type the engine knows and every real work it has been taught,
// on shelves, with a picture of each drawn by the engine itself.

import { $, el, count } from './dom.js'

const WORKS = [
  ['tower', 'After real towers'],
  ['keep', 'After real castles and palaces'],
  ['landmark', 'After real landmarks'],
  ['house', 'After real houses'],
  ['bridge', 'After real bridges'],
  ['interior', 'After great interiors'],
  ['arcology', 'After giants and visions'],
  ['space', 'After space studies'],
]

export function initGallery(app) {
  const { catalogue, thumbs } = app
  const { entries, examples } = catalogue
  const cards = []
  const shelves = $('#shelves')

  const seen = new IntersectionObserver(
    list => {
      for (const row of list) {
        if (!row.isIntersecting) continue
        seen.unobserve(row.target)
        const card = row.target.closest('.card')
        draw(cards.find(c => c.node === card))
      }
    },
    { root: shelves, rootMargin: '320px' },
  )

  function draw(card) {
    if (!card || card.asked) return
    card.asked = true
    thumbs.want(card.spec, url => {
      if (!url) {
        card.pic.classList.remove('drawing')
        return
      }
      const img = el('img', { className: 'pic', src: url, alt: '', loading: 'lazy', width: 480, height: 320 })
      card.pic.replaceWith(img)
      card.pic = img
    })
  }

  function card({ name, under, spec, words, mark }) {
    const pic = el('div', { className: 'pic drawing' })
    const node = el(
      'button',
      {
        type: 'button',
        className: 'card',
        title: under,
        onclick: () => {
          $('#browse').close()
          app.choose(spec.kind, spec)
        },
      },
      pic,
      el('b', {}, name),
      el('span', {}, under),
    )
    const row = { node, pic, spec, words: `${name} ${under} ${words}`.toLowerCase(), mark }
    cards.push(row)
    seen.observe(pic)
    return node
  }

  // The engine's own types, in the groups it keeps them in.
  for (const group of new Set(entries.map(e => e.group))) {
    shelves.append(el('h3', {}, group, el('span', { className: 'count' }, `${entries.filter(e => e.group === group).length} types`)))
    const shelf = el('div', { className: 'shelf' })
    for (const e of entries.filter(e => e.group === group)) {
      shelf.append(card({ name: e.name, under: e.place, spec: { kind: e.id }, words: group, mark: { id: e.id } }))
    }
    shelves.append(shelf)
  }
  // Real and proposed works, read as recipes of moves.
  for (const [kind, title] of WORKS) {
    const list = examples.filter(e => app.kindFor(e[3]) === kind)
    if (!list.length) continue
    shelves.append(el('h3', {}, title, el('span', { className: 'count' }, `${list.length} works`)))
    const shelf = el('div', { className: 'shelf' })
    for (const [id, name, place, type, floors, width] of list) {
      shelf.append(
        card({
          name,
          under: place,
          spec: { kind: type, floors, width, moves: `like:${id}`, ...(kind === 'house' ? { style: 'invented' } : {}) },
          words: `${type} ${title}`,
          mark: { like: id },
        }),
      )
    }
    shelves.append(shelf)
  }

  const total = `${count(entries.length)} types, ${count(examples.length)} works`
  $('#found').textContent = total

  $('#find').oninput = ev => {
    const q = ev.target.value.trim().toLowerCase()
    let hits = 0
    for (const c of cards) {
      const on = !q || c.words.includes(q)
      c.node.hidden = !on
      if (on) hits++
    }
    for (const h of shelves.querySelectorAll('h3')) {
      const shelf = h.nextElementSibling
      h.hidden = shelf.hidden = ![...shelf.children].some(n => !n.hidden)
    }
    $('#found').textContent = q ? `${count(hits)} of ${total}` : total
  }

  $('#redraw').onclick = async () => {
    await thumbs.clear()
    for (const c of cards) {
      c.asked = false
      thumbs.forget(c.spec)
      const pic = el('div', { className: 'pic drawing' })
      c.pic.replaceWith(pic)
      c.pic = pic
      seen.observe(pic)
    }
    app.say('Drawing the shelf again.')
  }

  return {
    /** Marks whatever the view is showing now. */
    draw() {
      const likes = app.words().filter(w => w.startsWith('like:')).map(w => w.slice(5))
      for (const c of cards) {
        const here = c.mark.like ? likes.includes(c.mark.like) : !likes.length && c.mark.id === app.spec.kind
        c.node.setAttribute('aria-current', String(here))
      }
    },
  }
}
