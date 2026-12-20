# aich-codecheck

Structural member design checks with clause references, deterministic across platforms.

Licensed under either of Apache License 2.0 or MIT license at your option.

Results support but do not replace a qualified engineer's design. Verify the adopted edition,
national annex, actions, effective lengths, detailing and applicability of each method.
The checks use first-generation EN 1993-1-1, EN 1992-1-1 and EN 1995-1-1 clause numbering.

## Interface

Use N, mm, N mm and MPa throughout. Supply one member and a nonempty list of concurrent action
sets in station order. Positive n means compression. For [slabs and pads](docs/plates.md), supply
a nested slab or pad object at each station. For other members omitted actions are zero.
Each of those records accepts
n, vy, vz, my, mz and t. Only closed steel sections accept torsion.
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
Invalid models return errors. A positive demand with no residual resistance uses the largest
finite double as a failing ratio.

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
For class 4 I/H and RHS supply `"plates":{"tf":10,"tw":5}` in mm. Use sharp-corner gross
properties consistent with the plate ratios. EN 1993-1-5 (4.2–4.3) uses uniform compression
on all plates as a conservative envelope. Removed strips lie at free edges or internal plate centres.
Compression uses effective area. Tension uses gross area subject to net fracture.
Bending uses effective moduli. Elastic critical loads use gross stiffness.
Check shear buckling and plate interaction separately.

