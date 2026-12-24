// node scripts/pairs-page.mjs : viewer/public/pairs/index.html from photos/*.json and the pictures beside it
import fs from 'node:fs'
const dir = 'viewer/public/pairs/'
const esc = s => String(s).replace(/[&<>"]/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' })[c])
const works = JSON.parse(fs.readFileSync('photos/photos.json')).filter(w => fs.existsSync(`${dir}${w.id}.jpg`))
const merges = JSON.parse(fs.readFileSync('photos/merges.json'))
const by = Object.fromEntries(works.map(w => [w.id, w]))
const WAYS = { together: 'Every rule becomes one', rise: 'One turns into the other on the way up', sides: 'Each has its own side', strands: 'Wound around each other', patches: 'Grown together in patches', around: 'One is the skeleton around the other', graft: 'One grows out of the other' }
const photo = w => `<figure><a href="${esc(w.page)}"><img loading="lazy" width="800" height="600" src="${esc(w.thumb)}" alt="Photo of ${esc(w.name)}"></a><figcaption>Photo: ${esc(w.by)}, ${esc(w.lic)}</figcaption></figure>`
const made = (file, hash, note) => `<figure><a href="../#${esc(hash)}"><img loading="lazy" width="800" height="600" src="${file}.jpg" alt="${esc(note)}"></a><figcaption>${esc(note)}</figcaption></figure>`
const groups = [['Cities and their plans', w => w.kind === 'real-city'], ['Towers and houses', w => /tower|house/.test(w.kind)], ['Bridges', w => /bridge/.test(w.kind)], ['Landmarks', w => w.kind === 'landmark'], ['Interiors', w => w.kind === 'interior']]
const named = groups.map(g => g[1])
groups.splice(3, 0, ['Castles and old monuments', w => !named.some(f => f(w))])
const html = `<!doctype html><html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>Real buildings and their rules, Vitruvian</title>
<style>:root{color-scheme:light dark;--p:#e8ebe6;--i:#14191c;--s:#4d5a5e;--l:#9aa6a5}@media(prefers-color-scheme:dark){:root{--p:#14191c;--i:#e8ebe6;--s:#a9b5b4;--l:#47545a}}
body{margin:0;background:var(--p);color:var(--i);font:17px/1.5 Archivo,system-ui,sans-serif}main{max-width:1240px;margin:auto;padding:40px 20px 90px}h1{font-size:clamp(34px,6vw,64px);line-height:1.04;letter-spacing:-.02em;margin:0 0 18px;max-width:15ch}h2{font-size:30px;margin:72px 0 6px}h3{font-size:19px;margin:0 0 8px}p{max-width:66ch;margin:0 0 14px;color:var(--s)}a{color:inherit}nav{display:flex;flex-wrap:wrap;gap:8px 20px;margin-top:24px}
.pairs{display:grid;grid-template-columns:repeat(auto-fill,minmax(min(100%,560px),1fr));gap:34px 28px;margin-top:22px}.pair>div{display:grid;grid-template-columns:1fr 1fr;gap:4px}.row{display:grid;grid-template-columns:repeat(auto-fill,minmax(min(100%,270px),1fr));gap:18px 6px;margin-top:18px}
.tall{grid-template-columns:repeat(auto-fill,minmax(min(46%,190px),1fr))}.tall img{aspect-ratio:3/4}.lead{margin:26px 0}.lead img{aspect-ratio:16/9}figure{margin:0}img{display:block;width:100%;height:auto;aspect-ratio:4/3;object-fit:cover;background:var(--l)}figcaption{font-size:13.5px;line-height:1.35;padding-top:6px;color:var(--s)}</style>
<main><h1>Real buildings and their rules</h1><p>${works.length} real buildings, rooms, city quarters and city plans, each beside what the engine makes from its rules. The engine copies no picture and stores no model of these works: it reads each one as a short list of design moves, and builds from them. They are studies of an idea, and some come closer than others. Click a picture to open the source or the design.</p>
<figure class="lead"><a href="../#kind=art-town&amp;seed=1"><img width="800" height="600" src="merge-8-0.jpg" alt="A town grown from Gothic, high-tech, Art Nouveau and coral rules"></a><figcaption>One town, grown from the rules of four kinds of art and building</figcaption></figure>
<nav><a href="#merges">Merges</a>${groups.map(([n], i) => `<a href="#g${i}">${n}</a>`).join('')}<a href="../">Open the engine</a></nav>
<h2 id="merges">Merged</h2><p>Merging can mean several things. These are the ways the engine knows.</p>
${merges.map((g, i) => `<section><h2>${esc(g.title)}</h2><div class="row${/art-tower/.test(g.items[0].hash) ? ' tall' : ''}">${g.of.map(id => by[id] ? photo(by[id]) : '').join('')}${g.items.map((m, j) => fs.existsSync(`${dir}merge-${i}-${j}.jpg`) ? made(`merge-${i}-${j}`, m.hash, WAYS[m.note] ?? m.note) : '').join('')}</div></section>`).join('\n')}
${groups.map(([n, f], i) => `<h2 id="g${i}">${n}</h2><div class="pairs">${works.filter(f).map(w => `<section class="pair"><h3>${esc(w.name)}, ${esc(w.place)}</h3><div>${photo(w)}${made(w.id, w.hash, 'Built from its rules')}</div></section>`).join('\n')}</div>`).join('\n')}
<h2>Sources</h2><p>Photos are from Wikimedia Commons under the licence named below each one. The engine's pictures are made from open source code under Apache 2.0.</p></main></html>`
fs.writeFileSync(dir + 'index.html', html)
console.log(works.length, 'works')
