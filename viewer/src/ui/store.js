// The address bar is the record of where you have been. Every design is a
// link; back and forward walk the same list the browser keeps.

let stack = []
let at = -1
let restore = () => {}

/** What a link asks for. Old links keep their meaning: nothing is renamed. */
export function readHash() {
  return Object.fromEntries(new URLSearchParams(location.hash.slice(1)))
}

export const address = wanted => `#${new URLSearchParams(wanted)}`

/**
 * Writes the design to the address bar. `push` adds a step to the history;
 * without it the step is corrected in place, as when a slider is dragged.
 */
export function remember(wanted, push) {
  const url = address(wanted)
  if (push && at >= 0 && address(stack[at]) === url) push = false
  if (push || at < 0) {
    stack = stack.slice(0, at + 1)
    stack.push(wanted)
    at = stack.length - 1
    history.pushState({ i: at }, '', url)
  } else {
    stack[at] = wanted
    history.replaceState({ i: at }, '', url)
  }
}

export const canBack = () => at > 0
export const canForward = () => at >= 0 && at < stack.length - 1
export const goBack = () => canBack() && history.back()
export const goForward = () => canForward() && history.forward()

/** `fn(wanted)` runs when the browser moves through the history. */
export function onRestore(fn) {
  restore = fn
  addEventListener('popstate', e => {
    const i = e.state?.i
    if (typeof i === 'number' && stack[i]) {
      at = i
      restore(stack[i])
    } else {
      restore(readHash())
    }
  })
}

/** A link to this design, ready to paste. */
export async function copyLink(wanted) {
  const url = `${location.origin}${location.pathname}${address(wanted)}`
  try {
    await navigator.clipboard.writeText(url)
    return true
  } catch {
    return false
  }
}