For class 4 CHS (D/t > 90 × 235/fy), use gross circular properties consistent with the outside
diameter ratio dt. The area, inertias and moduli are checked for consistency within 1%.
The shell row checks unstiffened cylinders with BC1 or BC2 ends under axial force and bending.
EN 1993-1-6:2007 §8.5 and Annex D.1.2 (D.2–D.16) give the meridional curve. The calculation
uses the lower bound Cx = 0.60 for all lengths, mean r/t = (dt − 1)/2 and γM1 = max(1.1, m1).
Select member field `quality` using the fabrication tolerance limits in §8.4. Table D.2 gives Q.
Amendment A1:2017 revised Annex D. This implementation follows the cited 2007 text.
The [SOL ALPHA example](https://sol-alpha.com/en/solved-problems/cylinder-ec3c) checks the curve
at Cx = 1 for a medium-length shell. The member check retains the lower envelope Cx = 0.60.

| quality | Q |
|---|---:|
| A | 40 |
| B | 25 |
| C (default) | 16 |

The shell demand adds absolute bending stresses to signed axial stress and floors the sum at zero.
For member interaction, scale compression area and elastic moduli by χw × min(m0, m1)/γM1.
This bounds the design strength by the shell resistance before the member reduction.
Member slenderness uses χw A fy before partial factors.
Euler stiffness and tensile area remain gross. Pressure and local loads remain outside scope.
Class 4 CHS with nonzero vy, vz or t require separate shear buckling verification
under EN 1993-1-6 D.1.4. The check refuses the entire action set, including combined loads,
even when a torsion modulus is supplied.

For class 1/2 provide plastic moduli and capped web fraction, for example
`"plastic":{"wy":460000,"wz":110000,"a":0.4}` for I/H. RHS also requires `af`, the capped flange
fraction from (6.40). For CHS use equal moduli and omit fractions. CHS uses a linear axial
reduction with resultant bending. Member stability remains elastic. Plastic checks require
shear utilisation at most 0.5 and zero torque. For elastic RHS or class 1–3 CHS supply the torsion
modulus `wt` in mm³ for free uniform torsion. Use twice the median enclosed area times the
minimum wall thickness in the thin-wall approximation. Torque reduces shear resistance under (6.28).
For the elastic stress check supply shear areas consistent with peak wall stress.
The check combines normal stress with the sum of shear stress magnitudes. Restrained warping is excluded.

The bending row reports the larger axis ratio. The combined row includes both axes.
The default section check uses elastic linear interaction. High shear reduces the entire section
conservatively. A positive demand with exhausted residual resistance reports the largest
finite floating-point ratio. Supply design moment factors cmy, cmz, cmlt under method A or B for the elastic
interaction equations. Use A for circular sections. Select Restrained for full lateral restraint.
For elastic RHS and doubly symmetric solid bars verified as not susceptible to torsional
deformation, use `"method":{"B1":{"cmy":1,"cmz":1}}` for Table B.1.
Keep the actual lateral model. Use `"shape":"Solid"` for solid bars with elastic section
properties (reported as class 3 for design), B1 and no torsion.
For General or Rolled supply alpha and critical, for example
`{"General":{"alpha":0.34,"critical":{"Input":120000000}}}`.
Computed accepts length, lateral and warping factors k and kw, torsion constant it, warping
constant iw and mandatory `load`. Both k and kw default to 1. Use the full unbraced length.
Member lengths for flexural interaction are separate effective lengths in mm. Use the full
pin-ended span unless restraint or sway analysis establishes other values.

| Computed.load | C1 | Application |
|---|---:|---|
| `"UniformMoment"` | 1 | End moments only |
| `{"C1":{"factor":1.2,"c2":0.45,"zg":100}}` | 1 to 2.57 | Supply verified coefficients |
| `{"Distributed":0}` | 1.127 | Uniform transverse load |
| `{"Midpoint":0}` | 1.348 | Central point load |
| `{"Stations":{"c2":0.454,"zg":100}}` | 1 | Five stations at 0, ¼, ½, ¾ and 1 span |

Supply the signed load height in mm relative to the shear centre as `zg` or the number in
Distributed or Midpoint. Positive values destabilise. For C1 and Stations supply the applicable
C2 explicitly. Use a positive C2 for nonzero heights. The critical moment includes C2 × zg.
Quarter-point moments alone cannot distinguish a UDL from two equal loads at third points.
Stations therefore takes no moment-gradient benefit. Use Distributed or Midpoint for known diagrams.

The C1 bound uses [SCI SN003b Table 3.1](https://steelconstruction.info/upload/Wiki-Files/0/0f/SN003b.pdf#page=5).
C1 above unity, nonzero heights, Stations, Distributed and Midpoint require fork supports (k = kw = 1).
Distributed and Midpoint use SN003a Table 3.2. The elastic critical moment assumes double symmetry,
E = 210000 and G = 81000.
For General on doubly symmetric I sections under major-axis bending, a free-to-warp
cantilever or equivalent overhang can instead use k = 2, kw = 1 and
`"load":{"FreeEnd":{"hs":200,"factor":2.1,"c2":0.8,"zg":100}}`.
Here hs is the flange centroid spacing in mm. Replace the illustrative C1 (factor) and C2
with verified coefficients for the restraint, load diagram, height and torsional parameter
(0.1 ≤ K ≤ 2.5). Positive zg destabilises. This model excludes backspan stiffness
and fixed warping. FreeEnd rejects explicit `backspan` and `adjacent_span_restraint` inputs.
Omitting these fields is only appropriate when adjacent-span restraint can be excluded.
See [validation sources](CHANGELOG.md).
The rolled method uses the unmodified reduction without a moment-gradient bonus.

From version 0.1.1, Method A stops at the Euler load and Method B omits interaction rows
when gross buckling overload makes the cross factor non-positive. The flexural row reports
N divided by the smaller design buckling resistance. If an annex override puts that resistance
above the Euler load, Method A also reports the critical load ratio.
At exact Euler load this ratio rounds up one floating-point step to flag failure.

### Concrete

Use b, h, effective depth d, fck up to 50 and fyk. Bars are [width coordinate, depth coordinate,
area] relative to the centroid. Positive my compresses the positive depth face.
Beam bending permits unequal bar areas and positions. Positive mz compresses the positive
width face. Use both symmetries for columns and pure axial loading. Supply d for the active
tension face and use separate inputs where reverse loading changes that depth. Beam minimum
steel and shear use the depth face opposite compression. Check transverse detailing independently.
For uniaxial bending under axial compression without column inputs, the solver integrates the
parabola–rectangle diagram, including the 2‰ strain pivot in full compression. It integrates
constant-stress layers by polygon clipping and subtracts the local concrete stress at each bar.
Other bending cases retain the rectangular block. The solver balances axial force
and moment direction by nested bisection. At a discrete bar crossing the limiting moments can
straddle the requested direction. Version 0.1.1 uses the smaller of their magnitudes. The
reported moments and depth describe that limiting state, so its direction can differ slightly
from the demand. A missing positive resistance along the load direction counts as failure.
Concrete is non-prestressed with αcw = 1. Shear acts along depth only. Assume anchored tension
steel. Omit links for concrete resistance
or give vertical area_per_mm and strut cotangent cot. Check detailing independently.

Column inputs are lengths in y,z order, effective creep ratio creep, signed end moment ratio rm
and secondary effective depth dz. Supply creep (φef) explicitly. Zero means no effective creep.
Optional `column.factor_a` in (0,1] sets A in (5.13N) only. For example, 0.7 uses the
simplified value when effective creep for the limit is unknown. Curvature still uses creep.
Supply first-order moments without geometric imperfections. For an isolated braced column,
EN 1992-1-1 §5.2(5)–(7) gives θi = αh/200 with αm = 1. Optional physical height `height` in mm
sets αh = clamp(2/√(height/1000), 2/3, 1). Omission uses αh = 1.
Check the adverse imperfection Nθi·l0/2 in each plane separately (§5.8.9(2)).
The reported rows belong to the trial with higher strain utilisation. Only that trial's
imperfect plane has nonzero ei and uses M02 = max(|M| + N ei, N max(h/30, 20 mm))
with the dimension in the bending plane. The other plane retains M02 = |M|.
Both use M01 = rm M02. The [moment envelope](docs/investigation-high-n.md)
includes nominal curvature (§5.8.8). An inclined partial block uses 0.9 η fcd (§3.1.7(3))
for the block and displaced concrete. Full and face-parallel blocks retain η fcd.
For columns at or above squash load, the axial row gives N/nr and the governing
`axial limit` row uses the maximum finite float for unbounded fixed-N bending utilisation.
Optional span uses length, system factor k, required tensile and compression areas and service
steel stress. Apply any additional partition or long-span restrictions separately.

### Timber

Use b ≤ h, effective lengths ly, lz, effective_lt, service 1–3 and duration Permanent, Long,
Medium, Short or Instant. Supported grades are C16, C24, C30, GL24h, GL28h and GL32h.
[Material data](src/timber.rs) use EN 338:2016 for solid timber and EN 14080:2013 for glulam.
Shear uses the resultant of the two orthogonal stresses. Size and system factors are unity.
Optional deflection takes nonnegative instantaneous permanent and variable displacements,
quasi-permanent factor psi2 and the permitted final displacement limit.

## Verification

See [independent adjudication](docs/adjudication.md) and [numerical validation](docs/validation.md)
for coverage, worked results and exclusions.
Run `bash tools/verify.sh` with the binding tools installed. The release tests pin FNV-1a hashes
of complete JSON reports. Both adapters compare their output with the native executable.
Load sweeps hold axial force fixed because compression can increase concrete bending resistance.
