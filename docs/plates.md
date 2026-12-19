# Slabs and rectangular pads

The [slab](examples/slab.json) and [pad](examples/pad.json) requests use the standard report and
annex. Enter concurrent design actions explicitly, including zeroes. Each strip is 1000 mm wide.
Use mm, N, N mm and MPa, with steel areas in mm² per strip. In the results, axis 1 denotes x and
2 denotes y. A negative axis identifies the top face for flexure and reinforcement.

## Slabs

Supply section thickness h, cylinder strength fck up to 50 MPa and yield strength fyk. Each
direction has a common effective depth d for both faces, bottom steel and optional top steel.
Use the smaller d if necessary. Supply anchored steel effective at the section. For one-way
action give x, mx and vx only. For two-way action add y, my and vy. Positive moment is sagging.
Use signed design resultants directly or include mxy for the simple conservative Wood–Armer
envelope. Each direction then uses max(0, m + |mxy|) below and max(0, |mxy| − m) above.
Hogging requires top steel. The weaker tension layer governs shear when both faces are demanded.

EN 1992-1-1 §6.1 uses a rectangular stress block, ignoring compression steel and limiting
credited force at the balanced section and lever arm to 0.95d. Each supplied face is checked
against §9.3.1.1 main steel limits outside laps. §6.2.2 uses zero axial stress and no links.
Increasing depth can increase minimum steel demand. Increasing steel can violate the maximum.
Resistance monotonicity alone cannot guarantee detailing compliance.

Add a strip's optional span object for §7.4.2 Eq. 7.16, e.g.
`{"length":4500,"k":1,"required":750,"compression":0,"stress":310}`.
Supply the relevant span, system factor, required tension and compression areas and service
steel stress. Optional positive annex fields `max_stress_factor` and `max_span_k` bound
310/σs and the final l/d divided by K respectively. The EN default leaves both uncapped.
Span rows report the stress factor used and `caps_applied` (1 only when a cap reduces the limit).
Check partition and long-span adjustments separately. Span rows follow x then y.

For punching supply column dimensions [x,y], punching force and explicit beta ≥ 1. Supply both
top areas as effective support-band averages. The same force is used at the face and 2d.
Use `position` of `interior` (default) or `edge` for a flush edge perpendicular to x.
The edge boolean still selects the flush case. Position `corner` is explicitly refused.
The basic row's u is u1. Slabs and pads use 0.4 ν fcd at the face by default.
[Eurocode Applied](https://eurocodeapplied.com/design/en1992/punching-shear-rectangular-internal-column)
dates the change from 0.5 to 0.4 to the 2010 corrigendum (AC2) to EN 1992-1-1:2004.
Use `"annex":{"vrd_max_factor":0.5}` only where the applicable annex or edition permits it.
Corner columns, openings, edge truncation elsewhere, punching reinforcement design, anchorage,
secondary steel, spacing, cracking and explicit deflection calculations are outside scope.

## Pads

Supply size and centred column dimensions in x,y order. Use compressive n and signed moments
about x and y. Forces hx and hy act at height z above the base. Base moments are mx − hy z and
my + hx z. Set z to zero if moments already include these effects. Include all weights and
factors in supplied actions. The model treats the entire vertical resultant as column load.

The full-contact linear pressure check reports extreme corners. Bearing compares both peak
and effective pressure against allowable, using reduced dimensions B − 2|ex| and L − 2|ey|.
Supply an independent favourable-G combination inside each pad action, for example
`"stability":{"n":300000,"mx":0,"my":0,"hx":15000,"hy":0,"z":450}`.
It is required whenever the action has moments or horizontal loads; an axial-only action may omit
it, and then reports no stability ratios. A partial combination is invalid.
Sliding uses its resultant horizontal demand divided by friction times its n. Overturning reports
the larger moment ratio about the two toes. These are equilibrium and bearing screens.
Supply design friction and allowable pressure appropriate to the combination. Separate
service and ultimate requests where necessary. Soil capacity, settlement, passive resistance
and partial-contact redistribution require separate assessment. Loss of contact fails the
station and suppresses structural checks. A resultant outside the base also suppresses bearing.

For each axis the most heavily loaded strip uses integrated linear pressure for face moment
and shear at d. §6.4.4 deducts enclosed soil reaction and maximises utilisation with the
2d/a enhancement up to the smaller of 2d and the shortest overhang. The basic row appears
once if 2d fits. Zero clearance gives a punching not applicable row. A column exceeding
the base is invalid.

Pad beta is optional. The column face row names its derivation in `clause`. For an internal
column with a closed 2d perimeter and at most one eccentricity, §6.4.3(3) uses
1 + k |M| u1 / (VEd W1), with gross force and geometry at 2d. See the
[Concrete Centre spreadsheet guide, p. 51][beta]. Face stress still uses u0.
For biaxial transfer or a truncated 2d perimeter the conservative fallback uses u0/W0.

[beta]: https://www.concretecentre.com/TCC/media/TCCMediaLibrary/Events/Online%20course/CCIP_EC2_Bridges.pdf#page=65

For each footing perimeter away from the face the calculation adds the absolute contributions
k |M| u / (Vnet W) from both base moments to 1 (Eqs. 6.51 and 6.39). This conservative
biaxial superposition uses linear interpolation of Table 6.1 and the perimeter's first
absolute moment about each axis. The face takes no soil relief. An explicit constant beta
must cover the derived factor at the face, at 2d when present and at the critical
locations for both constant and moment-dependent factors. The reported critical row
uses the supplied constant when present.

## Published checkpoints

[Integration tests](../tests/plates.rs) use the following Structville calculations by Ubani Obinna.

- [Flat slab, B1](https://structville.com/2018/06/design-example-of-punching-shear-in-slabs-eurocode-2.html)
  uses the published 209 and 217 mm depths. The example input isolates punching with zero
  strip actions and illustrative bottom steel. The test sets the historical 0.5 factor.
- [Square pad](https://structville.com/2020/12/design-of-pad-foundation.html) reproduces
  ultimate pressure, flexure demand, beam shear and 2d punching. The example's service allowable
  is lower than the ultimate pressure. The resulting bearing failure illustrates the difference
  in load basis. The published 0.33 MPa is the steel term.
  The EC2 minimum governs at approximately 0.392 MPa.
- [Biaxial pad](https://structville.com/design-of-biaxial-eccentrically-loaded-pad-footing)
  checks DA1 combination 1 eccentricity, effective area and pressure only. The test maps
  moments to physical axes at h = 500 mm with illustrative effective depths of 430 mm.
