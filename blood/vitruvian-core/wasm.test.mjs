import assert from 'node:assert/strict'
import { readFile } from 'node:fs/promises'
import test from 'node:test'
import { loadVitruvianBlood } from '../../viewer/public/vitruvian-blood.js'

const bytes = await readFile(new URL('../../viewer/public/vitruvian-blood-core.wasm', import.meta.url))
const wasm = await WebAssembly.compile(bytes)
const api = await loadVitruvianBlood(bytes)

// Use the Wasm linker to verify exact signatures. Calling an export from JS
// alone would silently coerce f64 to i32 or ignore unexpected parameters.
const I = 0x7f, F = 0x7c
const signatures = {
  vit_abi_version: [[], I],
  vit_room_height: [[I, I], F],
  vit_mezzanine_offset: [[I, I], F],
  vit_pick_connector: [[F, F, F, I], I],
  vit_stair_risers: [[F], I],
  vit_stair_tread: [[F], F],
  vit_stair_landing: [[F], F],
  vit_ramp_slope_ok: [[F, F], I],
  vit_loop_score: [[F, F, I, I, I, F], F],
  vit_struct_size_class: [[I], I],
  vit_struct_compatible: [[I, I, F], I],
  vit_struct_link_kind: [[F, F, F, I, I], I],
  vit_struct_clearance_ok: [Array(12).fill(F), I],
}

test('solver imports nothing and exports the exact i32/f64 ABI', () => {
  assert.deepEqual(WebAssembly.Module.imports(wasm), [])
  const names = Object.keys(api).filter(name => name.startsWith('vit_'))
  assert.deepEqual(names.sort(), Object.keys(signatures).sort())
  for (const [name, [params, result]] of Object.entries(signatures)) {
    const caller = new WebAssembly.Module(Uint8Array.of(
      0, 97, 115, 109, 1, 0, 0, 0, // Wasm v1
      1, 5 + params.length, 1, 0x60, params.length, ...params, 1, result,
      2, 7, 1, 1, 109, 1, 102, 0, 0, // import m.f with type index 0
    ))
    assert.doesNotThrow(() => new WebAssembly.Instance(caller, { m: { f: api[name] } }), name)
  }
  assert.equal(api.vit_abi_version(), 0x00010000)
})

test('all ten room types meet their height and deck rules, across signed seeds', () => {
  const rules = [
    [8, 18, 3.5], [6, 12, 3], [6, 9, 2.8], [12, 18, 3.5], [8, 14, 3.2],
    [3.4, 6, 0], [7, 13, 3], [6, 9, 3], [3.4, 5, 0], [3, 4, 0],
  ]
  for (const [kind, [min, max, deck]] of rules.entries()) {
    const heights = new Set()
    for (const seed of [-2147483648, -31, -1, 0, 1, 85, 2147483647]) {
      const height = api.vit_room_height(kind, seed)
      assert.equal(height, api.vit_room_height(kind, seed))
      assert.ok(height >= min && height <= max)
      assert.equal(api.vit_mezzanine_offset(kind, seed), deck)
      assert.ok(height >= deck + 3)
      heights.add(height)
    }
    assert.ok(heights.size >= 5)
  }
})

test('all seven transitions work in either travel direction', () => {
  const cases = [
    [3, 0, 0, 5], [9, 12, 1.875, 1], [4, 0, 2, 0], [0, 2.6, 6.8, 3],
    [4, 0, 2, 8], [0, 0, 7, 9], [0, 4.5, 0, 7],
  ]
  for (const [id, [x, y, z, kind]] of cases.entries()) {
    assert.equal(api.vit_pick_connector(x, y, z, kind), id)
    assert.equal(api.vit_pick_connector(-x, -y, -z, kind), id)
  }
  assert.equal(api.vit_pick_connector(12, 0, 1.5001, 1), 2)
  assert.equal(api.vit_pick_connector(6, 0, 3, 9), 5)
})

test('riser, tread, landing and slope boundaries', () => {
  assert.equal(api.vit_stair_risers(0), 0)
  assert.equal(api.vit_stair_risers(-2), 12)
  assert.equal(api.vit_stair_tread(0.178), 0.28)
  assert.ok(Math.abs(api.vit_stair_tread(1.5) - (0.63 - 3 / 9)) < 1e-12)
  assert.equal(api.vit_stair_landing(0.8), 1.2)
  assert.equal(api.vit_stair_landing(2.4), 2.4)
  assert.equal(api.vit_ramp_slope_ok(-1.5, 12), 1)
  assert.equal(api.vit_ramp_slope_ok(1.5, 11.999), 0)
  assert.equal(api.vit_ramp_slope_ok(0, 0), 0)
})

