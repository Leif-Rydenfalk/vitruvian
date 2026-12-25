// node scripts/shots.mjs <site url> <list> <out> : one picture for each line of a list.
// A line is: name | hash of the design | share of the usual distance | slope | turn in degrees
// | room name, which takes the picture inside that room at eye level instead.
import { chromium } from 'playwright'
import fs from 'node:fs'
const [url, list, out] = process.argv.slice(2)
const jobs = fs.readFileSync(list, 'utf8').split('\n').filter(l => l.trim() && !l.startsWith('#')).map(l => l.split('|').map(s => s.trim()))
fs.mkdirSync(out, { recursive: true })
const browser = await chromium.launch({ args: ['--use-angle=swiftshader', '--enable-unsafe-swiftshader', '--ignore-gpu-blocklist'] })
const said = []
const one = async ([name, hash, near = '0.8', up = '0.3', turn = '0', room = '']) => {
  const page = await browser.newPage({ viewport: { width: 960, height: 640 } })
  page.on('pageerror', e => said.push(`${name} ${e}`))
  const t = Date.now()
  try {
    await page.goto(`${url}#${hash}`)
    await page.waitForFunction(() => window.vitruvian?.stage?.settled, null, { timeout: 120000 })
    const [data, bad, facts] = await page.evaluate(async ([near, up, turn, room]) => {
      const s = vitruvian.stage
      s.photoOn = false
      document.head.insertAdjacentHTML('beforeend', '<style>body *{visibility:hidden}canvas{visibility:visible}</style>')
      s.renderer.setPixelRatio(1); s.renderer.setSize(960, 640, false); s.composer.setPixelRatio(1); s.composer.setSize(960, 640)
      s.camera.aspect = 1.5; s.camera.updateProjectionMatrix()
      if (room) {
        const all = s.model.spaces ?? vitruvian.model?.spaces ?? []
        const i = all.findIndex(q => q[0] === room)
        if (i >= 0) s.enterRoom(all[i], Math.round(turn))
      }
      if (!s.walk) {
        s.home()
        const at = s.controls.target, v = s.camera.position.clone().sub(at), far = v.length() * near
        const a = Math.atan2(v.z, v.x) + turn * Math.PI / 180
        at.y = Math.max(s.size.z * 0.4, 2)
        s.camera.position.set(at.x + Math.cos(a) * far, Math.max(at.y + far * up, 2), at.z + Math.sin(a) * far)
        s.controls.update(); s.moved()
      }
      s.draw()
      return [s.renderer.domElement.toDataURL('image/jpeg', 0.86), s.model.checks.filter(c => c.failed).map(c => c.rule), s.model.facts]
    }, [+near, +up, +turn, room])
    fs.writeFileSync(`${out}/${name}.jpg`, Buffer.from(data.split(',')[1], 'base64'))
    said.push(`${name} ${Date.now() - t} ms failed: ${bad.join(',') || 'nothing'} | ${facts.filter(f => /Status|Inspector|Structure/.test(f[0])).map(f => f.join(' ')).join(' | ').slice(0, 900)}`)
  } catch (e) { said.push(`${name} FAILED ${String(e).slice(0, 300)}`) }
  await page.close()
}
await Promise.all([0, 1, 2].map(async () => { while (jobs.length) await one(jobs.shift()) }))
fs.writeFileSync(`${out}/log.txt`, said.join('\n') + '\n')
await browser.close()
