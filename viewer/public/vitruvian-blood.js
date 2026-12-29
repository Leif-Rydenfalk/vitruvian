// Browser callers can use the adjacent asset. Node and workers can pass Wasm bytes.
export async function loadVitruvianBlood(bytes) {
  if (bytes === undefined) {
    const response = await fetch(new URL('./vitruvian-blood-core.wasm', import.meta.url))
    if (!response.ok) throw new Error(`Vitruvian solver fetch failed (${response.status})`)
    bytes = await response.arrayBuffer()
  }
  const { instance } = await WebAssembly.instantiate(bytes, {})
  const api = instance.exports
  api.__wasm_call_ctors?.()
  if (api.vit_abi_version?.() !== 0x00010000) throw new Error('Unsupported Vitruvian solver ABI')
  return api
}
