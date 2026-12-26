# Walls and continuous strip footings

Use the first-generation Eurocodes and the [standard report](../README.md#api).
Supply N, mm, MPa and mm². Positive n means compression. For each action use the nested object
matching member.code, including explicit zeroes. A missing value or unsupported case produces
a "not assessed" error with the reason. A valid check over unity gives a failed row.
No load combinations, effective heights, restraint classifications or soil strengths are inferred.
Verify adopted national parameters and applicability before using any result.

## Single-leaf masonry

[Example](examples/masonry.json) for EN 1996-1-1. Use a solid rectangular wall segment with
full bedding, filled perpendicular joints, no longitudinal joint, net thickness t and length
along the wall. Supply effective height hef, elastic modulus, unit group 1–4, normalised unit
strength fb, material divisors gamma_m for compression and gamma_v for shear, and initial
shear strength fvk0, with fvk0_above for the joints above the base where it differs. A friction coefficient
below 0.4 goes in friction and friction_above. Use characteristic values before division.

Supply either fk or mortar with general-purpose strength fm and the coefficient k for the unit
material, group and annex. Equation 3.2 uses k fb^0.7 fm^0.3. The formula follows the conservative
[application ranges in this study][limits] and the [worked UK example][vertical].
A stated bending strength fxk1 is refused, because the checks hold a wall by its weight alone.

| Unit group | Maximum fb | Maximum fm |
|---|---:|---:|
| 1 | 75 | min(20, 2 fb) |
| 2 | 35 | min(20, fb) |
| 3, 4 | 15 | min(20, fb) |

Check k against the applicable annex. These bounds restrict this implementation.
Supply independently established fk for other combinations. The bedding and shear assumptions
still apply. No small-area adjustment is implemented, so area must be at least 100000 mm².

- Enter n and e arrays in top, middle, bottom order for the whole segment. Include the beam
  contribution in distributed loads as applicable. Supply total adverse eccentricities including
  imperfection, lateral moments and any required mid-height creep. Use absolute e with a floor
  of 0.05t. At each end the capacity is (1 − 2e/t) times area times fk/gamma_m.
  Mid-height also multiplies by exp(−u²/2), with u = (λ − 0.063)/(0.73 − 1.17e/t)
  and λ = (hef/t) √(fk/modulus). Require hef/t ≤ 27, e below t/2 and λ ≥ 0.063.
  The last restriction avoids the increasing branch of Annex G below its peak.
- Set beam to zero where no bearing exists. Otherwise include member.bearing, for example
  `{"width":240,"a1":500,"hc":3800,"lefm":1840}`. Use a centred full-thickness bearing,
  nearest end clearance a1, bearing height hc and effective spread length lefm at mid-height
  from Figure 6.2. Check interruptions and overlapping spreads separately. The area ratio
  width/lefm must be at most 0.45. Only group 1 receives the bounded enhancement in Eq. 6.11.
  See the vertical design guide (reference 1). A lefm beyond the 60° spread to mid-height is refused.
  With a beam also supply `under`, the force n and eccentricity e at mid-height within lefm.
  Include the beam and every load above that strip. The whole wall can pass while this strip fails.
- Supply `wind` for a piece that carries wind along or across it. It adds rows for overturning,
  in-plane shear and the facing wall. The compressed length follows from the forces.
  Without `wind` there is no shear check. See [masonry under wind](masonry-wind.md) for inputs, rules, sources and what is not covered.
- No panel flexure, cavity ties, openings, recesses or local splitting checks are included.

## Braced concrete walls

Use a 1000 mm strip of thickness t and out-of-plane effective length l0. Supply n per strip and
eccentricity e in mm. The two designs use different imperfection conventions.

- [Plain or lightly reinforced](examples/plain-wall.json) ignores steel. Supply the design strength
  fcd_pl = αcc,pl fck/γC, where the recommended αcc,pl is 0.8 rather than the reinforced value, and
  the total first-order e including an imperfection of l0/400. Cast walls below 120 mm are outside
  the scope of §12.9.1.
  EC2 §12.6.5 (reference 3) uses λ = √12 l0/t ≤ 86. With x = 1 − 2|e|/t, resistance is
  1000 t fcd_pl min(x, 1.14x − 0.02 l0/t). A nonpositive factor is outside scope.
- [Reinforced](examples/wall.json) takes the larger first-order end eccentricity before
  imperfection, signed end moment ratio rm, effective creep, cylinder strength fck (12–50),
  yield strength fyk and effective depth d to the opposite layer. Enter total vertical and
  horizontal areas per metre distributed equally between faces. Section 9.6 (reference 4) checks
  vertical between 0.002 and 0.04 times gross area outside laps and horizontal at least
  max(0.25 vertical, 0.001 gross area). Verify face distribution and national rules separately.
  The existing [column method](member-inputs.md) adds l0/400 imperfection, uses the annex
  concrete and steel factors, and activates nominal curvature beyond the slenderness threshold.
  The strip uses the same end moments M02 = n|e| + n l0/400 and M01 = rm n|e| + n l0/400.
  With rm below 0 the far end is checked for |rm| n|e| + n l0/400 + 0.5 M2, as for columns.
  See the [worked wall](examples/README.md#slender-wall-in-double-curvature-double-curvaturejson).
  Set rm to 1 for moments from soil, wind or other transverse load, and include their mid-height
  moment in e. The slenderness limit uses the ratio 1 where the imperfection or the 20 mm minimum
  governs.
  Where bending rather than compression governs, also check each tension face against the slab
  minimum of §9.2.1.1. The steel row covers only the wall limits of §9.6.
  The curvature row records the threshold with zero demand. The section check uses the
  resulting moment and axial load in one plane with two symmetric layers.

Check bracing, transverse ties, spacing, fire, laps, anchorage, lateral shear and in-plane
stability separately. Do not apply the isolated strip to cantilevers or coupled wall systems.

## Strip footings

Use a centred wall of thickness wall on a rigid base of width B (width). Supply resultant n
per metre including weights and signed base eccentricity e including horizontal load effects.
Supply allowable pressure on the same load basis. Full contact requires |e| ≤ B/6.
As in [pad bearing](plates.md#pads), compare both peak linear pressure and effective pressure
n/[1000(B − 2|e|)] against allowable. Integrate pressure from the highly loaded toe
to the wall face for moment, treating the whole resultant as wall load.

- [Reinforced](examples/footing.json) uses the plate section and bottom strip x.
  Check transverse flexure, steel limits and shear at d from the wall face. No span or top
  steel inputs are accepted. Zero remaining overhang gives zero shear at d.
- [Plain](examples/plain-footing.json) takes depth h, design tensile strength fctd_pl,
  design shear strength fcvd and effective shear area acc for the face section.
  An fcvd above fctd_pl is refused. Use independently verified values appropriate to the action. Repeat requests if they change.
  Check elastic extreme fibre tension against fctd_pl, face shear (reference 3) 1.5 V/acc against
  fcvd and §12.9.3 projection (reference 5) against 0.85 h √(fctd_pl/(3 qmax)).
  Using peak pressure across the projection is conservative for eccentric loading.

Verify settlement, sliding, overall equilibrium, longitudinal effects, local concentrated loads,
partial contact and soil resistance separately. No favourable weight relief is deducted.

## Validation plan

Run `bash tools/verify-baseline.sh` with the baseline commit available and an absolute shared
CARGO_TARGET_DIR. It builds the 0.6.2 CLI, runs the release gate and compares nine example
reports, column stations and reinforced walls byte for byte. Masonry rows without wind are compared on
1,209 walls, because 0.6.2 takes the shear force in fields that no longer exist. Columns and reinforced walls
with rm below 0 may differ from 0.6.2. See [column inputs](member-inputs.md).
Both bindings compare every example with the native CLI.
These are planned checks, with no execution results recorded here.

[Worked tests](../tests/walls.rs) compare published components in isolation. Other inputs
are illustrative. Tolerances allow for published rounding.

| Case | Published target | Absolute allowance |
|---|---|---|
| [Structville masonry][vertical] | fk 2.182 MPa, middle 88.786 kN | 0.001 MPa, 0.1 kN |
| [Ytong beam][beam] | 35.53 kN using full precision β | 0.005 kN |
| [Porotherm wall][porotherm] | fk 3.7 MPa only | 0.05 MPa |
| Strip under a beam | whole wall 0.918, strip 1.361 | 0.001 |
| [Facade strip][facade] | λ 50.5, imperfection 8.75 mm, minimum vertical 480 mm² | 0.05, 1e-8, 1e-8 |
| [Clay strip][clay] | 230.5 kPa and 34.9 kN m | 1e-7 kPa, 0.05 kN m |
| [Slab C3][slab] | same metre strip shear resistance 60.476 kN | 0.001 kN |

The clay example's displayed substitution includes an extra width factor. Its numerical moment
agrees with the unit-width cantilever. The slab case uses the [validation grid](validation.md)
ratio at d = 119 mm. The Danish shear wall supplies only a strength checkpoint because its
friction rule differs. The bearing case tests local resistance alone.

Analytical tests cover an eccentric plain strip, reversal of eccentricity,
group limits, missing fields and invalid geometry. Sweeps compare middle masonry and plain wall
resistance at fixed material properties while changing height, thickness and eccentricity.
These inequalities do not extend to every utilisation or reinforced interaction surface.
Independent full-section validation of plain walls and plain strip footings remains open.

## Design guidance

1. How to design masonry structures using Eurocode 6, part 2, Vertical resistance, pp. 5–7.
2. How to design masonry structures using Eurocode 6, part 3, Lateral resistance, pp. 6–7.
3. The Concrete Centre, Concise Eurocode 2, section 14, plain concrete.
4. The Concrete Centre, EC2 Spreadsheet User Guide, wall reinforcement, PDF p. 115.
5. The Concrete Centre, Lecture 10, Foundations, 23 November 2017, slide 31.

[vertical]: https://structville.com/design-of-masonry-walls-en-1996
[limits]: https://www.mdpi.com/1996-1944/14/17/5003
[beam]: https://www.structuralbasics.com/masonry-point-load/
[porotherm]: https://www.structuralbasics.com/unreinforced-masonry-shear-wall/
[facade]: https://www.structuralbasics.com/rc-wall-design/
[clay]: https://www.structuralbasics.com/strip-foundation-clay-concrete/
[slab]: https://structville.com/2020/11/design-of-reinforced-concrete-slabs.html
