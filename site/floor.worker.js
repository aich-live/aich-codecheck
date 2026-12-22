// Initialise once and keep report generation off the main thread.
// Only the calculation and JSON conversions enter the displayed time.
import init, { check } from '../wasm/pkg/check.js'
import binary from '../wasm/pkg/check_bg.wasm?url'
import steel from '../docs/examples/steel.json'
import timber from '../docs/examples/timber.json'
import { floor } from './floor.mjs'

let ready
self.onmessage = async ({ data }) => {
  try {
    ready ??= init({ module_or_path: binary })
    await ready
    self.postMessage(floor(data, steel.member, timber.member, check))
  } catch (error) {
    self.postMessage({ error: String(error) })
  }
}
