# Member check validation

First-generation EN 1992-1-1, EN 1993-1-1 and EN 1995-1-1. Run `bash tools/verify.sh` at the
repository root. To repeat just the numerical checks in the installed environment, run
`python tools/validation/grid.py` and `python tools/validation/worked.py`.

## Method

The scalar reference uses only the standard library. The driver calls the compiled binding.
The initial reference predates inspection of the core. Subsequent integration checks, including
inclined blocks and additional hollow profiles, were written with the implementation visible.
This limits independence. The inclined block test uses translated triangle integrals and known
neutral axes to generate loads for the inverse solver. It does not use polygon clipping.

Count one scalar comparison per expected value, including repeated conditions. The maximum is
the absolute error divided by the larger of one and the absolute reference value. The gate
rejects nonfinite results or errors over 1e-8. Published cases use separate tolerances.

## Member inputs in 0.4.0

The tests in `tests/member_inputs.rs` cover signed load heights on free-to-warp cantilevers,
elastic Table B.1 interaction and the independent concrete slenderness factor A.
See the [derivations and sources](../CHANGELOG.md#validation-of-the-new-inputs).
Separate tests check that FreeEnd refuses adjacent-span restraint and that both Rust and JSON
refuse class 4 CHS transverse shear, torsion and combinations without nominal shell inputs.
The rounded tube properties in the refusal test do not establish a shell shear resistance.

## Class 4 CHS under shear and torsion

The following hand calculations use S275, E = 210000 MPa, quality C, γM1 = 1.1 and
3000 mm between restraints. The gross modulus is W = π[D⁴ − (D − 2t)⁴]/(32D).
All stresses are in MPa. Keep full precision until the last step.

| EN 1993-1-6:2007 quantity | 101.6 × 1.2 | 168.3 × 2 |
|---|---:|---:|
| r in mm | 50.2 | 83.15 |
| W in mm³ | 9389.459533 | 42931.426446 |
| ω = 3000/√(rt), D.31 | 386.526054 | 232.635040 |
| Cτ, D.33–D.38 | 1.01322733 (long) | 1 (medium) |
| τcr = 157500 Cτ t/(r√ω), D.32 | 194.032999 | 248.376633 |
| λτ = √(275/(√3 τcr)), 8.17 | 0.90458261 | 0.79952246 |
| χτ = 1 − 0.6(λτ − 0.4)/(√1.25 − 0.4), Table D.6, D.39, 8.14 | 0.57836318 | 0.66615303 |
| τRd = 275χτ/(1.1√3), 8.11–8.12 | 83.479535 | 96.150907 |
| χw from D.1.2 with Cx = 0.60 | 0.86045319 | 0.86147399 |

Both exceed the D.40 exemption limit. The three load cases below use our peak shear model
and the two single checks and interaction in §8.5.3 (8.18–8.19), D.1.6 (D.46–D.49).
Values are shell row utilisations. Section and member checks run separately.

| Calculation | 101.6 × 1.2 | 168.3 × 2 |
|---|---:|---:|
| Shear only, V = √(6000² + 8000²) N, τV = 10000/(πrt) | 52.840287 | 19.140703 |
| τV/τRd | 0.63297294 | 0.19906939 |
| Torsion only, τT = 500000/(2πr²t) | 26.314884 | 5.754872 |
| τT/τRd | 0.31522557 | 0.05985249 |
| Both with 1 kN m bending, x = 10⁶/(W × 250χw) | 0.49509911 | 0.10815398 |
| s = (τV + τT)/τRd | 0.94819851 | 0.25892189 |
| x^(1.25 + 0.75χw) + s^(1.75 + 0.25χτ) | 1.16797390 | 0.08978205 |

The smaller tube fails interaction despite passing both single checks.
`tests/shell_shear.rs` checks τcr, τRd and the three utilisation results within 1e-6.

### Independent elastic comparison

[NASA SP-8007 (1968), §4.2.4, p. 11](https://ntrs.nasa.gov/citations/19690013955)
equations (25–26) give the classical torsion curve. For the larger tube and ν = 0.3,
Z = ω²√(1 − ν²) lies between 50 and 78(r/t)²(1 − ν²). Set the correlation factor to
one for elastic theory, before experimental or fabrication reductions. Equation (26)
gives 0.747 × 210000 / [(83.15/2)^1.25 √(3000/83.15)] = 247.383126 MPa.
Substituting ω into D.32 yields the same powers with coefficient 0.750 for medium length.
That coefficient explains the 0.402% higher result. The smaller tube lies beyond the
range of this NASA approximation.

## Grid

All 25,368 comparisons passed. No discrepancy exceeded the tolerance on either side.
The maximum scaled difference was 1.14e-14. Published results matched in 12 of 13 steel
checks, 10 of 10 concrete checks and 11 of 11 timber checks. Counts group checks by report
clause. The axial compression row includes classification (5.5, S10). Effective section
checks under EN 1993-1-5 §4.4 contribute six axial and twelve bending comparisons.

| Clause | Comparisons | Maximum | Published matches |
|---|---:|---:|---:|
| EN1992-1-1 (5.13N,5.33) | 3 | 1.83e-16 | 0 |
| EN1992-1-1 (6.2a,b) | 119 | 3.15e-16 | 7 |
| EN1992-1-1 (6.8,6.9) | 168 | 1.74e-16 | 2 |
| EN1992-1-1 (7.16) | 119 | 2.32e-16 | 0 |
| EN1992-1-1 (9.5N) | 84 | 5.55e-17 | 1 |
| EN1992-1-1 3.1.7 / 6.1 | 156 | 1.14e-14 | 0 |
| EN1992-1-1 6.1 | 3 | 1.68e-16 | 0 |
| EN1992-1-1 9.2.1.1 | 168 | 3.98e-16 | 0 |
| EN1992-1-1 9.5.2 | 3 | 0 | 0 |
| EN1993-1-1 (6.61) | 1080 | 1.33e-15 | 0 |
| EN1993-1-1 (6.62) | 1080 | 4.44e-16 | 0 |
| EN1993-1-1 6.2.3 | 3 | 0 | 0 |
| EN1993-1-1 5.5 / 6.2.4 | 2166 | 1.79e-16 | 3 |
| EN1993-1-1 6.2.5 | 1092 | 3.8e-16 | 5 |
| EN1993-1-1 6.2.6 | 1080 | 0 | 4 |
| EN1993-1-1 6.2.7 | 6 | 1.11e-16 | 0 |
| EN1993-1-1 6.2.9 | 1080 | 1.32e-16 | 0 |
| EN1993-1-1 6.2.9.1 | 20 | 9.24e-16 | 0 |
| EN1993-1-1 6.2.10 | 360 | 1.68e-16 | 0 |
| EN1993-1-1 6.3.1 | 2160 | 2.22e-16 | 0 |
| EN1993-1-1 6.3.2 | 1458 | 2.78e-16 | 0 |
| EN1995-1-1 2.2.3 / 7.2 | 1080 | 1.53e-16 | 2 |
| EN1995-1-1 2.4.1 | 1080 | 1.11e-16 | 0 |
| EN1995-1-1 6.1.2 | 360 | 5.55e-17 | 0 |
| EN1995-1-1 6.1.4 | 720 | 2.78e-17 | 0 |
| EN1995-1-1 6.1.6 | 2160 | 1.79e-16 | 7 |
| EN1995-1-1 6.1.7 | 1080 | 2.94e-16 | 0 |
| EN1995-1-1 6.2.3 | 360 | 3.71e-16 | 1 |
| EN1995-1-1 6.2.4 | 720 | 2.22e-16 | 1 |
| EN1995-1-1 6.3.2 | 3240 | 3.33e-16 | 0 |
| EN1995-1-1 6.3.3 | 2160 | 8.73e-16 | 0 |

## Coverage and limits

- Steel uses lengths 0.5–9 m, all five imperfection curves, restrained and both lateral
  curves, both elastic interaction methods, net fracture and shear above half capacity.
  The section extensions use (6.36–41), uniform compression widths (4.2–3) and elastic
  uniform torque. Plate reduction on both faces can overestimate the loss in bending.
  Check local shear buckling, warping restraint and effective lengths independently.
- Concrete uses C20–C50, tension steel ratios around 0.02, minimum and maximum detailing
  limits, vertical links and nominal curvature. The assumed active depth is fixed per input.
  Unequal bars are supported in beam bending. Pure axial loads and columns require symmetry.
  Loss of equilibrium at a discrete bar crossing can lead to rejection. The forward block
  grid covers partial compression only. It cannot establish uniqueness of equilibrium.
- Timber covers six grades, three service classes, five durations and both axial signs.
  The material constants are inputs to the calculations. Validate the grade assignment separately.
- The property suite checks single-action rays, mirrored loads, square axes, similar sections
  at equal stress and elastic transitions. It does not assert global monotonicity under
  combined loading. Compression can increase bending resistance. The interface accepts one
  unit convention. Scaling tests apply where fixed dimensional constants do not intervene.
- No exhaustive independent derivation is claimed for all branches. In particular, the deep
  compression strain transition, all column threshold combinations, non-unit restraint
  factors and every classification boundary have not had an independent numerical review.
  Published matches are concentrated in section checks. They do not establish the accuracy
  of the stability solver or certify a design.

## Search for the neutral axis

The section check of concrete bisects the depth of the neutral axis in up to 80 halvings for each trial
direction. Two parts of it save halvings and must not change the result:

- The search ends when its midpoint repeats, because every later midpoint is the same.
- It starts below the first halvings where a lower bound of the axial force already exceeds the load. The
  proof stands at [`Concrete::start`](../src/block/depth.rs). The unit test `skipped_halvings_keep_the_depth`
  searches with and without the skip for random sections, directions and loads, many of them close to the
  bound, and compares the depths bit by bit.

`tools/validation/identical.py BEFORE AFTER` requires byte-identical reports from two builds of the command
line tool, except in the rows that rest on [a least moment](#least-and-largest-moments). It takes the column and
wall grids of `baseline.py`, beams with bars at random places, loads close to the tension resistance and the
examples. `tools/validation/stations.py BEFORE AFTER` times single stations through the Python package of two
builds, in one process and in eight, and requires the same reports.

## Least and largest moments

[`tests/moment_limits.rs`](../tests/moment_limits.rs) compares both limits of a beam with bars on one face with
an independent equilibrium: plane sections, parabola-rectangle concrete without tension and without the part that
the bars displace, integrated by chords parallel to the neutral axis. The utilisations agree within 0.02 %.

| N kN | My kN m | Mz kN m | Multiples in equilibrium | Utilisation | Before |
|---:|---:|---:|---|---:|---:|
| −10.880 | −0.121 | −0.968 | up to 15.8 | 0.063 | 0.063 |
| −12.637 | −0.046 | −1.125 | 0.03 to 6.7 | 0.148 | infinite |
| −13.981 | −0.655 | −1.317 | 0.25 to 12.2 | 0.250 | 0.082 |
| −15.402 | −0.020 | −0.700 | none | infinite | infinite |
| −13.981 | −0.131 | −0.263 | 1.25 to 61.1 | 1.250 | 0.016 |

The unit tests in `src/block/tests/line.rs` compare the search with scans of up to 20,000 directions, for 180
lines that mostly touch the edge of the curve. They also measure what the change between the two laws costs.
Nothing steps where the axial force passes what the section holds without a moment, because the least moment
starts there at zero. A step remains where the line of the moments leaves the curve of the block and still meets
that of the parabola-rectangle law. At 200 such places the utilisation falls by 0.2 to 7.2 %, with a median of
1.2 %. Before, it rose to infinity there.

The least moment is the smallest of all crossings, so one crossing below the limit of the block shows that it
cannot govern. The search looks for such a crossing first and goes on only without one. Median time of a
station, in one process on three virtual cores without other load:

| Beams with unequal bars | Before µs | Now µs |
|---|---:|---:|
| Compression, one axis | 423 | 481 |
| Compression, both axes | 179 | 278 |
| Tension, both axes | 179 | 272 |

Columns, walls and beams without axial force take the same time within 5 %.

Of 268,300 stations that `identical.py` compared with version 0.6.3, both versions refuse 4,620 and 618
changed. All are beams with unequal bars under a tension or a compression that they cannot hold without a
moment. In 615 of them the least moment governs now, and three were infinite before.

## Published component checks

Case IDs map to the inputs and tolerances in [the executable cases](../tools/validation/worked.py).
Each case compares the indicated quantity in isolation. Several checks or load cases may come from
one design. Unused fields come from the example JSON files. No whole-building result is inferred.
Dimensions use mm, stresses MPa, forces kN and moments kN m unless stated otherwise.
Source locators refer to printed pages or example numbers.

### Steel

[P364][p] examples 2, 3, 4, 6, 8 and 11 use a section factor of one.
[Steel calculations][s] supply the classification and axial examples.
Use half a final displayed digit for rounding. Classes require equality.

| ID | Source | Clause | Inputs | Published |
|---|---|---|---|---:|
| S1 | P364 2 | 6.2.6 | Av 5723.6, fy 275 | 909 |
| S2 | P364 3 | 6.2.6 | Av 4093.57, fy 275 | 650 |
| S3 | P364 6 | 6.2.6 | Av 3049.6, fy 265 | 467 |
| S4 | P364 8 | 6.2.6 | Av 5485, fy 275 | 870.9 |
| S5 | P364 2 | 6.2.5 | Wpl 2360 cm³, fy 275 | 649 |
| S6 | P364 3 | 6.2.5 | Wpl 1470 cm³, fy 275 | 404 |
| S7 | P364 4 | 6.2.5 | Wpl 1830 cm³, fy 275 | 503 |
| S8 | P364 6 | 6.2.5 | Wpl 1220 cm³, fy 265 | 323 |
| S9 | P364 11 | 6.2.5 | Wpl 497 cm³, fy 275 | 136.7 |
| S10 | p.19 | 5.5 | I, 62.5/12.7, 219/7.2, fy 275, bending | 1 |
| S11 | p.19 | 5.5 | same, compression | 2 |
| S12 | p.15 | 6.2.4 | A 6630, fy 355 | 2353.65 |
| S13 | p.16 | 6.2.4 | A 4710, fy 275 | 1295.25 |

S11 is excluded. Rounding ε to 0.92 gives a normalized web ratio of 33.06.
Using sqrt(235/275) gives 32.90 and class 1. The regression preserves full precision.
The elastic Annex B cross coefficient in the baseline already agrees with B.1.
Both interaction equations are checked for restrained and unrestrained members.

### Concrete

C1–C7 use (6.2a,b) with zero normal stress. Use the published longitudinal ratio directly.
Allow one unit in the last displayed digit of the intermediate size factor k for truncation,
propagated linearly to the resistance, plus final rounding. C7 compares stress. C8 checks
minimum vertical reinforcement per metre. C9–C10 invert (6.8) at the printed design stress
and angle. They check link demand only. The source uses different strut assumptions.

| ID | Source | Inputs b, d, fck, ratio or link data | Published | Absolute allowance |
|---|---|---|---:|---:|
| C1 | [Rib][c1] | 150, 211, 30, .0107 | 23.815 | .014 |
| C2 | [Beam][c2] | 230, 399, 25, .00438 | 41.767 | .026 |
| C3 | [Slab][c3] | 1000, 119, 25, .003798 | 60.476 | .001 |
| C4 | [Rib][c4] | 150, 209, 30, .0072 | 20.639 | .106 |
| C5 | [Beam][c5] | 400, 543, 35, .02 | 172.511 | .109 |
| C6 | [Beam][c6] | 300, 693, 25, .0165 | 132 | 1.37 |
| C7 | [Stair][c7] | 1000, 169, 30, .0044556 | .569 MPa | .001 |
| C8 | [p.8][c8] | 250, 350, 30, fyk 500 | 219.09 mm²/m | .005 |
| C9 | [6.4][ec] | 200, 750, 30, cot 1.8, fyd 391, V 600 | 1.263 mm²/mm | .001 |
| C10 | [6.4b][ec] | 200, 750, 30, cot 1.8, fyd 435, V 600 | 1.135 mm²/mm | .001 |

### Timber

C24 with a material factor of 1.3. Use the printed modification factor to select duration.
T1–T7 check major bending, T8–T9 check combined loading. T10–T11 check final displacement
at service class 2 with a quasi-permanent factor of 0.3. Allow 0.005 for utilisation and
capacity, 0.05 mm for T10 and 0.005 mm for T11 including intermediate rounding.
T9 uses the edition adjustment described in [adjudication](adjudication.md).

| ID | Source | Inputs b × h, M, modification or displacement pair | Published |
|---|---|---|---:|
| T1 | [p.3][t] | 100 × 150, 3.98, .8 | .72 |
| T2 | [p.6][t] | 100 × 150, 3.98, .9 | 6.23 kN m capacity |
| T3 | [LC1][tb] | 80 × 240, 3.66, .6 | .43 |
| T4 | [LC3][tb] | 80 × 240, 10, .8 | .88 |
| T5 | [LC5][tb] | 80 × 240, 7.75, 1.1 | .50 |
| T6 | [Secondary][tf] | 120 × 240, 11.88, .8 | .70 |
| T7 | [Primary][tf] | 160 × 280, 28.06, .8 | .91 |
| T8 | [Rafter][tc] | 100 × 160, 3.27, .8, N 23.2 | .53 |
| T9 | [Chord][tr] | 100 × 160, .53, .8, N −101.47 | .82 |
| T10 | [p.5][t] | 5.50, 9.63 | 21.8 mm |
| T11 | [Beam][td] | 3.246, 2.519 | 8.963 mm |

[p]: https://steelconstruction.info/upload/Wiki-Files/5/50/Sci_p364.pdf
[s]: https://www.vcmaster.com/documents/Templates-PDF-Files/BS-EN-1993.pdf
[c1]: https://structville.com/2020/03/structural-design-of-ribbed-slabs.html
[c2]: https://structville.com/page/37?cat=-1%2F1000
[c3]: https://structville.com/2020/11/design-of-reinforced-concrete-slabs.html
[c4]: https://structville.com/2019/04/use-of-polystyrene-in-ribbed-slabs.html
[c5]:
 https://structville.com/2017/07/comparison-of-shear-design-procedures-according-to-ec2-and-bs-8110-11997.html
[c6]: https://structville.com/design-of-rc-beams-for-heavy-shear-load
[c7]: https://structville.com/2016/08/design-of-reinforced-concrete-staircase-according-to-eurocode-2.html
[c8]: https://www.vcmaster.com/documents/Templates-PDF-Files/BS-EN-1992.pdf
[ec]: https://www.theconcreteinitiative.eu/images/ECP_Documents/Eurocode2_WorkedExamples.pdf
[t]: https://www.vcmaster.com/documents/Templates-PDF-Files/BS-EN-1995.pdf
[tb]: https://www.structuralbasics.com/how-to-dimension-a-timber-beam/
[tf]: https://www.structuralbasics.com/flat-roof-beam-design/
[tc]: https://www.structuralbasics.com/collar-beam-design/
[tr]: https://www.structuralbasics.com/timber-truss-roof/
[td]: https://structville.com/2020/04/structural-design-of-timber-beams.html

## Section resistance and punching at the face

[Independent checks](../tools/independent/sections.py) use the public CLI for actual
values. The reference integrates 120 × 120 midpoint fibres at fixed axial force and
integrates the first absolute moment along a rounded perimeter by arc quadrature.
Allow 0.1% for fibre discretisation and 1e-9 absolute error in the face multiplier.

Two checks use Walraven and Gmainer in [JRC, Design of Concrete Buildings, Worked
Examples][jrc], printed pages 71–72 and 82–83.

- Column B2, p. 82, has a 500 mm square C30 section, 4384 kN compression and
  214.82 kNm design moment. Check that the selected eight H20 bars resist the
  demand in the design plane. Model two layers at 46 mm, grouping pairs at the
  same depth for uniaxial bending. The chart gives a reinforcement selection,
  so compare the calculated resistance separately against fibres.
- Flat slab B2, pp. 71–72, gives 2.47 MPa at the face against 3.6 MPa for a
  500 mm square column, d = 164 mm, C25, 705 kN and supplied β = 1.15. Reuse the
  face data in a pad to isolate this common calculation. The example supplies β.
  The separate eccentric pad checks its derivation without soil relief at the face.

[jrc]: https://publications.jrc.ec.europa.eu/repository/bitstream/JRC89037/reqno_jrc89037_eurocode%202%20design%20of%20concrete%20buildings.%20worked%20examples..pdf
