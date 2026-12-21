import fs from 'node:fs'
import path from 'node:path'

const source = path.resolve('..', 'pkg')
const destination = path.resolve('public', 'pkg')
if (!fs.existsSync(path.join(source, 'p_logic.js'))) {
  throw new Error('缺少根目录 pkg；请先运行 npm run wasm。')
}
fs.mkdirSync(destination, { recursive: true })
fs.cpSync(source, destination, { recursive: true })
