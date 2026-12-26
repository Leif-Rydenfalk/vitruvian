// node deck/test.mjs: every form and every trade is drawn from many seeds and measured. Nothing is compared with a stored picture
import assert from 'node:assert/strict';
import { ship, fabric, LINES, area, SKELETONS, FITS, BOOKS, merge, dice, box } from './index.js';
const broken = []; let plans = 0, rooms = 0, faults = 0, broke = 0, lost = 0, walls = 0, lines = 0, fed = 0, cut = 0; const shapes = new Set(), t0 = Date.now(), SEEDS = Number(process.argv[2]) || 1;
// how a plan is built: every side has a wall, every line has real points, and a need is fed exactly when a way of shared walls leads to a source
function built(s, name) {
  const near = (a, b) => a[0] < b[2] + 0.1 && b[0] < a[2] + 0.1 && a[1] < b[3] + 0.1 && b[1] < a[3] + 0.1, C = s.cells, box = C.map(c => { const X = c.p.filter((_, i) => i % 2 === 0), Y = c.p.filter((_, i) => i % 2); return [Math.min(...X), Math.min(...Y), Math.max(...X), Math.max(...Y)]; });
  const role = (c, i) => { const room = /walk|cabin|bunks|bridge|kitchen|bath|commons|garden|lab|study|gym|med|works/.test(c.kind), src = {}, use = {}; if (i === 0) for (const k in LINES) src[k] = 1; else { use.power = 0.1; if (room) use.air = 0.05; if (c.kind === 'drive') use.fuel = 0.02; } return { air: room, walk: c.kind === 'walk', src, use }; };
  const parts = C.map((c, i) => { const b = box[i]; return { p: c.p, nb: C.map((_, j) => j).filter(j => j !== i && near(b, box[j])), x: (b[0] + b[2]) / 2, y: (b[1] + b[3]) / 2, r: Math.min(b[2] - b[0], b[3] - b[1]) / 3, role: role(c, i) }; }), F = fabric(parts);
  const G = C.map(() => []), seen = new Set([0]), todo = [0]; for (const S of F.seams.values()) { assert(S.t > 0 && S.t < 1, name + ': the wall between two parts has a thickness'); if (S.l >= 0.35) { G[S.a].push(S.b); G[S.b].push(S.a); } } while (todo.length) for (const j of G[todo.pop()]) if (!seen.has(j)) { seen.add(j); todo.push(j); }
  F.parts.forEach((o, i) => { assert.equal(o.t.length, C[i].p.length / 2, name + ': a wall on every side'); for (const t of o.t) assert(t > 0 && t < 1, name + ': ' + C[i].kind + ' has a wall'); walls += o.t.length; assert(o.p.every(Number.isFinite), name + ': the inner face is clean'); for (const l of o.lines) { lines++; assert(l.w > 0 && l.pts.length > 1 && l.pts.flat().every(Number.isFinite), name + ': a line has real points'); } });
  for (const T of F.trees) if (!T.run) { const got = new Set(T.used); parts.forEach((q, i) => { if (!q.role.use[T.k]) return; assert.equal(got.has(i), seen.has(i), name + ': ' + C[i].kind + ' and its ' + LINES[T.k].n); if (got.has(i)) fed++; else cut++; }); }
}
// nobody has to walk through a reactor or a magazine: measured here from the outlines alone, not taken from what the plan says of itself
const ROOM = /^(commons|walk|cabin|bunks|kitchen|bath|study|med|gym|garden|bridge|combat|works|hold|lab|show|pool|class|hangar|m:.*)$/;
function passable(s, name) {
  const C = s.cells, E = new Map(), A = C.map(() => new Map()), lead = C.findIndex(c => c.kind === 'commons'); if (lead < 0) return;
  C.forEach((c, q) => { for (let e = 0, n = c.p.length; e < n; e += 2) { const f = (e + 2) % n, a = c.p[e] + ',' + c.p[e + 1], b = c.p[f] + ',' + c.p[f + 1], o = E.get(b + '|' + a); if (o !== undefined && o !== q) { const l = Math.hypot(c.p[e] - c.p[f], c.p[e + 1] - c.p[f + 1]); A[q].set(o, (A[q].get(o) || 0) + l); A[o].set(q, (A[o].get(q) || 0) + l); } else E.set(a + '|' + b, q); } });
  const seen = new Set([lead]), todo = [lead]; while (todo.length) for (const [b, l] of A[todo.pop()]) if (l > 1 && !seen.has(b) && ROOM.test(C[b].kind)) { seen.add(b); todo.push(b); }
  for (const [i, c] of C.entries()) if (/^(commons|walk|cabin|bunks|kitchen|bath|study|med|gym|garden|bridge|combat|works|lab|show|pool|class)$/.test(c.kind)) if (!seen.has(i)) behind.push(`${name}: ${c.kind}`);
}
const behind = [];
const simple = p => p.length >= 6 && p.length % 2 === 0 && p.every(Number.isFinite);
const JOINED = ['villa+whale', 'lance+carrier', 'freighter+tug', 'whale+manta', 'twins+ell', 'cluster+wheel', 'star+cluster', 'manta+lance'];     // two skeletons on one keel
for (const [trade, form] of [...Object.entries(FITS).flatMap(([t, L]) => [...new Set(L)].map(f => [t, f])), ...JOINED.map(f => ['home', f])]) for (let seed = 1; seed <= SEEDS; seed++) {
  const s = ship({ seed, trade, form }), name = `${trade} ${form} ${seed}`;
  assert(s.cells.length > 2, name + ': has parts'); passable(s, name); assert.deepEqual(s.facts.lost.filter(k => k !== 'box'), [], name + ': every gun, jet and engine holds on to the ship');
  for (const c of s.cells) { assert(simple(c.p), name + ': ' + c.kind + ' has a clean outline'); assert(Math.abs(area(c.p)) > 0.05, name + ': ' + c.kind + ' has a floor'); }
  assert.deepEqual(ship({ seed, trade, form }).cells, s.cells, name + ': the same seed gives the same plan');
  plans++; rooms += s.cells.length; faults += s.faults.length; if (s.faults.length) broken.push(name + ': ' + s.faults.join(', ')); broke += s.facts.broke; lost += s.facts.lost.length; if (seed === 1) built(s, name); shapes.add(JSON.stringify(s.cells.map(c => c.p.map(v => Math.round(v)))));
}
assert.deepEqual(broken, [], 'every plan keeps its rules'); assert.deepEqual(behind, [], 'nobody has to walk through a reactor or a magazine'); assert.equal(broke, 0, 'no try stops with an error'); assert(lines > 0 && fed > 0, 'lines were laid');
assert.equal(shapes.size, plans, 'no two plans are alike');
for (const f in SKELETONS) assert(Object.values(FITS).flat().includes(f), f + ' is used by a trade');
{ const m = merge({ halo: 1, lance: 1 }, dice(5), 0); for (const k in m) { const a = BOOKS.halo[k], b = BOOKS.lance[k]; assert(m[k] >= Math.min(a, b) - 1e-9 && m[k] <= Math.max(a, b) + 1e-9, k + ' meets in between'); } }
console.log(`${plans} plans, all different, ${rooms} parts, ${faults} faults, ${broke} broken tries, ${lost} loose parts dropped, ${walls} walls, ${lines} lines, ${fed} needs fed, ${cut} with no way to a source, ${Date.now() - t0} ms`);

// the largest piece of hull need not be where the crew is: a villa with a big empty hull adrift beside it. The empty one goes, nothing else
{ const { villa } = SKELETONS; SKELETONS.adrift = (Y, c) => { villa(Y, c); const x = Math.max(...Y.S.map(q => q.x + q.r)) + 60; Y.mass(box(x + 150, 0, 150, 26, 0, 4)); Y.nose = x + 300; Y.noProw = 1; };
  for (const seed of [1, 2, 3]) { const s = ship({ seed, trade: 'war', form: 'adrift' }), x = s.cells.map(c => c.p[0]); assert(s.facts.adrift > 0.5, 'the hull adrift is the larger part'); assert.deepEqual(s.faults, []); assert.deepEqual(s.facts.lost.filter(k => k !== 'box'), []); assert(Math.max(...x) < 120, 'nothing is left of the empty hull'); assert(s.cells.some(c => c.kind === 'commons') && s.cells.some(c => c.kind === 'jet') && s.cells.some(c => c.kind === 'drive'), 'people, jets and engines are aboard'); }
  delete SKELETONS.adrift; }
