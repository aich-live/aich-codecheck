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
steel stress. Check partition and long-span adjustments separately. Span rows follow x then y.

For punching supply column dimensions [x,y], punching force and explicit beta ≥ 1. Supply both
top areas as effective support-band averages. The same force is used at the face and 2d.
Use an interior column or set edge true for a flush edge perpendicular to x. The basic row's
u is u1. The face limit uses 0.5 ν fcd. Confirm the applicable edition and national parameters.
Corner columns, openings, edge truncation elsewhere, punching reinforcement design, anchorage,
secondary steel, spacing, cracking and explicit deflection calculations are outside scope.

## Pads

Supply size and centred column dimensions in x,y order. Use compressive n and signed moments
about x and y. Forces hx and hy act at height z above the base. Base moments are mx − hy z and
my + hx z. Set z to zero if moments already include these effects. Include all weights and
factors in supplied actions. The model treats the entire vertical resultant as column load.

The full-contact linear pressure check reports extreme corners. Bearing compares both peak
and effective pressure against allowable, using reduced dimensions B − 2|ex| and L − 2|ey|.
Sliding uses resultant horizontal demand divided by friction times n. Overturning reports
the larger moment ratio about the two toes. These are equilibrium and bearing screens.
Supply design friction and allowable pressure appropriate to the combination. Separate
service and ultimate requests where necessary. Soil capacity, settlement, passive resistance
and partial-contact redistribution require separate assessment. Loss of contact fails the
station and suppresses structural checks. A resultant outside the base also suppresses bearing.

For each axis the most heavily loaded strip uses integrated linear pressure for face moment
and shear at d. Both overhangs must accommodate the closed 2d perimeter. §6.4.4 deducts enclosed
soil reaction and maximises utilisation over offsets a up to 2d with the 2d/a enhancement.
Supply a beta bounding eccentric transfer at all perimeters. The face check takes no relief.

## Published checkpoints

[Integration tests](../tests/plates.rs) use the following Structville calculations by Ubani Obinna.

- [Flat slab, B1](https://structville.com/2018/06/design-example-of-punching-shear-in-slabs-eurocode-2.html)
  uses the published 209 and 217 mm depths. The example input isolates punching with zero
  strip actions and illustrative bottom steel.
- [Square pad](https://structville.com/2020/12/design-of-pad-foundation.html) reproduces
  ultimate pressure, flexure demand, beam shear and 2d punching. The example's service allowable
  is lower than the ultimate pressure. The resulting bearing failure illustrates the difference
  in load basis. The shear calculation also enforces the EC2 minimum resistance.
- [Biaxial pad](https://structville.com/design-of-biaxial-eccentrically-loaded-pad-footing)
  checks DA1 combination 1 eccentricity, effective area and pressure only. The test maps
  moments to physical axes and uses an illustrative strip depth to fit the closed perimeter.
