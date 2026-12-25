// Notes from a walk. With "notes" in the address, N asks what is wrong at the
// spot one looks at, and keeps it with the place and the request.
import { $ } from './dom.js'

export function notes(app) {
  if (!new URLSearchParams(location.search).has('notes')) return
  const box = document.createElement('form')
  box.id = 'note'
  box.hidden = true
  box.innerHTML = '<label for="note-text">What is wrong here?</label><textarea id="note-text" rows="3"></textarea><button>Save note</button><button type="button" data-no>Cancel</button>'
  document.body.append(box)
  const text = box.querySelector('textarea')
  let spot
  const close = () => ((box.hidden = true), $('#view').focus())
  addEventListener('keydown', e => {
    if (!box.hidden && e.key === 'Escape') return close()
    if (e.key.toLowerCase() !== 'n' || e.target.matches?.('input,select,textarea') || e.metaKey || e.ctrlKey) return
    e.preventDefault()
    e.stopImmediatePropagation()
    document.exitPointerLock?.()
    const { stage } = app
    const r = stage.canvas.getBoundingClientRect()
    const hit = stage.pick(r.left + r.width / 2, r.top + r.height / 2)
    const p = stage.camera.position
    spot = {
      design: location.hash.slice(1), at: [p.x, -p.z, p.y].map(v => +v.toFixed(2)),
      look: stage.walk ? [+stage.walk.yaw.toFixed(3), +stage.walk.pitch.toFixed(3)] : null,
      part: hit ? `${hit.kind}: ${hit.name}, ${hit.material}, floor ${hit.storey}` : null,
    }
    text.value = ''
    box.hidden = false
    text.focus()
  }, true)
  text.addEventListener('keydown', e => e.key === 'Enter' && !e.shiftKey && (e.preventDefault(), box.requestSubmit()))
  box.querySelector('[data-no]').onclick = close
  box.onsubmit = async e => {
    e.preventDefault()
    const one = { ...spot, says: text.value.trim(), when: new Date().toISOString() }
    if (!one.says) return close()
    const all = JSON.parse(localStorage.getItem('notes') ?? '[]')
    localStorage.setItem('notes', JSON.stringify([...all, one]))
    const sent = await fetch('./notes', { method: 'POST', body: JSON.stringify(one) }).then(r => r.ok, () => false)
    app.say(sent ? 'Note saved.' : 'Note saved in this browser only.')
    close()
  }
}
