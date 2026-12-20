<script setup lang="ts">
// Sample concurrent beam actions and keep the worst station for each check.
// Use the same web adapter as the npm package.
import { computed, onMounted, ref } from "vue"
import init, { check } from "../wasm/pkg/check.js"
import binary from "../wasm/pkg/check_bg.wasm?url"
import reference from "../docs/examples/steel.json"

type Row = { name: string, clause: string, utilisation: number, station: number, pass: boolean }
const scale = ref(1)
const span = ref<number | string>(6)
const load = ref<number | string>(12)
const status = ref("Loading WebAssembly…")

onMounted(async () => {
  try {
    await init({ module_or_path: binary })
    status.value = ""
  } catch (error) {
    status.value = String(error)
  }
})

function beam(s: number, length: number) {
  const m = reference.member
  return {
    ...m, lengths: [length, length],
    area: m.area * s ** 2, avy: m.avy * s ** 2, avz: m.avz * s ** 2,
    wy: m.wy * s ** 3, wz: m.wz * s ** 3,
    iy: m.iy * s ** 4, iz: m.iz * s ** 4
  }
}

const result = computed(() => {
  if (status.value) return { message: status.value }
  const length = Number(span.value) * 1000
  const w = Number(load.value)
  if (!(length > 0 && w > 0)) return { message: "Enter a positive span and load." }
  const member = beam(scale.value, length)
  const actions = Array.from({ length: 21 }, (_, i) => {
    const x = length * i / 20
    return { vz: w * (length / 2 - x), my: w * x * (length - x) / 2 }
  })
  try {
    const report: { checks: Row[], pass: boolean } = JSON.parse(check(JSON.stringify({ member, actions })))
    const worst = new Map<string, Row>()
    for (const row of report.checks) {
      const key = row.name + row.clause
      if ((worst.get(key)?.utilisation ?? -1) <= row.utilisation) worst.set(key, row)
    }
    return { rows: [...worst.values()], pass: report.pass }
  } catch (error) {
    return { message: String(error) }
  }
})
</script>

<template>
  <div class="inputs">
    <label>Section
      <select v-model="scale">
        <option :value="1">I · 200 mm deep</option>
        <option :value="1.5">I · 300 mm deep</option>
      </select>
    </label>
    <label>Span (m)<input v-model.number="span" type="number" min="0" step="any"></label>
    <label>Load (kN/m)<input v-model.number="load" type="number" min="0" step="any"></label>
  </div>
  <p role="status">{{ result.message || (result.pass ? "All checks pass" : "One or more checks fail") }}</p>
  <table v-if="result.rows">
    <thead><tr><th>Check</th><th>Clause</th><th>Utilisation</th><th>Result</th></tr></thead>
    <tbody>
      <tr v-for="row in result.rows" :key="row.name + row.clause">
        <td>{{ row.name }}</td><td>{{ row.clause }}</td>
        <td>{{ row.utilisation.toFixed(3) }}</td><td>{{ row.pass ? "Pass" : "Fail" }}</td>
      </tr>
    </tbody>
  </table>
</template>

<style scoped>
.inputs { display: grid; grid-template-columns: repeat(auto-fit, minmax(10rem, 1fr)); gap: 1rem; }
input, select {
  display: block;
  width: 100%;
  padding: .5rem;
  border: 1px solid var(--vp-c-divider);
  border-radius: .4rem;
  background: var(--vp-c-bg-soft);
}
</style>
