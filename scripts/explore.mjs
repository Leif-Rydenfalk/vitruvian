// node scripts/explore.mjs <built viewer> <notes.jsonl> [port] : shows the
// viewer on this computer only, and keeps the notes from a walk in a file.
import http from 'node:http'
import fs from 'node:fs'
import path from 'node:path'
const [dir, notes, port = '4177'] = process.argv.slice(2)
const root = path.resolve(dir)
const KIND = { '.html': 'text/html; charset=utf-8', '.js': 'text/javascript', '.css': 'text/css', '.wasm': 'application/wasm', '.json': 'application/json', '.jpg': 'image/jpeg', '.png': 'image/png', '.svg': 'image/svg+xml', '.woff2': 'font/woff2', '.webp': 'image/webp' }
const home = [`127.0.0.1:${port}`, `localhost:${port}`]
http.createServer((q, a) => {
  if (!home.includes(q.headers.host)) return a.writeHead(403).end()
  let at
  try { at = decodeURIComponent(new URL(q.url, 'http://x').pathname) } catch { return a.writeHead(400).end() }
  if (q.method === 'POST' && at === '/notes') {
    // Only the page itself may write.
    if (!home.includes((q.headers.origin ?? '').replace('http://', ''))) return a.writeHead(403).end()
    let text = ''
    q.on('data', d => (text += d).length > 20000 && q.destroy())
    q.on('end', () => {
      try {
        fs.appendFileSync(notes, JSON.stringify(JSON.parse(text)) + '\n')
        a.writeHead(204).end()
      } catch { a.writeHead(400).end() }
    })
    return
  }
  const file = path.join(root, at.endsWith('/') ? at + 'index.html' : at)
  if (!file.startsWith(root + path.sep) || !fs.existsSync(file) || fs.statSync(file).isDirectory()) return a.writeHead(404).end()
  a.writeHead(200, { 'content-type': KIND[path.extname(file)] ?? 'application/octet-stream', 'cache-control': 'no-store' })
  fs.createReadStream(file).pipe(a)
}).listen(+port, '127.0.0.1', () => console.log(`http://localhost:${port}/?notes`))
