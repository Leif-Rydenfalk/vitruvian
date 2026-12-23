// Small helpers shared by the interface. Nothing here knows about the engine.

export const $ = s => document.querySelector(s)
export const $$ = s => [...document.querySelectorAll(s)]

/** `el('button', { className: 'x', onclick }, 'Close')` */
export function el(tag, props = {}, ...kids) {
  const node = document.createElement(tag)
  for (const k in props) {
    const v = props[k]
    if (v === undefined || v === null || v === false) continue
    if (k === 'dataset') Object.assign(node.dataset, v)
    // `list` names a datalist and cannot be set as a property.
    else if (k in node && k !== 'list') node[k] = v
    else node.setAttribute(k, v)
  }
  node.append(...kids.flat().filter(k => k !== null && k !== undefined && k !== false))
  return node
}

export const metres = v => `${(Math.round(v * 10) / 10).toFixed(1)} m`
export const sentence = t => (t ? t[0].toUpperCase() + t.slice(1) : '')
export const count = n => n.toLocaleString('en')
/** `3 types`, but `1 type`. */
export const many = (n, one, more = `${one}s`) => `${count(n)} ${n === 1 ? one : more}`
/** 0.1234 reads as 0.12; 128.4 as 128. */
export const trim = v => (Math.abs(v) >= 100 ? String(Math.round(v)) : String(Math.round(v * 100) / 100))
export const press = (node, on) => node.setAttribute('aria-pressed', String(!!on))
export const pressed = node => node.getAttribute('aria-pressed') === 'true'
export const calm = () => matchMedia('(prefers-reduced-motion: reduce)').matches

/** Waits for a quiet moment in the browser's own work. */
export const idle = (timeout = 400) =>
  new Promise(done => (window.requestIdleCallback ? requestIdleCallback(() => done(), { timeout }) : setTimeout(done, 50)))

const LOCKED = 'M6 8V5.6a3 3 0 0 1 6 0V8M3.6 8h10.8v7H3.6z'
const OPEN = 'M6 8V5.6a3 3 0 0 1 6 0M3.6 8h10.8v7H3.6z'
/** A padlock, shut or open. */
export function padlock(shut) {
  const svg = document.createElementNS('http://www.w3.org/2000/svg', 'svg')
  svg.setAttribute('viewBox', '0 0 18 16')
  svg.setAttribute('aria-hidden', 'true')
  const path = document.createElementNS('http://www.w3.org/2000/svg', 'path')
  path.setAttribute('d', shut ? LOCKED : OPEN)
  svg.append(path)
  return svg
}
