// node scripts/shots.mjs <site url> <list> <out> : one picture for each line of a list.
// A line is: name | hash of the design | share of the usual distance | slope | turn in degrees
import { chromium } from 'playwright'
import fs from 'node:fs'
const [url, list, out] = process.argv.slice(2)
const jobs = fs.readFileSync(list, 'utf8').split('\n').filter(l => l.trim() && !l.startsWith('#')).map(l => l.split('|').map(s => s.trim()))
fs.mkdirSync(out, { recursive: true })
const browser = await chromium.launch({ channel: 'chrome', args: ['--use-angle=swiftshader', '--enable-unsafe-swiftshader', '--ignore-gpu-blocklist'] })
const said = []
const one = async ([name, hash, near = '0.8', up = '0.3', turn = '0', room = '']) => {
  const page = await browser.newPage({ viewport: { width: 960, height: 640 } })
  page.on('pageerror', e => said.push(`${name} ${e}`))
  const t = Date.now()
  try {
    await page.goto(`${url}#${hash}`)
    await page.waitForFunction(() => window.vitruvian?.stage?.settled, null, { timeout: 300000 })
    const [data, bad, facts] = await page.evaluate(async ([near, up, turn, room, axis]) => {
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
        // The rooms that answer to the names, the largest first.
        const many = room.split('/').flatMap(n => s.model.spaces.filter(r => r.includes(n)).sort((a, b) => size(b) - size(a)))
        if (!many.length) throw new Error(`no ${room} among ${[...new Set(s.model.spaces.map(r => r.find(x => typeof x === 'string')))].join(', ')}`)
        let one = many[0]
        const t = performance.now()
        if (one && axis) {
          // From just inside one end, looking down the long axis of the room.
          // Of several places and rooms, the one that sees furthest wins, so
          // that no picture is taken from inside a pier or a stair.
          s.enterRoom(one, 0)
          const eye = s.camera.position.clone(), look = (p, d, max) => s.solid.sight(p, d.normalize(), max)
          const V = (x, y, z) => eye.clone().set(x, y, z)
          let best = null
          for (const r of many.slice(0, 6)) {
            const c = r.slice(3), at = [0, 1, 2, 3].map(i => [c[i * 2], c[i * 2 + 1]])
            const long = Math.hypot(at[1][0] - at[0][0], at[1][1] - at[0][1]) > Math.hypot(at[2][0] - at[1][0], at[2][1] - at[1][1]) ? 1 : 0
            const mid = (i, j) => [(at[i][0] + at[j][0]) / 2, (at[i][1] + at[j][1]) / 2]
            let p = long ? mid(3, 0) : mid(0, 1), q = long ? mid(1, 2) : mid(2, 3)
            if (axis === 2) [p, q] = [q, p]
            const l = Math.hypot(q[0] - p[0], q[1] - p[1]), d = [(q[0] - p[0]) / l, (q[1] - p[1]) / l]
            for (const on of [1.5, 2.2, 3]) for (const off of [0.5, -0.5, 0, 1.1, -1.1]) {
              const [x, y, z] = [p[0] + d[0] * on - d[1] * off, c[8] + 2.1, -(p[1] + d[1] * on + d[0] * off)]
              let near = 9
              for (let k = 0; k < 8; k++) near = Math.min(near, look(V(x, y, z), V(Math.cos(k * Math.PI / 4), 0, Math.sin(k * Math.PI / 4)), 9))
              if (near < 0.7) continue
              let far = 3 * Math.min(look(V(x, y, z), V(0, 1, 0), 12), 9)
              for (const side of [-0.5, -0.25, 0, 0.25, 0.5]) far += look(V(x, y, z), V(d[0] * Math.cos(side) - d[1] * Math.sin(side), 0, -(d[0] * Math.sin(side) + d[1] * Math.cos(side))), 24)
              if (!best || far > best.far) best = { far, r, x, y, z, yaw: Math.atan2(-d[0], d[1]) }
            }
          }
          if (!best) throw new Error(`nowhere to stand in ${room}`)
          one = best.r
          s.stand(best.x, best.y, best.z, best.yaw, 0.06, 78)
        } else if (one) s.enterRoom(one, turn)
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
      // The eye takes a moment to open up under a roof; the picture waits for it.
      if (room) for (let i = 1, t = performance.now(); i < 80; i++) s.enclose(t + i * 250)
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
    }, [near === 'lookout' ? near : +near, +up, +turn || 0, room, { a: 1, b: 2 }[turn] ?? 0])
    fs.writeFileSync(`${out}/${name}.jpg`, Buffer.from(data.split(',')[1], 'base64'))
    said.push(`${name} ${Date.now() - t} ms failed: ${bad.join(',') || 'nothing'} | ${facts.filter(f => /Walk|Status|Inspector|Structure/.test(f[0])).map(f => f.join(' ')).join(' | ').slice(0, 900)}`)
  } catch (e) { said.push(`${name} FAILED ${String(e).slice(0, 300)}`) }
  await page.close()
}
await Promise.all([0, 1, 2].map(async () => { while (jobs.length) await one(jobs.shift()) }))
fs.writeFileSync(`${out}/log.txt`, said.join('\n') + '\n')
await browser.close()
