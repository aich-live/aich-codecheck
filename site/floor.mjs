// Simply supported joists deliver point reactions to three restrained girders.
// Dimensions are in mm. A design pressure in kN/m² times a width in m gives N/mm.
export const defaults = { span: 5, load: 5, depth: 225 }

function joist(base, length, depth, w) {
  const member = { ...base, h: depth, ly: length, lz: length / 2, effective_lt: length / 2 }
  const actions = Array.from({ length: 11 }, (_, i) => {
    const x = length * i / 10
    return { vz: w * (length / 2 - x), my: w * x * (length - x) / 2 }
  })
  return { member, actions }
}

function girder(base, scale, force) {
  const member = {
    ...base, lengths: [6000, 6000],
    area: base.area * scale ** 2, avy: base.avy * scale ** 2, avz: base.avz * scale ** 2,
    wy: base.wy * scale ** 3, wz: base.wz * scale ** 3,
    iy: base.iy * scale ** 4, iz: base.iz * scale ** 4
  }
  // Edge joists bear directly over the supports. Sample both sides of each interior load.
  let vz = 9 * force / 2
  let my = 0
  const actions = [{ vz, my }]
  for (let i = 1; i <= 9; i++) {
    my += vz * 600
    actions.push({ vz, my })
    vz -= force
    actions.push({ vz, my })
  }
  actions.push({ vz, my: 0 })
  return { member, actions }
}

export function floor({ span, load, depth }, steel, timber, check) {
  const start = performance.now()
  const length = span * 1000
  const reaction = load * 0.6 * length / 2
  const members = []
  let rows = 0
  function add(id, model) {
    const report = JSON.parse(check(JSON.stringify(model)))
    rows += report.checks.length
    members.push({ id, ...report })
  }
  for (let line = 0; line < 3; line++) {
    add('G' + (line + 1), girder(steel, depth / 150, reaction * (line === 1 ? 2 : 1)))
    if (line === 2) break
    for (let i = 0; i <= 10; i++) {
      const width = i === 0 || i === 10 ? 0.3 : 0.6
      add('J' + (line * 11 + i + 1), joist(timber, length, depth, load * width))
    }
  }
  return { members, rows, ms: performance.now() - start }
}
