// node deck/test.mjs: every form and every trade is drawn from many seeds and measured. Nothing is compared with a stored picture
import assert from 'node:assert/strict';
import { ship, fabric, LINES, area, SKELETONS, FITS, BOOKS, merge, dice } from './index.js';
const broken = []; let plans = 0, rooms = 0, faults = 0, broke = 0, walls = 0, lines = 0, fed = 0, cut = 0; const shapes = new Set(), t0 = Date.now(), SEEDS = Number(process.argv[2]) || 1;
// how a plan is built: every side has a wall, every line has real points, and a need is fed exactly when a way of shared walls leads to a source
function built(s, name) {
  const near = (a, b) => a[0] < b[2] + 0.1 && b[0] < a[2] + 0.1 && a[1] < b[3] + 0.1 && b[1] < a[3] + 0.1, C = s.cells, box = C.map(c => { const X = c.p.filter((_, i) => i % 2 === 0), Y = c.p.filter((_, i) => i % 2); return [Math.min(...X), Math.min(...Y), Math.max(...X), Math.max(...Y)]; });
  const role = (c, i) => { const room = /walk|cabin|bunks|bridge|kitchen|bath|commons|garden|lab|study|gym|med|works/.test(c.kind), src = {}, use = {}; if (i === 0) for (const k in LINES) src[k] = 1; else { use.power = 0.1; if (room) use.air = 0.05; if (c.kind === 'drive') use.fuel = 0.02; } return { air: room, walk: c.kind === 'walk', src, use }; };
  const parts = C.map((c, i) => { const b = box[i]; return { p: c.p, nb: C.map((_, j) => j).filter(j => j !== i && near(b, box[j])), x: (b[0] + b[2]) / 2, y: (b[1] + b[3]) / 2, r: Math.min(b[2] - b[0], b[3] - b[1]) / 3, role: role(c, i) }; }), F = fabric(parts);
  const G = C.map(() => []), seen = new Set([0]), todo = [0]; for (const S of F.seams.values()) { assert(S.t > 0 && S.t < 1, name + ': the wall between two parts has a thickness'); if (S.l >= 0.35) { G[S.a].push(S.b); G[S.b].push(S.a); } } while (todo.length) for (const j of G[todo.pop()]) if (!seen.has(j)) { seen.add(j); todo.push(j); }
  F.parts.forEach((o, i) => { assert.equal(o.t.length, C[i].p.length / 2, name + ': a wall on every side'); for (const t of o.t) assert(t > 0 && t < 1, name + ': ' + C[i].kind + ' has a wall'); walls += o.t.length; assert(o.p.every(Number.isFinite), name + ': the inner face is clean'); for (const l of o.lines) { lines++; assert(l.w > 0 && l.pts.length > 1 && l.pts.flat().every(Number.isFinite), name + ': a line has real points'); } });
  for (const T of F.trees) if (!T.run) { const got = new Set(T.used); parts.forEach((q, i) => { if (!q.role.use[T.k]) return; assert.equal(got.has(i), seen.has(i), name + ': ' + C[i].kind + ' and its ' + LINES[T.k].n); if (got.has(i)) fed++; else cut++; }); }
}
const simple = p => p.length >= 6 && p.length % 2 === 0 && p.every(Number.isFinite);
for (const trade in FITS) for (const form of new Set(FITS[trade])) for (let seed = 1; seed <= SEEDS; seed++) {
  const s = ship({ seed, trade, form }), name = `${trade} ${form} ${seed}`;
  assert(s.cells.length > 2, name + ': has parts');
  for (const c of s.cells) { assert(simple(c.p), name + ': ' + c.kind + ' has a clean outline'); assert(Math.abs(area(c.p)) > 0.05, name + ': ' + c.kind + ' has a floor'); }
  assert.deepEqual(ship({ seed, trade, form }).cells, s.cells, name + ': the same seed gives the same plan');
  plans++; rooms += s.cells.length; faults += s.faults.length; if (s.faults.length) broken.push(name + ': ' + s.faults.join(', ')); broke += s.facts.broke; if (seed === 1) built(s, name); shapes.add(JSON.stringify(s.cells.map(c => c.p.map(v => Math.round(v)))));
}
assert.deepEqual(broken, [], 'every plan keeps its rules'); assert.equal(broke, 0, 'no try stops with an error'); assert(lines > 0 && fed > 0, 'lines were laid');
assert.equal(shapes.size, plans, 'no two plans are alike');
for (const f in SKELETONS) assert(Object.values(FITS).flat().includes(f), f + ' is used by a trade');
{ const m = merge({ halo: 1, lance: 1 }, dice(5), 0); for (const k in m) { const a = BOOKS.halo[k], b = BOOKS.lance[k]; assert(m[k] >= Math.min(a, b) - 1e-9 && m[k] <= Math.max(a, b) + 1e-9, k + ' meets in between'); } }
console.log(`${plans} plans, all different, ${rooms} parts, ${faults} faults, ${broke} broken tries, ${walls} walls, ${lines} lines, ${fed} needs fed, ${cut} with no way to a source, ${Date.now() - t0} ms`);