test('closure ranking favors a shortcut that joins branches and rescues a leaf', () => {
  const score = api.vit_loop_score
  assert.ok(Math.abs(score(12, 1, 5, 1, 1, 2) - 27.42) < 1e-12)
  assert.ok(score(12, -1, 5, 1, 1, 2) > score(12, 1, 3, 0, 0, 2))
})

test('all 256 structure pairs are eligible, including repeated archetypes', () => {
  for (let a = 0; a < 16; a++) {
    assert.equal(api.vit_struct_size_class(a), a < 5 ? 0 : a < 10 ? 1 : 2)
    for (let b = 0; b < 16; b++) {
      for (const dy of [-240, 0, 3.125, 800]) {
        assert.equal(api.vit_struct_compatible(a, b, dy), 1)
        assert.notEqual(api.vit_struct_link_kind(3, dy, 4, a, b), -1)
      }
    }
  }
  for (const bad of [-1, 16, -2147483648, 2147483647]) {
    assert.equal(api.vit_struct_size_class(bad), -1)
    assert.equal(api.vit_struct_compatible(1, bad, 0), 0)
    assert.equal(api.vit_struct_link_kind(4, 0, 5, bad, 1), -1)
  }
  assert.equal(api.vit_struct_compatible(1, 1, NaN), 0)
  assert.equal(api.vit_struct_link_kind(0, 0, 0, 5, 10), -1)
})

test('structure connectors respect lateral span, grade, services and chute direction', () => {
  const kind = api.vit_struct_link_kind
  for (const [x, y, z, a, b, expected] of [
    [4.499, 0, 0, 5, 10, 0], [4.5, 0, 0, 5, 10, 6], [8, 0, 0, 0, 10, 0],
    [3, 0.625, 4, 5, 10, 1], [3, 0.6251, 4, 5, 10, 2], [80, 10, 0, 5, 10, 1],
    [1.799, 0.1, 0, 5, 10, 2], [1.8, 0.1, 0, 5, 10, 1],
    [0, 6.8, 2.6, 12, 6, 3], [0, 6.8, 2.599, 12, 6, 5],
    [0, 3, 6, 12, 4, 5], [0, 12, 0, 13, 12, 5], [1e200, 1, 1e200, 1, 2, 1],
  ]) {
    assert.equal(kind(x, y, z, a, b), expected)
    assert.equal(kind(-x, -y, -z, b, a), expected)
  }
  assert.equal(kind(0, -4, 10, 11, 15), 7)
  assert.equal(kind(0, 4, -10, 15, 11), 3)
  assert.equal(kind(0, -4, 10, 11, 14), 3)
  assert.equal(kind(0, -1.99, 10, 11, 15), 2)
  assert.equal(kind(0, -8.01, 10, 11, 15), 5)
})

test('clear envelopes must separate on at least one axis and have finite positive dimensions', () => {
  const clear = api.vit_struct_clearance_ok
  const base = [-1, -1, -1, 1, 1, 1]
  assert.equal(clear(...base, ...base), 0)
  for (let axis = 0; axis < 3; axis++) {
    const other = [...base]
    other[axis + 3] = 4
    for (const [lo, expected] of [[0.99999, 0], [1, 1], [1.25, 1], [4, 0], [5, 0]]) {
      other[axis] = lo
      assert.equal(clear(...base, ...other), expected)
      assert.equal(clear(...other, ...base), expected)
    }
  }
  for (let i = 0; i < 12; i++) {
    const bounds = [...base, 3, 3, 3, 4, 4, 4]
    for (const bad of [Infinity, -Infinity, NaN]) {
      bounds[i] = bad
      assert.equal(clear(...bounds), 0)
    }
  }
})

test('extreme or non-finite inputs never trap or produce non-finite results', () => {
  for (const [name, [params]] of Object.entries(signatures)) {
    for (const value of [NaN, Infinity, -Infinity, Number.MAX_VALUE, -Number.MAX_VALUE, Number.MIN_VALUE]) {
      for (let i = 0; i < params.length; i++) {
        const args = params.map((_, j) => i === j ? value : 1)
        assert.ok(Number.isFinite(api[name](...args)), name)
      }
    }
  }
})
