# Design inputs and limits

Start with the [worked files](examples/README.md). The field definitions are public Rust types.

## National annex

The optional JSON object `annex` overrides individual [defaults](../src/lib.rs).
A separate file replaces that object. See the [sample](examples/annex.json).
Steel m0, m1 and m2 are partial factors. beta_lt and lambda_lt0 control the rolled curve.
Concrete uses gamma_c, gamma_s, alpha_cc, cot_max and crdc (numerator before division by gamma_c).
Timber uses solid and glulam partial factors and the shear width multiplier kcr.

## Steel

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

For class 4 CHS with any transverse shear or torque, supply the member field
`"shell":{"d":101.6,"t":1.2,"length":3000}` in mm. Use nominal outside diameter D, wall
thickness t and spacing l between BC1 or BC2 restraints. Keep `shape.Chs.dt` equal to D/t
(relative tolerance 1e-9). Effective member lengths are separate. Missing dimensions cause
refusal even with a torsion modulus. The check uses r = (D − t)/2 and retains the gross
property checks. For section torsion it uses the smaller of any supplied wt and 2πr²t.

Our conservative demand model adds the transverse peak √(vy² + vz²)/(πrt) to |T|/(2πr²t)
where T is action field `t`. It applies the uniform torsional shear resistance to this peak
even though the transverse contribution varies around the wall.

EN 1993-1-6:2007 D.1.4.1 (D.31–D.38) gives ω = l/√(rt) and τcr = 0.75 E Cτ t/(r√ω).
Cτ is √(1 + 42/ω³) below 10, one from 10 through 8.7r/t, and √(ωt/r)/3 above that.
D.1.4.2 Table D.6 gives ατ = 0.75, 0.65 or 0.50 for quality A, B or C (default C).
Using (D.39–D.40) and §8.5.2 (8.11–8.17), set λ = √(fy/(√3 τcr)), λp = √(ατ/0.4).
Use χτ = 1 through λ = 0.40, then 1 − 0.60(λ − 0.40)/(λp − 0.40) up to λp,
then ατ/λ². If r/t ≤ 0.16(E/fy)^0.67, omit the buckling reduction (χτ = 1).
Divide τRk = χτ fy/√3 by the same γM1 as the meridional row.

Under §8.5.3 (8.18–8.19) and D.1.6 (D.46–D.49), check the compression ratio x and
shear ratio s = τEd/τRd individually and require x^(1.25 + 0.75χw) + s^(1.75 + 0.25χτ) ≤ 1.
Tension contributes zero and zero hoop stress removes both hoop terms. The additional
rows are `shell shear` and `shell interaction`.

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

