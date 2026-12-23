// Thumbnails for the gallery. The engine draws every one of them: nothing is
// shipped with the page. They are drawn one at a time, in quiet moments, and
// kept in this browser so the shelf fills at once next time.

import { idle } from './dom.js'

const NAME = 'vitruvian-thumbs'
const SHELF = 'pics'

function open() {
  return new Promise(done => {
    let req
    try {
      req = indexedDB.open(NAME, 1)
    } catch {
      return done(null)
    }
    req.onupgradeneeded = () => req.result.createObjectStore(SHELF)
    req.onsuccess = () => done(req.result)
    req.onerror = () => done(null)
  })
}

const ask = (db, mode, run) =>
  new Promise(done => {
    if (!db) return done(null)
    let out
    const t = db.transaction(SHELF, mode)
    const r = run(t.objectStore(SHELF))
    if (r) r.onsuccess = () => (out = r.result)
    t.oncomplete = () => done(out)
    t.onerror = () => done(null)
    t.onabort = () => done(null)
  })

export class Thumbs {
  /**
   * `build(spec)` makes a model away from the view, `snap(model)` draws it.
   * `version` changes whenever the engine does, which empties the shelf.
   */
  constructor({ build, snap, version }) {
    this.build = build
    this.snap = snap
    this.version = version
    this.jobs = new Map()
    this.running = false
    this.live = false
    this.db = open()
    this.drawn = 0
  }

  key(spec) {
    return `${this.version}|${JSON.stringify(spec)}`
  }

  /** Shows a kept picture at once, or puts the job in the queue. */
  async want(spec, show) {
    const key = this.key(spec)
    const db = await this.db
    const got = await ask(db, 'readonly', s => s.get(key))
    if (got) {
      show(URL.createObjectURL(got))
      return true
    }
    this.jobs.set(key, { spec, show })
    this.run()
    return false
  }

  forget(spec) {
    this.jobs.delete(this.key(spec))
  }

  /** Lets the queue run, or holds it while the view is needed for something else. */
  wake(on) {
    this.live = on
    if (on) this.run()
  }

  async clear() {
    const db = await this.db
    await ask(db, 'readwrite', s => s.clear())
    this.drawn = 0
  }

  async run() {
    if (this.running || !this.live) return
    this.running = true
    try {
      while (this.live && this.jobs.size) {
        const [key, job] = this.jobs.entries().next().value
        this.jobs.delete(key)
        await idle()
        if (!this.live) break
        let picture
        try {
          const model = await this.build(job.spec)
          if (!this.live) break
          picture = await this.snap(model)
        } catch {
          job.show(null)
          continue
        }
        if (!picture) continue
        const blob = await new Promise(done => picture.toBlob(done, 'image/webp', 0.72))
        if (blob) {
          job.show(URL.createObjectURL(blob))
          this.drawn++
          const db = await this.db
          ask(db, 'readwrite', s => s.put(blob, key))
        } else {
          job.show(null)
        }
      }
    } finally {
      this.running = false
    }
  }
}
