// node scripts/pairs.mjs <site url> <out> <part> <parts> : pictures of every matched work and every merge
import { chromium } from 'playwright'
import fs from 'node:fs'
const [url, out, part, of] = process.argv.slice(2)
const works = JSON.parse(fs.readFileSync('photos/photos.json')).map(w => [w.id, w.hash])
const merges = JSON.parse(fs.readFileSync('photos/merges.json')).flatMap((g, i) => g.items.map((m, j) => [`merge-${i}-${j}`, m.hash]))
const jobs = [...works, ...merges].filter((_, i) => i % +of === +part)
fs.mkdirSync(out, { recursive: true })
const browser = await chromium.launch({ args: ['--use-angle=swiftshader', '--enable-unsafe-swiftshader', '--ignore-gpu-blocklist'] })
// How near and how high the camera stands, by type: [share of the usual distance, slope]
const LENS = { 'city-quarter': [0.62, 0.2], 'new-castle': [0.8, 0.16], 'art-tower': [0.72, 0.02], 'art-town': [0.9, 0.16], bridge: [0.3, 0.1], tower: [0.78, 0.0], landmark: [0.6, 0.12], keep: [0.6, 0.16], merged: [0.7, 0.2], fusion: [0.8, 0.1], crag: [0.75, 0.12] }
const OWN = { atomium: [0.4, 0.05], 'water-cube': [0.85, 0.1], 'new-museum': [0.85, 0.02], pompidou: [0.8, 0.08], seattle: [0.72, 0.03], cctv: [0.6, 0.02], 'taj-mahal': [0.42, 0.05], 'saint-basil': [0.42, 0.06], 'hagia-sophia': [0.48, 0.08], himeji: [0.42, 0.06], carcassonne: [0.45, 0.08], wangjing: [0.66, 0.05], biosphere: [0.5, 0.04] }
const said = []
const one = async ([name, hash]) => {
  const kind = new URLSearchParams(hash).get('kind'), [W, H] = kind === 'art-tower' ? [600, 800] : [800, 600]
  const page = await browser.newPage({ viewport: { width: 800, height: 600 } })
  page.on('pageerror', e => said.push(`${name} ${e}`))
  const t = Date.now()
  try {
    await page.goto(`${url}#${hash}`)
    await page.waitForFunction(() => window.vitruvian?.stage?.settled, null, { timeout: 90000 })
    const data = await page.evaluate(async ([kind, lens, W, H]) => {
      const s = vitruvian.stage
      s.photoOn = false
      document.head.insertAdjacentHTML('beforeend', '<style>body *{visibility:hidden}canvas{visibility:visible}</style>')
      s.renderer.setPixelRatio(1); s.renderer.setSize(W, H, false); s.composer.setPixelRatio(1); s.composer.setSize(W, H)
      s.camera.aspect = W / H; s.camera.updateProjectionMatrix()
      // A city says where its camera stands, so that the picture is taken
      // from the same kind of place as the photograph beside it.
      const eye = s.model.facts.find(f => f[0] === 'Camera')?.[1].split(',').map(Number)
      if (eye) {
        s.home()
        const [x, y, z, tx, ty, tz, wide] = eye
        if (z > 20) {
          // From the air: the eye keeps its distance, so the near plane may
          // stay far back and the picture stays clean.
          s.camera.fov = wide; s.camera.near = Math.max(1, z / 300); s.camera.updateProjectionMatrix()
          s.camera.position.set(x, z, -y)
          s.controls.target.set(tx, tz, -ty)
          s.controls.update(); s.moved()
        } else s.gaze(...eye)
      }
      if (!eye && !s.walk) {
        // As a photographer would stand: near, and low.
        s.home()
        const [near, up] = lens
        const at = s.controls.target, v = s.camera.position.clone().sub(at)
        const far = v.length() * near, flat = Math.hypot(v.x, v.z)
        const mid = kind.startsWith('bridge') ? s.size.z * 0.3 : s.size.z * 0.45
        at.y = Math.max(mid, 2)
        const rise = Math.max(at.y + far * up, 6) - at.y
        s.camera.position.set(at.x + (v.x / flat) * far, at.y + rise, at.z + (v.z / flat) * far)
        s.controls.update(); s.moved()
        // A bridge is seen from its bank.
        if (kind.startsWith('bridge')) s.gaze(-0.3 * s.size.x, -0.24 * s.size.x, Math.max(6, s.size.z * 0.12), 0.06 * s.size.x, 0, s.size.z * 0.42, 58)
      }
      s.draw()
      return s.renderer.domElement.toDataURL('image/jpeg', 0.84)
    }, [kind, OWN[name] ?? LENS[Object.keys(LENS).find(k => kind.startsWith(k))] ?? [0.95, 0.12], W, H])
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
