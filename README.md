# aich-codecheck

Compute Eurocode utilisation ratios and governing clauses for structural members in Python or WebAssembly.

[![CI](https://github.com/aich-live/aich-codecheck/actions/workflows/ci.yml/badge.svg)][ci]
[![PyPI](https://img.shields.io/pypi/v/aich-codecheck)](https://pypi.org/project/aich-codecheck/)
[![License](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue)][license]

[ci]: https://github.com/aich-live/aich-codecheck/actions/workflows/ci.yml
[license]: https://github.com/aich-live/aich-codecheck/blob/main/LICENSE-MIT

[![Timber and steel floor with the governing Eurocode check of one joist](https://raw.githubusercontent.com/aich-live/aich-codecheck/main/docs/demo.webp)](https://codecheck.aich.live)

**[Live demo](https://codecheck.aich.live)** · [Guide](https://codecheck.aich.live/guide) · [Examples](https://codecheck.aich.live/examples) · [API](https://codecheck.aich.live/api) · [Validation](https://codecheck.aich.live/validation)

**Speed:** 2,114 member checks in 4.0 ms on one WebAssembly thread. [Conditions and more figures](#performance)

## What it does

- Check steel section resistance and stability under EN 1993-1-1:2005 §§6.2–6.3.
- Check reinforced concrete beams, columns, slabs and pads under EN 1992-1-1:2004 §§5.8, 6.1–6.4.
- Check masonry walls, also under wind, under EN 1996-1-1 and concrete walls and strip footings under EN 1992-1-1.
- Check timber strength and stability under EN 1995-1-1:2004 §§6.1–6.3.
- Evaluate concurrent actions at each station in N, mm, N mm and MPa. Return the worst ratio.

## Why use it

<!-- #region why -->
- **Find the governing station.** Each report identifies the check with the highest utilisation
  and gives its clause, station and intermediate values.
- **Keep forces together.** Supply shear, bending and axial force at each station so a support
  shear and a midspan moment stay in separate load states.
- **Use the same input across materials.** Steel, timber and concrete members share the same
  force units, station format and pass threshold.
- **Reuse a calculation in the browser.** Python and WebAssembly call the same Rust core and
  return the same JSON format.

The library checks supplied actions. It does not solve the structure.
<!-- #endregion why -->

## Performance

<!-- #region performance -->
One WebAssembly thread on Intel Xeon Platinum 8255C at 2.50 GHz (Linux x64), Node.js v22.23.3. The floor has 22 timber joists
and three steel girders at a joist span of 5 m, a load of 5 kN/m² and a joist depth of 225 mm.

| Default floor | Median ms | Median checks/s | Worked examples matched |
| --- | ---: | ---: | ---: |
| 2,114 check rows | 4.04 | 523,512 | 3 of 3 |

Each check is one report row at one station. Timing includes action calculations, JSON conversion
and member checks. It excludes module loading and drawing. Medians cover one minute after one warm-up.
The steel, timber and concrete examples must match the reference utilisation within 1e-10.
<!-- #endregion performance -->

## Install

<!-- #region install -->
Use `python -m pip install aich-codecheck` with Python 3.9+ on Linux, macOS or Windows.

For WebAssembly, download the `.tgz` from the
[latest GitHub release](https://github.com/aich-live/aich-codecheck/releases/latest)
and run `npm install ./aich-codecheck-<version>.tgz` with the downloaded filename.
<!-- #endregion install -->

## Quick start

<!-- #region quick -->
Check a 100 × 300 mm C24 beam under a 12 kN m major-axis moment.

```python
import json
from aich_codecheck import check

member = dict(code="timber", b=100, h=300, ly=3000, lz=1500, effective_lt=1500,
              grade="C24", service=1, duration="Medium")
model = dict(member=member, actions=[dict(my=12_000_000)])
report = json.loads(check(json.dumps(model)))
print(round(report["utilisation"], 6), report["pass"])
```

```plaintext
0.541667 True
```
<!-- #endregion quick -->

## API

<!-- #region api -->
### init

```
init(options?): Promise<InitOutput>
```

| Parameter | Unit | Meaning |
|---|---|---|
| options.module_or_path | — | Async InitInput or promise of URL, request, response, bytes or module |

Import the default export as `init`. In browsers, serve `check_bg.wasm` beside `check.js`
and call `await init()` once. The promise resolves to the raw exports or rejects on load or compile errors.

### initSync

```
initSync(options): InitOutput
```

| Parameter | Unit | Meaning |
|---|---|---|
| options.module | — | SyncInitInput containing bytes or a compiled WebAssembly.Module |

Returns the raw exports. Invalid modules throw synchronously.

### Check a member in Python or JavaScript

```
aich_codecheck.check(input: str) -> str
check(input: string): string
```

| Parameter | Unit | Meaning |
|---|---|---|
| input | — | JSON string with one member, a nonempty actions array and optional annex |
| member.code | — | steel, concrete, timber, slab, pad, masonry, wall or footing |
| actions[].n | N | Axial force, compression positive |
| actions[].vy, vz | N | Shears along the local axes |
| actions[].my, mz, t | N mm | Bending moments and torque |
| actions[].slab, pad | mixed | Nested SlabLoad or PadLoad |
| actions[].masonry, wall, footing | mixed | Required nested actions for the matching code |
| annex | — | Partial factors and national parameters overriding recommended defaults |

Omitted top-level forces are zero. Supply nested wall and footing loads explicitly.
Keep actions concurrent and stations in order.
Include the design maxima needed for stability. Only closed steel sections accept torsion.

The result is a JSON report. Each row in `checks` gives a zero-based station, name, clause,
intermediate values, utilisation and pass flag. Ratios up to 1 pass. Material and curvature
rows have zero demand. The report's `governing` indexes the last row tied for maximum utilisation.
A positive demand without residual resistance gives the largest finite double.
Invalid JSON and unsupported models raise Python ValueError or throw a JavaScript string.

### Check typed Rust input

```
aich_codecheck::check(input: &Input) -> Result<Report, String>
```

| Parameter | Unit | Meaning |
|---|---|---|
| input | N, mm, MPa | Input with Member, `Vec<Action>` and Annex |

Returns a Report containing Check rows or a validation error message.

| Task | Model types |
|---|---|
| Steel | Steel, Shape, Quality, Method, Lateral, Critical, Load |
| Concrete | Concrete, Column, Links, Span |
| Plates | Material, Strip, Slab, Position, SlabLoad, Pad, PadLoad, Stability |
| Walls and foundations | Masonry, MasonryLoad, Under, Wall, WallLoad, Footing, FootingLoad |
| Masonry under wind | Wind, InPlane, Service, Facing, Top, Base |
| Timber | Timber, Grade, Duration, Deflection |

See [walls and strip footings](https://github.com/aich-live/aich-codecheck/blob/main/docs/walls.md),
[masonry under wind](https://github.com/aich-live/aich-codecheck/blob/main/docs/masonry-wind.md),
[plate loads](https://github.com/aich-live/aich-codecheck/blob/main/docs/plates.md)
and [member inputs](https://github.com/aich-live/aich-codecheck/blob/main/docs/member-inputs.md).

### Check JSON in Rust

```
aich_codecheck::json(input: &str) -> Result<String, String>
```

| Parameter | Unit | Meaning |
|---|---|---|
| input | N, mm, MPa | Serialized Input |

Returns the serialized Report or an error message. The CLI reads the same JSON on stdin.
An optional annex file argument replaces the inline annex.
<!-- #endregion api -->

## Worked examples

<!-- #region worked -->
### Steel tie in Node.js

With no holes, EN 1993-1-1 §6.2.3 gives 4,000 mm² × 235 MPa / 1 = 940 kN.
A tensile force of 470 kN uses half that resistance.

```js
import { readFileSync } from "node:fs";
import init, { check } from "aich-codecheck";

const binary = new URL("check_bg.wasm", import.meta.resolve("aich-codecheck"));
await init({ module_or_path: readFileSync(binary) });
const member = {
  code: "steel", shape: { I: { flange: 9, web: 33 } },
  area: 4000, iy: 40000000, iz: 4000000, wy: 400000, wz: 80000,
  avy: 2000, avz: 1500, fy: 235, lengths: [3000, 3000], alpha: [0.21, 0.34],
  lateral: "Restrained", method: { B: { cmy: 1, cmz: 1, cmlt: 1 } }
};
const input = JSON.stringify({ member, actions: [{ n: -470000 }] });
console.log(JSON.parse(check(input)).utilisation);
```

```text
0.5
```

### Timber bending

For the quick start, EN 1995-1-1 §§2.4.1 and 6.1.6 give 24 × 0.8 / 1.3 = 14.769 MPa.
The section modulus is 100 × 300² / 6 = 1,500,000 mm³.
The stress is 8 MPa and utilisation is 0.541667.
See both [hand calculations](https://github.com/aich-live/aich-codecheck/tree/main/docs/examples).
<!-- #endregion worked -->

## Validation

<!-- #region validation -->
[Release tests](https://github.com/aich-live/aich-codecheck/tree/main/tests) pin complete report hashes.
Both adapters compare thirteen reports byte for byte with the native executable and test invalid input.
The reference grid covers 25,368 scalar comparisons at a scaled tolerance of 1e-8.
Load sweeps hold axial force fixed because compression can increase concrete bending resistance.
See [independent checks](https://github.com/aich-live/aich-codecheck/blob/main/docs/adjudication.md)
and [numerical validation](https://github.com/aich-live/aich-codecheck/blob/main/docs/validation.md).
<!-- #endregion validation -->

## Limits

<!-- #region limits -->
A qualified engineer must verify the adopted edition, annex, actions, effective lengths and detailing.
The library checks supplied actions. It does not solve the structure or combine independent extrema.
Class 4 circular hollow sections refuse shear or torque. Check plate shear buckling separately.
<!-- #endregion limits -->

<!-- #region sources -->
See the [calculation references](https://github.com/aich-live/aich-codecheck/blob/main/CHANGELOG.md)
for the individual methods and their applicability.
<!-- #endregion sources -->

## Determinism and platforms

Python and WebAssembly use the same Rust core. CI runs release tests with one and eight threads
on Linux x64 and Arm64, macOS and Windows.

## Development

Install stable Rust with rustfmt, Clippy and the wasm32-unknown-unknown target, Python with venv,
and Node.js 22+. Run `bash tools/verify.sh` to build, test and execute the README examples.
Use `npm ci` then `npm run site:dev` or `npm run site:build` with wasm-bindgen-cli 0.2.105 on PATH.
Run `cargo run --release < docs/examples/steel.json` for the native report.

## License

MIT OR Apache-2.0, at your option. Copyright 2026 aich-live contributors.
The Rust implementation and bindings reference Eurocode methods. Standards remain with their publishers.
