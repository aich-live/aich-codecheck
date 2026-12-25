// Inputs for the shared performance check of aich-live/.github. The members come from docs/examples and the demo.
import { readFileSync } from 'node:fs'
import { defaults, floor } from '../site/floor.mjs'

const example = name => JSON.parse(readFileSync(new URL(`../docs/examples/${name}.json`, import.meta.url), 'utf8'))

/** Node.js does not fetch file URLs, so the module gets the bytes of its binary here. */
async function start({ default: init, check }) {
  globalThis.fetch = async url => readFileSync(url)
  await init()
  return check
}

/** The inputs of a floor of 25 members, as the demo writes them. */
function members(check) {
  const inputs = []
  floor(defaults, example('steel').member, example('timber').member, input => {
    inputs.push(input)
    return check(input)
  })
  return inputs
}

/** One member with its forces at many stations, as a frame analysis returns them. */
function stations(name, count, force) {
  const { member } = example(name)
  return JSON.stringify({ member, actions: Array.from({ length: count }, (_, i) => force(Math.sin(i))) })
}

export default [
  {
    // A design is checked whole after each change: here floors of 25 steel and timber members.
    name: 'check floors, by members',
    size: 25,
    limits: { bytesPerItem: 62000 },
    async prepare(library, size) {
      const check = await start(library)
      return { check, inputs: Array.from({ length: size / 25 }, () => members(check)).flat() }
    },
    run: ({ check, inputs }) => inputs.map(input => check(input))
  },
  {
    // Concrete integrates the section again at every station, the dearest check of a frame.
    name: 'check a concrete column, by stations',
    size: 40,
    limits: { bytesPerItem: 43000 },
    prepare: async (library, size) => ({ check: await start(library),
      input: stations('column', size, x => ({ n: 350000 + 20000 * x, my: 1000000 * (2 + x) })) }),
    run: ({ check, input }) => check(input)
  }
]
