# Changelog

## 0.7.0 (2026-12-27)

- The independent comparison now fails when a known difference disappears, a new one
  appears or a check changes sides. The list identifies each check by case and station.
  A difference that stays above tolerance with the same identity remains in the report.

- **Breaking:** the masonry action takes `wind` in place of `v`, `compression` and `lc`. The three old fields are
  refused as unknown, also with the value 0. Without `wind` a report has no `in-plane shear` row.

  | 0.6.3, masonry action | Now |
  | --- | --- |
  | `v`, 0 where no shear acts | leave it out, and leave `wind` out |
  | `v`, a design shear force | `wind.in_plane.v`, with its height as `wind.in_plane.arm` |
  | `compression` | `wind.in_plane.n`, the permanent force at the base, and `wind.in_plane.n_max`, the largest |
  | `lc` | leave it out, it follows from the forces |

  With `wind` every field of `in_plane` and `facing` is stated, and the member gains `tested_friction`, and `creep`
  above h/t 12. The other fields of the member and the action keep their names. Rust callers replace the three
  fields of `MasonryLoad` by `wind: None` and add `fvk0_above`, `tested_friction`, `tested_friction_above`,
  `creep` and `fxk1` to `Masonry`, all `None`.
- Check a masonry piece under wind for overturning in its plane and as a facing wall held by its weight between
  floor and roof, creep included. Check shear in the plane and sliding across the wall in every bed joint, on the
  part that stays pressed: the joint below the roof carries the least weight and often governs. `fvk0_above` and
  `tested_friction_above` state other values for the joints above the base than for the one with the membrane.
  The shear strength in the plane is divided by 1 to 1.5 for tall pieces, and an opened joint keeps its bond only
  up to an edge strain of 10⁻⁴.
  See [masonry under wind](https://github.com/aich-live/aich-codecheck/blob/main/docs/masonry-wind.md)
  for inputs, sources, validation and limits.
- Masonry rows for vertical load are unchanged.

- Fail a beam with unequal bars where its moments are too small for its axial force. Above the tension that the
  section holds without a moment, the moments need a least size. Versions up to 0.6.3 checked only the largest
  one and could pass moments that no strain distribution holds. Where the rectangular block has no equilibrium,
  the parabola-rectangle law now decides in place of an infinite utilisation
  ([#12](https://github.com/aich-live/aich-codecheck/issues/12)). Rows that rest on this law have the clause
  `EN1992-1-1 3.1.7(1) / 6.1` and the values `least` and `most`. Other concrete results are unchanged.
  A station of such a beam with axial force takes up to 1.6 times as long.
  See [the limits of the moments](https://github.com/aich-live/aich-codecheck/blob/main/docs/member-inputs.md).
- Check concrete stations in less time with byte-identical reports. The search for the neutral axis takes
  fewer halvings and computes the axial force alone until it ends
  ([#8](https://github.com/aich-live/aich-codecheck/issues/8)).
  See [the search](https://github.com/aich-live/aich-codecheck/blob/main/docs/validation.md#search-for-the-neutral-axis).

## 0.6.3

- Check the far end of columns and reinforced walls in double curvature for |rm| M + N ei + 0.5 M2, as in
  How to Design Concrete Structures using Eurocode 2, 2nd edition 2018, p. 41 and Figure 4. The imperfection
  and half of M2 act there on the side of the end moment. Versions up to 0.6.2 added rm M + N ei with its
  sign, so this check never governed ([#7](https://github.com/aich-live/aich-codecheck/issues/7)).
  See [column inputs](https://github.com/aich-live/aich-codecheck/blob/main/docs/member-inputs.md).
- Slender columns and reinforced walls with rm below 0 can report a higher utilisation and can fail where
  0.6.2 passed. In the release comparison 352 of 42,034 passing column stations with rm below 0 rose, by at
  most 29.7 %, and 78 of them now fail. Of 3,640 such wall stations seven rose, by at most 29.6 %, and two
  now fail. No result falls. Results with rm of 0 or above are unchanged.

## 0.6.2

- Include the imperfection at both ends of columns and reinforced walls with rm below 1:
  M02 = M + N ei and M01 = rm M + N ei, as in Worked Examples to Eurocode 2, p. 136.
  Versions up to 0.6.1 scaled the imperfection and minimum moments of columns by rm
  ([#6](https://github.com/aich-live/aich-codecheck/issues/6)). The minimum eccentricity is now a uniform moment.
  See [column inputs](https://github.com/aich-live/aich-codecheck/blob/main/docs/member-inputs.md).
- Use C = 1.7 − M01/M02 with those moments in the slenderness limit, and M01/M02 = 1 for columns
  where the moment comes mainly from imperfection, as EN 1992-1-1 §5.8.3.1(1) requires. This
  includes a plane without an end moment. Versions up to 0.6.1 used the declared rm and could omit
  second-order moments ([#5](https://github.com/aich-live/aich-codecheck/issues/5)).
- Columns with rm below 1 report equal or higher utilisation and lower `limit` values. Reinforced
  walls with rm below 1 can change in both directions: walls with l0 above 4 m and e up to l0/400
  can report less, because 0.6.1 used M01 = M02 there. Results with rm = 1 are unchanged.

## 0.6.1

- Fix the changelog link that stopped the 0.6.0 release build and decode reference output as UTF-8
  in the Windows tests. Member calculations are unchanged from the 0.6.0 tag.

## 0.6.0

- Add masonry compression, beam bearing and shear, braced concrete walls and strip footings.
  See [inputs, calculation references and limits](https://github.com/aich-live/aich-codecheck/blob/main/docs/walls.md).
  A wall under a beam needs the mid-height force on the strip below it.
- Rust callers using Action literals must add masonry, wall and footing options.
  Exhaustive Member matches need the three new variants.
- Add worked checkpoints, adapter parity cases and a byte comparison against 0.5.0.

## 0.5.0

- Check class 4 CHS shear, torsion and interaction under EN 1993-1-6:2007 with nominal
  dimensions and restraint spacing. Rust callers constructing Steel literals should set
  the new `shell` field to `None` for existing inputs.

## 0.4.1

- Add tested Python and WebAssembly examples and an interactive steel beam calculator.
- Include the reference and license files in npm archives and attach checksums to releases.
- Keep member calculations unchanged.

## 0.4.0

All three inputs are opt-in. Existing JSON models retain their original calculation paths.
Rust callers constructing Column literals should set the new optional factor_a field to None.

- Class 4 CHS shear and torsion remain unsupported. The refusal now cites EN 1993-1-6 D.1.4.
- General lateral buckling accepts signed load heights on free-to-warp cantilevers.
- Elastic RHS and solid bars can select Table B.1 independently of lateral restraint.
- Concrete columns accept a separate slenderness limit factor A.

### Validation of the new inputs

The following derivations correspond to tests in `tests/member_inputs.rs`.

- `free_end` substitutes the computed positive root into the quadratic from
  [Andrade's method, Eq. 2](https://www.scielo.org.za/pdf/jsaice/v61n4/01.pdf#page=3).
  The synthetic coefficients exercise the equation only. They are not design recommendations.
- `elastic_b1` checks the zero-force limit and the elastic identity kzy = 0.8 kyy under compression.
  See [elastic interaction coefficients](https://wrap.warwick.ac.uk/id/eprint/153861/1/WRAP-stability-stainless-steel-I-section-beam-columns-elevated-temperatures-Kucukler-2021.pdf#page=11)
  and [SCI P374 on table selection](https://steelconstruction.info/upload/Wiki-Files/6/6b/SCI_P374.pdf#page=49).
- `independent_a` substitutes the section and load into 20ABC/√n with A fixed at 0.7,
  then varies creep. See [Concise Eurocode 2 §5.6.1.4](https://www.concretecentre.com/TCC/media/TCCMediaLibrary/Events/Online%20course/CCIP_Concise_EC2.pdf#page=38).