The C1 bound uses
[SCI SN003b Table 3.1](https://steelconstruction.info/upload/Wiki-Files/0/0f/SN003b.pdf#page=5).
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
See [validation sources](../CHANGELOG.md).
The rolled method uses the unmodified reduction without a moment-gradient bonus.

From version 0.1.1, Method A stops at the Euler load and Method B omits interaction rows
when gross buckling overload makes the cross factor non-positive. The flexural row reports
N divided by the smaller design buckling resistance. If an annex override puts that resistance
above the Euler load, Method A also reports the critical load ratio.
At exact Euler load this ratio rounds up one floating-point step to flag failure.

## Concrete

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
imperfect plane has nonzero ei. Its end moments include the imperfection at both ends:
M02 = |M| + N ei and M01 = rm |M| + N ei, as in [Worked Examples to Eurocode 2][we], p. 136.
The other plane uses |M| and rm |M|. Then M0e = max(0.6 M02 + 0.4 M01, 0.4 M02).
The design moment is MEd = max(M0e + M2, M02, |rm M| + N ei + 0.5 M2), without N ei in the other plane.
M2 acts on the side of M02 at mid-height. In double curvature the far end moment and 0.5 M2 act on
the same side, and the imperfection can act in either direction, so the far end takes it on that side
too. [How to Design Concrete Structures using Eurocode 2][how], 2nd edition 2018, p. 41 and Figure 4,
writes this as |M01 − 0.5 M2 − 2 N ei|. [Concise Eurocode 2 for Bridges][bridges], Figure 5.8 (p. 35),
and [Concise Eurocode 2][concise], Figure 5.10 (p. 31), draw 0.5 M2 on the side of the far end moment
and the imperfection outside the moment line at both ends. The example on p. 136 of the Worked Examples
does not settle the third term: its column has M2 = 0, and it ends with M01 = M02 although its M0e uses
M01 = −38.5 + 12.9 kNm. With signs the third term could never govern, because M01 ≤ M0e. For rm of 0 or
above it never exceeds M0e + M2. Reinforced walls use the same rule.
One rm serves both planes. Where the two ratios differ, rm = 1 covers both.
The end value 0.5 M2 is an approximation. For a sinusoidal M2 between points of contraflexure it is
exceeded where l0 is below 0.75 l with equal end restraint, or below 0.86 l with one pinned end. The
input has no clear height l, so check the ends of such members separately.
The minimum N max(h/30, 20 mm), with the dimension in the bending plane, is a uniform moment
in the imperfect plane. It is a lower bound for M0e and M02 before M2 is added.
The slenderness limit (5.13N) uses C = 1.7 − M01/M02 with the imperfection in every plane and
both trials. The ratio is 1 where the moment comes mainly from imperfection (§5.8.3.1(1)):
|M| ≤ N θi l0/2, or the minimum exceeds |M| + N θi l0/2. The limit steps up where |M| passes that
bound, and M2 stops where the limit passes the slenderness. A larger moment can then give
a lower utilisation. Set rm to 1 for moments from transverse load.
The [moment envelope](investigation-high-n.md) includes nominal curvature (§5.8.8).
An inclined partial block uses 0.9 η fcd (§3.1.7(3)) for the block and displaced concrete. Full and face-parallel blocks retain η fcd.

A beam with unequal bars can hold only a limited axial force without a moment. A section of 200 × 300 mm in
C25 with αcc 0.85 and two bars of 266 mm² near one face holds 12.6 kN of tension, against 231 kN in the
bars. Beyond that force its moments need a least size as well as a largest one. `strain compatibility` then
reports the larger of two ratios: the moments over the most that the section resists, and the least that it
needs over the moments. Both reach 1 at their limit. The utilisation does not grow evenly with the moments
there, and moments that are too small fail.

The most comes from the rectangular block (§3.1.7(3)). The least comes from the parabola-rectangle law
(§3.1.7(1)), because it is a small difference of large forces. Where the block has no equilibrium at all,
both come from the parabola-rectangle law. A row that rests on this law has the clause
`EN1992-1-1 3.1.7(1) / 6.1` and gives both limits as multiples of the moments, `least` and `most`. The
utilisation is the maximum finite float exactly where no multiple of the moments is in equilibrium with the
axial force under either law. See [the comparison](validation.md#least-and-largest-moments).

For columns at or above squash load, the axial row gives N/nr and the governing
`axial limit` row uses the maximum finite float for unbounded fixed-N bending utilisation.
Optional span uses length, system factor k, required tensile and compression areas and service
steel stress. Apply any additional partition or long-span restrictions separately.

## Timber

Use b ≤ h, effective lengths ly, lz, effective_lt, service 1–3 and duration Permanent, Long,
Medium, Short or Instant. Supported grades are C16, C24, C30, GL24h, GL28h and GL32h.
[Material data](../src/timber.rs) use EN 338:2016 for solid timber and EN 14080:2013 for glulam.
Shear uses the resultant of the two orthogonal stresses. Size and system factors are unity.
Optional deflection takes nonnegative instantaneous permanent and variable displacements,
quasi-permanent factor psi2 and the permitted final displacement limit.

[bridges]: https://www.concretecentre.com/TCC/media/TCCMediaLibrary/Events/Online%20course/CCIP_EC2_Bridges.pdf#page=49
[concise]: https://www.concretecentre.com/TCC/media/TCCMediaLibrary/Events/Online%20course/CCIP_Concise_EC2.pdf#page=41
[how]: https://www.concretecentre.com/TCC/media/TCCMediaLibrary/Events/Online%20course/CCIP_HowToComp_Feb18.pdf#page=45
[we]: https://www.concretecentre.com/TCC/media/TCCMediaLibrary/Events/Online%20course/CCIP_Worked_Examples_EC2.pdf#page=146
