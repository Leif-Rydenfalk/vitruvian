// node scripts/shots.mjs <site url> <list> <out> : one picture for each line of a list.
// A line is: name | hash of the design | share of the usual distance | slope | turn in degrees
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
    await page.waitForFunction(() => window.vitruvian?.stage?.settled, null, { timeout: 300000 })
    const [data, bad, facts] = await page.evaluate(async ([near, up, turn, room]) => {
      const s = vitruvian.stage
      s.photoOn = false
      document.head.insertAdjacentHTML('beforeend', '<style>body *{visibility:hidden}canvas{visibility:visible}</style>')
      s.renderer.setPixelRatio(1); s.renderer.setSize(1536, 1024, false); s.composer.setPixelRatio(1); s.composer.setSize(1536, 1024)
      s.camera.aspect = 1.5; s.camera.updateProjectionMatrix()
      const look = near === 'lookout' && s.model.facts.find(f => f[0] === 'Lookout')?.[1].split(',').map(Number)
      const walked = []
      if (room && room.startsWith('fact:')) {
        // The model says where to stand: a fact holding x y z and a heading
        // in degrees. A generator knows what it made and where it is worth
        // looking from, which no rule about the corner of a room can guess.
        const want = room.slice(5)
        const line = (s.model.facts || []).find(f => f[0] === want)
        const n = line ? String(line[1]).trim().split(/[\s,]+/).map(Number) : []
        const t = performance.now()
        if (n.length >= 4 && n.every(v => v === v)) {
          s.sort()
          s.stand(n[0], n[2], -n[1], n[3] * Math.PI / 180, -0.05, 74)
          walked.push(['Walk', `${want}, floors and walls sorted in ${Math.round(performance.now() - t)} ms`])
        } else {
          s.enter()
          walked.push(['Walk', `no fact named ${want}, stood in the street`])
        }
      } else if (room) {
        // From inside a room, and then a walk of 20 seconds straight ahead.
        const size = r => Math.abs((r[7] - r[3]) * (r[8] - r[4])) + Math.abs((r[5] - r[3]) * (r[6] - r[4]))
        const one = s.model.spaces.filter(r => r.includes(room)).sort((a, b) => size(b) - size(a))[0]
        const t = performance.now()
        if (one) s.enterRoom(one, turn)
        else s.enter()
        walked.push(['Walk', `${one ? room : 'street'}, floors and walls sorted in ${Math.round(performance.now() - t)} ms`])
      } else if (look) {
        // From where the model says that somebody could stand.
        s.controls.target.set(look[3], look[5], -look[4]); s.camera.position.set(look[0], look[2], -look[1])
        s.camera.fov = 70; s.camera.updateProjectionMatrix(); s.camera.lookAt(s.controls.target); s.moved()
      } else if (!s.walk) {
        s.home()
        const at = s.controls.target, v = s.camera.position.clone().sub(at), far = v.length() * near
        const a = Math.atan2(v.z, v.x) + turn * Math.PI / 180
        at.y = Math.max(s.size.z * 0.4, 2)
        s.camera.position.set(at.x + Math.cos(a) * far, Math.max(at.y + far * up, 2), at.z + Math.sin(a) * far)
        s.controls.update(); s.moved()
      }
      // The eye has time to get used to the light, as a visitor's has.
      s.sampled = 0; s.enclose(performance.now() + 1000); s.insideness = s.want ?? 0; s.ownLight()
      s.draw()
      const picture = s.renderer.domElement.toDataURL('image/jpeg', 0.86)
      if (room) {
        const a = s.camera.position.clone(), t = performance.now()
        s.keys.add('KeyW')
        for (let i = 0; i < 400; i++) s.step(0.05)
        s.keys.clear()
        const b = s.camera.position
        walked.push(['Walk', `400 steps in ${Math.round(performance.now() - t)} ms, ${Math.hypot(b.x - a.x, b.z - a.z).toFixed(1)} m on and ${(b.y - a.y).toFixed(1)} m up`])
      }
      return [picture, s.model.checks.filter(c => c.failed).map(c => c.rule), [...walked, ...s.model.facts]]
    }, [near === 'lookout' ? near : +near, +up, +turn, room])
    fs.writeFileSync(`${out}/${name}.jpg`, Buffer.from(data.split(',')[1], 'base64'))
    said.push(`${name} ${Date.now() - t} ms failed: ${bad.join(',') || 'nothing'} | ${facts.filter(f => /Walk|Status|Inspector|Structure/.test(f[0])).map(f => f.join(' ')).join(' | ').slice(0, 900)}`)
  } catch (e) { said.push(`${name} FAILED ${String(e).slice(0, 300)}`) }
  await page.close()
}
await Promise.all([0, 1, 2].map(async () => { while (jobs.length) await one(jobs.shift()) }))
fs.writeFileSync(`${out}/log.txt`, said.join('\n') + '\n')
await browser.close()
