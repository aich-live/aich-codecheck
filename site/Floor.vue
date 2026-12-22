<script setup lang="ts">
// Keep one request in flight and collapse slider changes to the latest floor.
// The plan follows member order from the top girder to the bottom girder.
import { computed, onMounted, onBeforeUnmount, reactive, ref, shallowRef, watch } from 'vue'
import { defaults } from './floor.mjs'

type Row = { name: string, clause: string, station: number, utilisation: number, pass: boolean }
type Member = { id: string, checks: Row[], governing: number, utilisation: number, pass: boolean }
type Result = { members: Member[], ms: number, rows: number }

const inputs = reactive({ ...defaults })
const result = shallowRef<Result>()
const selection = ref('J6')
const selected = computed(() => result.value?.members.find(m => m.id === selection.value))
const critical = computed(() => selected.value?.checks[selected.value.governing])
const status = ref('Loading WebAssembly…')
let worker: Worker | undefined
let busy = false
let pending = false

function update() {
  if (!worker) return
  if (busy) {
    pending = true
    return
  }
  busy = true
  pending = false
  if (result.value) status.value = 'Updating…'
  worker.postMessage({ ...inputs })
}

function fail(message: string) {
  result.value = undefined
  status.value = 'Cannot calculate floor. ' + message
}

onMounted(() => {
  try {
    worker = new Worker(new URL('./floor.worker.js', import.meta.url), { type: 'module' })
    worker.onerror = event => fail(event.message)
    worker.onmessage = ({ data }: MessageEvent<Result | { error: string }>) => {
      busy = false
      if (pending) return update()
      if ('error' in data) return fail(data.error)
      result.value = data
      status.value = ''
    }
    update()
  } catch (error) {
    fail(String(error))
  }
})
watch(inputs, update)
onBeforeUnmount(() => worker?.terminate())

function band(m: Member) {
  return !m.pass ? 'high' : m.utilisation > 0.8 ? 'near' : 'low'
}

function percent(value: number) {
  return (100 * value).toFixed(1) + '%'
}
</script>

<template>
  <section class="floor" aria-label="Interactive floor plan">
    <div class="controls">
      <label>Joist span · {{ inputs.span }} m
        <input v-model.number="inputs.span" type="range" min="3" max="6" step="0.1">
      </label>
      <label>Load · {{ inputs.load }} kN/m²
        <input v-model.number="inputs.load" type="range" min="1" max="8" step="0.25">
      </label>
      <label>Section J/G · {{ inputs.depth }}/{{ inputs.depth * 4 / 3 }} mm
        <input v-model.number="inputs.depth" type="range" min="150" max="300" step="15">
      </label>
    </div>
    <div class="stats" role="status">
      <template v-if="status">{{ status }}</template>
      <template v-else-if="result">
        {{ result.members.filter(m => !m.pass).length }} of {{ result.members.length }} fail ·
        {{ result.rows }} checks in {{ result.ms.toFixed(2) }} ms
        <strong v-if="result.ms > 0">
          {{ Math.round(1000 * result.rows / result.ms).toLocaleString() }} checks/s
        </strong>
      </template>
    </div>
    <template v-if="result && selected && critical">
      <div class="plan" :style="{ '--bay': inputs.span * 22 + 'px' }">
        <button v-for="m in result.members" :key="m.id" type="button"
                :class="[band(m), m.id.startsWith('G') ? 'steel' : 'wood']"
                :aria-pressed="selection === m.id" @click="selection = m.id"
                :aria-label="m.id + ' ' + percent(m.utilisation) + (m.pass ? ' pass' : ' fail')">
          <span>{{ m.id }}{{ m.pass ? '' : '!' }}</span>
        </button>
      </div>
      <div class="legend">
        <b>Utilisation</b>
        <span class="low">≤ 80%</span>
        <span class="near">&gt; 80 to 100%</span>
        <span class="high">&gt; 100% !</span>
      </div>
      <div class="summary" aria-live="polite">
        <strong>{{ selected.id }} · {{ selection.startsWith('G') ? 'Steel girder' : 'C24 joist' }}</strong>
        · {{ percent(selected.utilisation) }} · {{ selected.pass ? 'Pass' : 'Fail' }}
        <div>
          Governing check · {{ critical.name }} · {{ critical.clause }} · station {{ critical.station }}
        </div>
      </div>
      <details>
        <summary>All {{ selected.checks.length }} checks for {{ selection }}</summary>
        <div class="row" v-for="(row, i) in selected.checks" :key="i">
          <span>{{ row.name }} · {{ row.clause }}<br>Station {{ row.station }}</span>
          <strong>{{ percent(row.utilisation) }}<br>{{ row.pass ? 'Pass' : 'Fail' }}</strong>
        </div>
      </details>
    </template>
  </section>
</template>

<style scoped>
.floor {
  padding: 14px;
  border: 1px solid var(--vp-c-divider);
  border-radius: 12px;
  background: var(--vp-c-bg-soft);
  font-size: 14px;
  line-height: 1.6;
}
.controls { display: grid; grid-template-columns: repeat(auto-fit, minmax(165px, 1fr)); gap: 8px; }
label { font-weight: 600; }
input { display: block; width: 100%; height: 24px; accent-color: var(--vp-c-brand-1); }
.stats, .legend, .row { display: flex; flex-wrap: wrap; align-items: center; gap: 4px 12px; }
.stats, .row { justify-content: space-between; padding: 8px 0; }
.stats strong { color: var(--vp-c-brand-1); }
.plan {
  display: grid;
  grid-template-columns: repeat(11, minmax(0, 1fr));
  grid-template-rows: 30px var(--bay) 30px var(--bay) 30px;
  row-gap: 3px;
}
.low { --ink: #14665e; }
.near { --ink: #905000; }
.high { --ink: #b32646; }
button {
  display: grid;
  place-items: center;
  font-size: 12px;
  font-weight: 600;
  color: white;
  border-radius: 4px;
  background: var(--ink);
}
.steel { grid-column: 1 / -1; }
.wood { width: min(88%, 32px); justify-self: center; }
.wood span { writing-mode: vertical-rl; }
button:hover, button[aria-pressed=true], button:focus-visible {
  outline: 2px solid var(--vp-c-text-1);
  outline-offset: 1px;
}
button:focus-visible { outline-style: dashed; }
.legend { padding: 12px 0; font-size: 13px; }
.legend span::before {
  content: '';
  display: inline-block;
  width: 10px;
  height: 10px;
  margin-right: 5px;
  background: var(--ink);
  border: 1px solid #ffffff80;
}
.summary { padding: 10px; background: var(--vp-c-bg); border-radius: 6px; }
summary { cursor: pointer; padding-top: 10px; color: var(--vp-c-brand-1); }
.row { border-bottom: 1px solid var(--vp-c-divider); }
.row strong { text-align: right; }
</style>
