// node films/render.mjs <film> <out folder> <shard> <shards> | sheet
import { chromium } from 'playwright'
import fs from 'node:fs'
const [film, out, part, of] = process.argv.slice(2)
fs.mkdirSync(out, { recursive: true })
const browser = await chromium.launch({ args: ['--use-angle=swiftshader', '--enable-unsafe-swiftshader', '--ignore-gpu-blocklist'] })
const page = await browser.newPage({ deviceScaleFactor: 1 })
const wrong = []
page.on('pageerror', e => wrong.push(String(e.stack ?? e)))
page.on('console', m => m.type() === 'error' && wrong.push(m.text()))
const fail = why => { fs.writeFileSync(`${out}/error.txt`, [why, ...wrong].join('\n')); console.error(why, wrong.join('\n')); process.exit(1) }
await page.goto(`http://localhost:4173/${film}/`)
await page.waitForFunction(() => window.film?.ready, null, { timeout: 60000 }).catch(() => fail('window.film never appeared'))
const info = await page.evaluate(async () => {
  await film.ready
  await document.fonts.ready
  const { width, height, fps, duration, poster, names } = film
  return { width, height, fps, duration, poster, names }
}).catch(e => fail(String(e)))
const { width, height, fps, duration } = info
await page.setViewportSize({ width, height })
const total = Math.round(fps * duration)
const sheet = part === 'sheet'
const frames = sheet ? Array.from({ length: 24 }, (_, i) => Math.floor((i + 0.5) / 24 * total)) : Array.from({ length: total }, (_, i) => i).filter(i => Math.floor(i / total * +of) === +part)
const t0 = Date.now()
for (const f of frames) {
  await page.evaluate(async t => { await film.seek(t) }, f / fps).catch(e => fail(`seek(${f / fps}): ${e}`))
  // Big frames of heavy scenes take a while to read back out of software GL,
  // and the thirty seconds Playwright allows by default is not always enough.
  await page.screenshot({ path: `${out}/${String(f).padStart(5, '0')}.jpg`, type: 'jpeg', quality: 94, timeout: 180000 })
}
fs.writeFileSync(`${out}/film.json`, JSON.stringify(info))
console.log(film, { width, height, fps, duration }, frames.length, 'frames', Math.round((Date.now() - t0) / frames.length), 'ms each')
if (wrong.length) fs.writeFileSync(`${out}/error.txt`, wrong.join('\n'))
await browser.close()
