# aich-codecheck

Structural member design checks with clause references, deterministic across platforms.

Licensed under either of Apache License 2.0 or MIT license at your option.

Results support but do not replace a qualified engineer's design. Verify the adopted edition,
national annex, actions, effective lengths, detailing and applicability of each method.
The checks use first-generation EN 1993-1-1, EN 1992-1-1 and EN 1995-1-1 clause numbering.

## Interface

Use N, mm, N mm and MPa throughout. Supply one member and a nonempty list of concurrent action
sets in station order. Positive n means compression. Omitted actions are zero. Each record accepts
n, vy, vz, my, mz and t. Nonzero torsion requires separate verification and returns an error.
The envelope does not combine independent extrema. Include member design maxima for stability.

```sh
cargo run --release < docs/examples/steel.json
cargo run --release -- docs/examples/annex.json < docs/examples/concrete.json
```

An optional JSON object named `annex` overrides individual recommended parameters.
A separate file replaces that object. See [defaults](src/lib.rs) and [sample](docs/examples/annex.json).
Steel m0, m1 and m2 are partial factors. beta_lt and lambda_lt0 control the rolled curve.
Concrete uses gamma_c, gamma_s, alpha_cc, cot_max and crdc (numerator before division by gamma_c).
Timber uses solid and glulam partial factors and the shear width multiplier kcr.

The report has utilisation, pass, governing and checks. Governing indexes the last tied maximum
in checks. Each row includes a zero-based station, clause, name, values and pass at utilisation ≤ 1.
Material and curvature rows record intermediate values with zero demand.
Invalid models and equilibrium failures return errors.

- Rust callers can use `aich_codecheck::check(&input)` or `aich_codecheck::json(text)`.
- In an active virtual environment run `maturin develop --release -m python/Cargo.toml`.
  Call `aich_codecheck.check(text)` after importing the module.
- Install the wasm32-unknown-unknown target and wasm-bindgen-cli 0.2.105.
  Run `npm --prefix wasm run build`. Serve the generated module and adjacent binary together.

```js
import init, {check} from "./wasm/pkg/check.js";
await init();
const report = JSON.parse(check(JSON.stringify(input)));
```

## Design inputs and limits

Start with the [worked files](docs/examples/README.md). The field definitions are public Rust types.

### Steel

Supply gross area, inertias iy and iz, elastic moduli wy and wz, shear areas avy and avz,
yield stress fy, effective lengths and curve imperfections alpha in y,z order.
Optional net is [net area, ultimate stress] for tensile fracture.
Use I for I/H, Rhs for rectangular or square hollow sections and Chs with dt for diameter/thickness.
Flange and web inputs are clear flat width/thickness ratios. Flanges use compression limits.
Webs use bending limits for pure major bending and conservative compression limits otherwise.
Class 4 requires an external effective section calculation. Check shear buckling separately.

Section resistance uses elastic linear interaction. High shear reduces the entire section
conservatively. Supply design moment factors cmy, cmz, cmlt under method A or B for the elastic
interaction equations. Use A for circular sections. Select Restrained for full lateral restraint.
For General or Rolled supply alpha and critical, for example
`{"General":{"alpha":0.34,"critical":{"Input":120000000}}}`.
Computed accepts length, lateral and warping factors k and kw, torsion constant it, warping
constant iw and load. Use UniformMoment or {"Distributed":0} or {"Midpoint":0}.
The number is the signed load height, positive for destabilising loading. Transverse cases
assume fork supports. The elastic critical moment assumes double symmetry, E = 210000 and G = 81000.
The rolled method uses the unmodified reduction without a moment-gradient bonus.

### Concrete

Use b, h, effective depth d, fck up to 50 and fyk. Bars are [width coordinate, depth coordinate,
area] relative to the centroid. Positive my compresses the positive depth face.
Use width symmetry and, for axial force, reverse or biaxial bending and columns, depth symmetry.
The solver clips the compression block, subtracts concrete at embedded bars and balances axial force
and moment direction by nested bisection. Discrete bar crossings can prevent equilibrium.
Shear acts along depth only. Assume anchored tension steel. Omit links for concrete resistance
or give vertical area_per_mm and strut cotangent cot. Check detailing independently.

Column inputs are lengths in y,z order, effective creep ratio creep, signed end moment ratio rm
and secondary effective depth dz. Include imperfections in first-order actions. Nominal curvature
uses a sinusoidal approximation and minimum eccentricity on both axes.
Optional span uses length, system factor k, required tensile and compression areas and service
steel stress. Apply any additional partition or long-span restrictions separately.

### Timber

Use b ≤ h, effective lengths ly, lz, effective_lt, service 1–3 and duration Permanent, Long,
Medium, Short or Instant. Supported grades are C16, C24, C30, GL24h, GL28h and GL32h.
Strengths and stiffness are in [material data](src/timber.rs). Size and system factors are unity.
Optional deflection takes nonnegative instantaneous permanent and variable displacements,
quasi-permanent factor psi2 and the permitted final displacement limit.

## Verification

Run `bash tools/verify.sh` with the binding tools installed. The release tests pin FNV-1a hashes
of complete JSON reports. Both adapters compare their output with the native executable.
Load sweeps hold axial force fixed because compression can increase concrete bending resistance.
