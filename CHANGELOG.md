# Changelog

## Unreleased

- Take rm = 1 for columns in each plane where the first-order moment comes mainly from imperfection
  or the minimum eccentricity, as reinforced walls already do. This includes a plane without an end
  moment. See [column inputs](https://github.com/aich-live/aich-codecheck/blob/main/docs/member-inputs.md).
  - The slenderness limit follows EN 1992-1-1 §5.8.3.1(1). Versions up to 0.6.1 used the declared rm
    and could omit second-order moments ([#5](https://github.com/aich-live/aich-codecheck/issues/5)).
  - M01 equals M02 there. Versions up to 0.6.1 scaled the imperfection moment by the declared rm
    ([#6](https://github.com/aich-live/aich-codecheck/issues/6)).
  - Slender columns with rm below 1 can report higher utilisation. The reported `limit` falls in
    every such plane, also where no moment changes. Columns with rm = 1 or larger end moments in
    both planes are unchanged.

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
