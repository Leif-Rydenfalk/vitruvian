// node films/mix.mjs <film> <seconds> <out.wav> : music from sound.mjs, and the voice over it
import fs from 'node:fs'
import { execFileSync } from 'node:child_process'
const [film, seconds, out] = process.argv.slice(2)
const dir = new URL(`./${film}/`, import.meta.url).pathname
const n = Math.ceil(+seconds * 44100)
let [l, r] = [new Float32Array(n), new Float32Array(n)]
if (fs.existsSync(dir + 'sound.mjs')) {
  const s = await import(dir + 'sound.mjs')
  const [a, b] = await s.render(+seconds)
  l.set(a.subarray(0, n)); r.set(b.subarray(0, n))
}
if (fs.existsSync(dir + 'voice.json')) {
  const voice = new Float32Array(n)
  for (const { at, say } of JSON.parse(fs.readFileSync(dir + 'voice.json'))) {
    execFileSync('python3', ['-m', 'piper', '-m', 'en_US-ljspeech-high', '-f', 'v.wav', '--', say])
    execFileSync('ffmpeg', ['-v', 'error', '-y', '-i', 'v.wav', '-ar', '44100', '-ac', '1', '-f', 'f32le', 'v.raw'])
    const b = fs.readFileSync('v.raw'); const v = new Float32Array(b.buffer, b.byteOffset, b.length >> 2)
    const from = Math.floor(at * 44100)
    for (let i = 0; i < v.length && from + i < n; i++) voice[from + i] += v[i]
    console.log(at.toFixed(1), (v.length / 44100).toFixed(1), say)
  }
  let e = 0
  for (let i = 0; i < n; i++) { e = Math.max(Math.abs(voice[i]), e * 0.99996); const k = 1 - 0.72 * Math.min(1, e * 5); l[i] = l[i] * k + voice[i] * 0.95; r[i] = r[i] * k + voice[i] * 0.95 }
}
let top = 1e-6; for (let i = 0; i < n; i++) top = Math.max(top, Math.abs(l[i]), Math.abs(r[i]))
const k = Math.min(0.89 / top, 4), b = Buffer.alloc(44 + n * 4)
b.write('RIFF'); b.writeUInt32LE(36 + n * 4, 4); b.write('WAVEfmt ', 8); b.writeUInt32LE(16, 16); b.writeUInt16LE(1, 20); b.writeUInt16LE(2, 22); b.writeUInt32LE(44100, 24); b.writeUInt32LE(176400, 28); b.writeUInt16LE(4, 32); b.writeUInt16LE(16, 34); b.write('data', 36); b.writeUInt32LE(n * 4, 40)
for (let i = 0; i < n; i++) { const e = Math.min(1, i / 400, (n - i) / 9000); b.writeInt16LE(Math.round(l[i] * k * e * 32767), 44 + i * 4); b.writeInt16LE(Math.round(r[i] * k * e * 32767), 46 + i * 4) }
fs.writeFileSync(out, b)
