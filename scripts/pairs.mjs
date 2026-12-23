// node scripts/pairs.mjs <site url> <out> <part> <parts> : pictures of every matched work and every merge
import { chromium } from 'playwright'
import fs from 'node:fs'
const [url, out, part, of] = process.argv.slice(2)
const works = JSON.parse(fs.readFileSync('photos/photos.json')).map(w => [w.id, `kind=${w.kind}&seed=1&moves=like:${w.id}`])
const merges = JSON.parse(fs.readFileSync('photos/merges.json')).flatMap((g, i) => g.items.map((m, j) => [`merge-${i}-${j}`, m.hash]))
const jobs = [...works, ...merges].filter((_, i) => i % +of === +part)
fs.mkdirSync(out, { recursive: true })
const browser = await chromium.launch({ args: ['--use-angle=swiftshader', '--enable-unsafe-swiftshader', '--ignore-gpu-blocklist'] })
// How near and how high the camera stands, by type: [share of the usual distance, slope]
const LENS = { 'art-tower': [0.8, 0.02], 'art-town': [0.5, 0.2], bridge: [0.3, 0.1], tower: [0.78, 0.0], landmark: [0.56, 0.12], keep: [0.6, 0.16], merged: [0.62, 0.2], fusion: [0.8, 0.1], crag: [0.75, 0.12] }
const said = []
const one = async ([name, hash]) => {
  const page = await browser.newPage({ viewport: { width: 800, height: 600 } })
  page.on('pageerror', e => said.push(`${name} ${e}`))
  const t = Date.now()
  try {
    await page.goto(`${url}#${hash}`)
    await page.waitForFunction(() => window.vitruvian?.stage?.settled, null, { timeout: 90000 })
    const data = await page.evaluate(async ([kind, LENS]) => {
      const s = vitruvian.stage
      s.photoOn = false
      document.head.insertAdjacentHTML('beforeend', '<style>body *{visibility:hidden}canvas{visibility:visible}</style>')
      s.renderer.setPixelRatio(1); s.renderer.setSize(800, 600, false); s.composer.setPixelRatio(1); s.composer.setSize(800, 600)
      s.camera.aspect = 4 / 3; s.camera.updateProjectionMatrix()
      if (!s.walk) {
        // As a photographer would stand: near, and low.
        s.home()
        const [near, up] = LENS[Object.keys(LENS).find(k => kind.startsWith(k))] ?? [0.6, 0.13]
        const at = s.controls.target, v = s.camera.position.clone().sub(at)
        const far = v.length() * near, flat = Math.hypot(v.x, v.z)
        const mid = kind.startsWith('bridge') ? s.size.z * 0.3 : s.size.z * 0.45
        at.y = Math.max(mid, 2)
        const rise = Math.max(at.y + far * up, 6) - at.y
        s.camera.position.set(at.x + (v.x / flat) * far, at.y + rise, at.z + (v.z / flat) * far)
        s.controls.update(); s.moved()
      }
      s.draw()
      return s.renderer.domElement.toDataURL('image/jpeg', 0.84)
    }, [new URLSearchParams(hash).get('kind'), LENS])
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
