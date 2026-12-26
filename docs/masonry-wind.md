# Masonry walls under wind

[Example](examples/masonry-wind.json) for one storey of single-leaf masonry between a floor and a roof slab.
The optional `wind` object in the masonry action checks a wall piece in two ways, always together:
the piece turning over and sliding in its plane, and the same piece as a facing wall, a strip from
floor to roof held by its weight. Joints carry no tension. Units are N, mm and MPa.
The other masonry inputs and rows are in [walls](walls.md#single-leaf-masonry).

## Inputs

State every field, zeroes included. Only `service` may be left out. `in_plane` holds:

| Field | Meaning |
| --- | --- |
| `v`, `arm` | Design shear at the base and the height of its resultant above the base |
| `m` | Further design moment in the plane, taken as constant over the height |
| `n` | Permanent force at the base after its favourable partial factor, without load that may be absent |
| `n_max` | Largest force at the base in the same wind case. The extra force is taken to come from the roof |
| `offset` | Distance of `n` from the middle of the piece along the wall |
| `service` | Characteristic `v` and `n` in the same case, for the strain of an opened joint |

`facing` holds:

| Field | Meaning |
| --- | --- |
| `q` | Design pressure or suction across the wall |
| `width` | Length of facade that brings its wind to the piece, with its share of the openings beside it |
| `h` | Clear height of the strip |
| `n_top`, `weight` | Permanent force from the roof and weight of the whole piece. Together they must equal `n` within 0.5 % |
| `e_top` | Distance of the roof load from the middle of the wall |
| `top` | `tied` where the roof holds the wall against wind. `free` is refused |
| `base` | `pinned`, or `bears` where the wall stands with its full thickness on a rigid base |

Signs do not matter: wind acts both ways and every eccentricity adds to it.
Take `t` as the masonry alone, without plaster.

`fvk0` of the member is the initial shear strength of the joint at the base, with any membrane in it, and holds
for every joint of the piece. The optional `fvk0_above` replaces it in the joints above the base, the one
below the roof slab included. State the weakest of them. It can be below or above `fvk0`.
For a membrane of unknown strength state 0.

`friction` and `friction_above` are the characteristic friction coefficients of the same joints. Without
`friction` it is the 0.4 of EN 1996-1-1 §3.6.2, and without `friction_above` it is `friction` in every joint.
Values below 0.4 come from tests of the membrane. Values above 0.4 are refused, because the code gives no more.

How the wind reaches the wall is the caller's: the share of each piece in the horizontal force, the
roof acting as a diaphragm, the ties at the top and the load factors are not checked here.

## Rows

Both `n` and `n_max` are checked, and each row reports the worse one.

- **`facing wall`.** In every section M/N + h/450 must not exceed the eccentricity e_R at which the
  mid-height factor of Annex G still carries N, so M ≤ N (e_R − h/450). Buckling is inside the factor. M is
  that of a pinned strip, q b h²/8 at mid-height, plus the roof load times `e_top`, falling to zero at the
  base. The height is the larger of `h` and `hef`. The row gives the governing `height` above the base, `n`,
  `m`, `e` = M/N, `ei` = h/450, `limit` = e_R, the restraint `mb` and `lambda`. Under a light roof the
  governing section lies well above the middle, where little weight presses.
- **A base that bears** turns the strip back with at most N min(t/3, t/2 (1 − N/(A fd))), and with no more
  than a fixed base would. Any smaller restraint is in equilibrium too. The rows use the one of five steps
  between none and the most that gives the lowest use, because a resultant near the face at the base leaves
  less of the toe for the moment in the plane.
- **`overturning`.** N ≤ (1 − 2e/L) φ A fd in every section, with e = (|v| arm + |m|)/N + |offset| and φ the
  factor across the wall in the same section: 1 − 2e/t at the base, with e at least 0.05t, and the
  mid-height factor above it, which is conservative near the base. The use is N/(φ A fd) + 2e/L. `mrd` is
  the moment resistance N L/2 (1 − N/(φ A fd)). It is not the divisor of the use, but both reach their limit
  together.
- **`in-plane shear`** in every bed joint, from the one below the roof slab to the one at the base. Each
  carries the whole `v`, which is conservative where part of it enters below the roof. In each joint the
  pressed length is `lc` = 3 (L/2 − e) ≤ L with N and e of that joint, and VRd = min(fvk0 + μ σ, 0.065 fb) t
  lc/(γv c), with σ on the same length and `c` = 0.5 (1 + arm/L) between 1 and 1.5. Where the joint opens,
  its bond counts only if the strain of the opened edge, 2N/(lc t E) (L/lc − 1), stays within 10⁻⁴ under the
  `service` forces. Without `service` it does not count. The row gives the joint with the least resistance.
  The first joint above the base is taken right on it, because the height of a course is not stated. The row
  has its `height` above the base, 0 at the base and `h` below the roof, `n`, the stated strength it was
  held to as `fvk0`, the part of it that counts as `bond`, and μ as `friction`. Where the wall stays pressed
  over its whole length the joint below the roof governs, because it carries the least weight.

A piece that turns over is a failed row, not a refusal.

## Rules and sources

| Rule | Source |
| --- | --- |
| N ≤ (1 − 2e/L) φ t L fd, least and largest N | [KS] 7.22 and 7.28, pp. 76–78; [AMz] (36)–(39), pp. 26–27 |
| lc = 3 (L/2 − e) | [KS] 7.31, p. 79; [AMz] (27), p. 24; [J] p. 12 |
| Shear strength, EN 1996-1-1 §§3.6.2 and 6.2; `c` | [J] p. 2, [L3] pp. 6–7; [KS] 7.30, p. 78 |
| Initial strength and friction of a joint with a membrane | [V] table 4 and conclusions |
| Edge strain | [KS] 7.48–7.50, p. 84; [AMz] (33), p. 26 |
| Factor and h/450 across the wall, §§5.5.1.1 and 6.1.2.2, Annex G | [H] pp. 6–7 |
| Moment of a pinned strip | [R] slide 11 |
| Restraint of a bearing base | [KS] pp. 73 and 159–161 |

Published methods differ. These are the readings used here.

- **Factor for buckling.** [KS] 7.18, p. 75, from the German annex, uses 1.14 (1 − 2e/t) − 0.024 hef/t. It
  gives lower values than Annex G where the load is small: 0.23 against 0.28 for the strip of [KS] 9.13. For
  a 150 mm wall 2.8 m high of 18 kN/m³ with 8 kN/m from the roof and 0.75 kN/m² on a bearing base the use is
  1.13 by that formula and 0.83 here. Where the German annex applies, this row is not enough.
- **Pressed length for shear.** [KS] and [AMz] take 4/3 of `lc`. [J] takes σ on `lc` and the strength on the
  whole length. Both give more resistance than the pressed length alone, which is used here.
- **Least load.** [KS] 6.11, p. 58, and [AMz] (22), p. 22, require N ≥ 3 q h² b/(16 (t − h/300)). This
  counts restraint at floor and roof. For the wall above it gives 0.67, against 1.40 here with a pinned
  base.
- **Joints with a membrane.** [V] recommends an initial shear strength of zero. Its tests give 0.02–0.10 MPa,
  below the plain joint in each comparable pair. One series with a membrane has a characteristic friction
  coefficient of 0.32, others 0.42–0.58. This is why `friction` can be stated: for a joint with 0.32 and no
  initial strength the 0.4 of the code gives 25 % too much.
- **Bending strength of the joint.** [L3] p. 1 admits `fxk1` in bearing walls for passing loads. [KS] p. 34
  excludes it apart from some thin-joint walls. It is not used, and a stated `fxk1` is refused.

## Refused

These inputs give "not assessed" with the reason: a stated `fxk1`, a friction outside 0 to 0.4, a `free`
top, `n_top` below zero, `n` of zero or less, `n_max` below `n`, `n` that differs from `n_top` plus
`weight`, a shear force without `arm`, a characteristic shear of zero beside a design shear, a `width`
shorter than the piece and h/t above 27.

## Inputs that pass wrongly

Each line is a [test](../tests/masonry_wind.rs). The wall is 150 mm thick and 2.8 m high, of 18 kN/m³, fk
2.5, fvk0 0.2, γm 2.7 and γv 2.5, with 8 kN/m from the roof and 8.7 kN in its plane or 0.75 kN/m² across it,
unless stated.

| Left out or taken wrongly | Use, wrong | Use, right |
| --- | ---: | ---: |
| Roof load that may be absent, 4 of 8 kN/m, 2 m piece | 0.94 | 1.17 |
| A lintel brings the load 200 mm off the middle, 2 m piece | 0.94 | 1.15 |
| A membrane at the base, 4 m piece, 2 kN/m, `fvk0` 0 and `fvk0_above` 0.2 | 0.18 | 1.42 |
| Bond in an opened joint without the characteristic forces, 2 m piece | 0.82 | 3.23 |
| Shear at the base only, 8 m piece, 64 kN, fvk0 0.1 | 0.97 | 1.10 |
| `bears` stated for a base that does not | 0.84 | 1.40 |
| 12.5 mm of plaster on each face counted as masonry, 14 kN/m, 0.85 kN/m² | 0.67 | 1.06 |
| 1 m pier between openings of 1.5 m without their wind, 20 kN/m | 0.48 | 1.40 |
| Roof load 50 mm off the middle of the wall | 0.84 | 1.41 |
| Only the section at mid-height, 240 mm, 2 kN/m, pinned | 0.90 | 1.06 |
| Wind across the wall left out of the toe, 3 m piece, 19.1 kN | 0.93 | 1.07 |

The pinned wall in line 6 has its resultant inside the thickness, bow included, and still fails: only the
factor for buckling shows it. Tension in the joint and a top that nothing holds are refused.

## Validation

Published examples, with the tests in [published.rs](../tests/masonry_wind/published.rs):

| Example | Published | Here |
| --- | --- | --- |
| [J] pp. 9–15, wall W2, case 6 | e 570, lc 1650 mm, 106.7 kN on 2.24 m | 570, 1651, 78.4 kN on lc |
| [AMz] example 4, pp. 27–29 | e 875, lc 1875 mm, strain 1.4 × 10⁻⁵, 112 kN | 875, 1875, 1.4 × 10⁻⁵, 84 kN without 4/3 |
| [KS] 9.16, pp. 182–190 | e 1030, lc 1210 mm with rounding | 1030, 1231 |
| [SB] 4 m wall | e 900, block 2 (L/2 − e) = 2200 mm | 900, 3300 |
| [KS] 9.13, pp. 159–162 | pinned moment 0.81 kN m/m | 0.81 |

`python tools/validation/masonry_wind.py DRIVER WORKERS` compares the built CLI with calculations that share
[no formula](../tools/independent/no_tension.py) with it: a strip without tension, elastic up to fd and
integrated in its deflected shape until no equilibrium is left, and rows of fibres in the plane. The strip has
no limit on the strain beyond fd. For the shear 101 joints over the height slide on 100 fibres each. The
friction, here 0.4, the cap and the strain limit are the rules themselves and the same in both. The limits were
fixed before the first run.

| Compared | Cases | Limits | Result |
| --- | ---: | --- | --- |
| Pressure allowed by `facing wall` over that of the strip, pinned | 3,448 walls | ≤ 1.03, median ≥ 0.70 | largest 1.030, median 0.88 |
| The same on a bearing base | 3,448 walls | ≤ 1.03, median ≥ 0.60 | largest 0.961, median 0.79 |
| Moment allowed by `overturning` over that of the fibres | 1,456 pieces | ≤ 1.02, median ≥ 0.95 | largest 0.999, median 0.99 |
| Shear carried by the weakest joint over that of the fibres | 5,800 loads | ≤ 1.02, median ≥ 0.95 | largest 1.002, median 1.00 |
| `lc` against the fibres, opened and elastic | 1,248 joints | within 1 % | within 0.12 % |

The largest ratio for the facing wall belongs to a pinned one of 300 mm, 2.4 m high, with 10 kN/m from the
roof t/6 off its middle. Of 4,032 walls 576 are refused as too slender, and eight stand under no wind in
either calculation. Of 1,568 pieces 112 are refused for an area below 0.1 m². The grid does not reach a
bearing base together with a force in the plane, nor `n_max`, `m` and `c`. These rest on the examples and
tests above.

The facing walls are 100–300 mm thick and 2.4–3.6 m high, with 1–40 kN/m from the roof in the middle or t/6
off, 6 and 18 kN/m³, fk 1.5–10 and E/fk 700 and 1000. The pieces are 0.6–6 m long, 100–300 mm thick and
pressed with 1–45 % of A fd. For the shear they are 1–6 m long and 2.6 m high, with 1–40 kN/m from the roof,
`fvk0` and `fvk0_above` from 0 to 0.2 MPa, the load in the middle or L/12 off, and with and without `service`.

## Not covered

- Cavity walls and ties, chases and recesses, panels held at their sides, arching.
- Walls with a free top, uplift, more than one storey, earthquakes.
- Timber walls and earth walls.
- How wind reaches the wall, as stated above, and the strength of the roof ties and of the base.

## Sources

- [J], [H], [R]: JRC workshop Eurocode 6, Brussels, 2–3 April 2009, [Jäger][j], [Haseltine][h] and [Roberts][r].
- [L3]: Roberts and Brooker, How to design masonry structures using Eurocode 6, part 3,
  [Lateral resistance][l3], The Concrete Centre.
- [KS]: Graubner and Schmitt, [Kalksandstein Statikhandbuch][ks], 3rd edition, 2014.
- [AMz]: [Bemessung von Ziegelmauerwerk nach DIN EN 1996-3/NA][amz], 2021.
- [V]: Vanheukelom, Das, Degée and Vandoren, [Experimental characterization of the initial shear strength of
  composite masonry including AAC blocks and DPC layers][v], Sustainability 13 (2021), 12749.
- [SB]: Structural Basics, [Unreinforced masonry shear wall][sb].

[j]: https://eurocodes.jrc.ec.europa.eu/sites/default/files/2022-06/3_am_Jaeger_a.pdf
[h]: https://eurocodes.jrc.ec.europa.eu/sites/default/files/2022-06/3_am_Haseltine_a.pdf
[r]: https://eurocodes.jrc.ec.europa.eu/sites/default/files/2022-06/3_pm_Roberts.pdf
[l3]: https://www.brick.org.uk/uploads/downloads/d-eurocode-6-masonry-lateral-resistance.pdf
[ks]: https://www.heinze.de/m2/42/63442/pdf/55/15229355px595x842.pdf
[amz]: https://www.schlagmann.de/media/upload/service/download/Bro-BemessungMauerwerk2021.pdf
[v]: https://doi.org/10.3390/su132212749
[sb]: https://www.structuralbasics.com/unreinforced-masonry-shear-wall/
