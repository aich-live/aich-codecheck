// After npm run build, run node bench/site.mjs from the repository root.
// Check the same utilisation targets and absolute tolerance as tests/reference.rs.
import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import os from 'node:os'
import init, { check } from '../wasm/pkg/check.js'
import { defaults, floor } from '../site/floor.mjs'

await init({ module_or_path: readFileSync('wasm/pkg/check_bg.wasm') })
const examples = ['steel', 'timber', 'concrete'].map(name =>
  readFileSync('docs/examples/' + name + '.json', 'utf8'))
const targets = [0.5, 13 / 24, 120000 / (405 * 500 / 1.15)]
const matches = examples.filter((input, i) =>
  Math.abs(JSON.parse(check(input)).utilisation - targets[i]) < 1e-10).length
assert.equal(matches, targets.length, 'Worked example disagreement')

const [steel, timber] = examples.map(input => JSON.parse(input).member)
const run = () => floor(defaults, steel, timber, check)
const warm = run()
assert.equal(warm.members.length, 25)
assert.ok(warm.members.every(m => m.checks.length && Number.isFinite(m.utilisation)))
const times = []
const end = performance.now() + 60000
do {
  const result = run()
  assert.equal(result.rows, warm.rows)
  times.push(result.ms)
} while (performance.now() < end)

times.sort((a, b) => a - b)
const mid = Math.floor(times.length / 2)
const median = f => (f(times[mid]) + f(times[times.length - 1 - mid])) / 2
const machine = [os.type(), os.release(), os.arch(), os.cpus()[0].model].join(' ')
const ms = median(t => t).toFixed(3)
const rate = Math.round(median(t => warm.rows * 1000 / t))
console.log(`One WebAssembly thread on ${machine}, Node.js ${process.version}.

| Default floor | Median ms | Median checks/s | Worked examples matched |
| --- | ---: | ---: | ---: |
| ${warm.rows} check rows | ${ms} | ${rate} | ${matches}/${targets.length} |

${times.length} timed floors after one warm-up.`)
