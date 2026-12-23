// node scripts/pairs.mjs <site url> <out> <part> <parts> : pictures of every matched work and every merge
import { chromium } from 'playwright'
import fs from 'node:fs'
const [url, out, part, of] = process.argv.slice(2)
const works = JSON.parse(fs.readFileSync('photos/photos.json')).map(w => [w.id, `kind=${w.kind}&seed=1&moves=like:${w.id}`])
const merges = JSON.parse(fs.readFileSync('photos/merges.json')).flatMap((g, i) => g.items.map((m, j) => [`merge-${i}-${j}`, m.hash]))
const jobs = [...works, ...merges].filter((_, i) => i % +of === +part)
fs.mkdirSync(out, { recursive: true })
const browser = await chromium.launch({ args: ['--use-angle=swiftshader', '--enable-unsafe-swiftshader', '--ignore-gpu-blocklist'] })
const said = []
const one = async ([name, hash]) => {
  const page = await browser.newPage({ viewport: { width: 720, height: 540 } })
  page.on('pageerror', e => said.push(`${name} ${e}`))
  const t = Date.now()
  try {
    await page.goto(`${url}#${hash}`)
    await page.waitForFunction(() => window.vitruvian?.stage?.settled, null, { timeout: 90000 })
    const data = await page.evaluate(async () => {
      const s = vitruvian.stage
      s.photoOn = false
      document.head.insertAdjacentHTML('beforeend', '<style>body *{visibility:hidden}canvas{visibility:visible}</style>')
      s.renderer.setPixelRatio(1); s.renderer.setSize(720, 540, false); s.composer.setPixelRatio(1); s.composer.setSize(720, 540)
      s.camera.aspect = 4 / 3; s.camera.updateProjectionMatrix()
      if (!s.walk) s.home()
      s.draw()
      return s.renderer.domElement.toDataURL('image/jpeg', 0.86)
    })
    fs.writeFileSync(`${out}/${name}.jpg`, Buffer.from(data.split(',')[1], 'base64'))
    const bad = await page.evaluate(() => vitruvian.stage.model.checks.filter(c => c.failed).map(c => c.rule))
    said.push(`${name} ${Date.now() - t} ms ${bad.join(',')}`)
  } catch (e) { said.push(`${name} FAILED ${String(e).slice(0, 200)}`) }
  await page.close()
}
const queue = [...jobs]
await Promise.all([0, 1].map(async () => { while (queue.length) await one(queue.shift()) }))
fs.writeFileSync(`${out}/log-pairs-${part}.txt`, said.join('\n'))
await browser.close()
