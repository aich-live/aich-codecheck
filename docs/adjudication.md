# Independent validation adjudication

The baseline at c1c1c54 produced 160 disagreements across 1,729 comparisons in 155 cases.
The historical rerun at tolerance 0.0001 gave 75 numerical differences and 30 additional
library rows. All nine invalid inputs were rejected. See the [current run](../tools/independent/REPORT.md).

Counts below partition each run by cause. Δ is library minus reference utilisation.
Positive values are conservative relative to the reference for comparable checks.
A higher index need not change the failure surface. EC2, EC3 and EC5 denote EN 1992-1-1,
EN 1993-1-1 and EN 1995-1-1 respectively, using the first-generation clauses.

| Group | Before | After | Verdict and effect |
|---|---:|---:|---|
| D1 linked shear | 3 | 3 | Retain non-prestressed branch, Δ −0.22603 to +0.11018 |
| D2 class 4 tension | 4 | 0 | Fix conservative area, maximum Δ +0.05216 |
| D3 solid grades | 30 | 0 | Update edition, Δ −0.06517 to +0.00905 |
| D4 GL28h | 6 | 0 | Fix unsafe tension, maximum absolute Δ 0.000497 |
| D5 high shear | 6 | 0 | Normalize by remaining resistance, maximum Δ +0.06033 |
| D6 bending | 25 | 0 | Separate biaxial sum, maximum Δ +0.30338 |
| D7 circular plastic | 2 | 0 | Normalize resultant, maximum Δ +0.21902 |
| D8 timber shear | 19 | 0 | Remove conservative scalar sum, maximum Δ +0.11394 |
| D9 effective modulus | 6 | 6 | Retain gross extreme distance, maximum Δ +0.01838 |
| D10 column moments | 6 | 6 | Historical final floor, superseded below |
| D11 transverse loads | 49 | 49 | Retain current coefficients, maximum Δ +0.04161 |
| Half shear boundary | 1 | 1 | Retain plastic check, Δ −0.75864 |
| Hollow torsion | 3 | 10 | Replace both sums, Δ −0.30000 to +0.31943 |
| Additional rows | 0 | 30 | Reference omits separate checks, no numerical comparator |
| Total | 160 | 105 | No unclassified differences |

## Concrete

**D1 — REFUTED for the supported model.** EC2 §6.2.3(3) Note 3 specifies unity for
non-prestressed structures. The input provides external axial force and passive bars.
It has no prestress model. The reference applies (6.11aN–cN) to every positive
x = N/(Ac fcd). Its factor rises as 1+x, levels at 1.25 and falls as 2.5(1−x)
above 0.5. Unity crosses that last branch at **0.6**, not 0.5.
The linked shear row correctly checks V/min(Vs,Vmax) from (6.8) and (6.9).
In conc_linked_cot2.5 stations 1–3, unity gives 0.67808 throughout versus
0.58963, 0.56790 and 0.90410. The last difference would be unsafe if the variable
branch applied. Do not use this model for prestressed members.

**D10 — first-order floor resolved.** The reference remains unchanged. The library
now applies the minimum to M02 on both axes, tests imperfections in separate planes
and takes the governing braced-column envelope. The validator checks both M02 values
against the independent first-order calculation, removing the imperfection on the
unselected axis subject to the same minimum. For rm = 1 it also checks the totals.
See [high axial load](investigation-high-n.md) for sources and the house-column sweep.

The independent rectangular calculation retains full stress, simultaneous imperfections
and its original M02 + M2 demand. Differences in final utilisation persist when the
§3.1.7(3) corner reduction or the end-moment envelope changes the result.
At 2400 kN the old block gives 1.121 with corrected demand. The reduced block gives
1.479. Independent parabola–rectangle integration gives 1.241 at the same demand.

## Steel

**D2 — CONFIRMED.** EC3 §6.2.3 (6.5–7) compares gross yielding with net fracture.
The old compression-effective area penalized tension twice in the count, once each in
axial and combined for each of two sections. Use gross A for tension and validate net area
against A. Compression and bending retain effective properties.

**D5 and D6 — CONFIRMED reporting errors.** EC3 §6.2.5 (6.12–15) checks each bending
direction. Report max(y,z), retaining n+y+z for elastic §6.2.9 interaction.
Sections 6.2.8 (6.29) and 6.2.10 reduce yield strength in the shear area. The model
conservatively reduces the whole section. For shear ratio s above half, use
ρ=(2s−1)² and divide normal utilisation by 1−ρ. Adding ρ gave the same limit
below exhaustion but exaggerated passing indices, e.g. 0.39000 versus 0.32967.
A positive demand at zero residual capacity saturates at the maximum finite ratio.
The independent reference agrees with both revised measures.

**D7 — CONFIRMED metric difference.** EC3 §6.2.9.1 (6.41) uses reduced moment resistances.
For equal circular moduli and quadratic interaction, report the resultant ratio
hypot(y,z)/(1−n) using the documented conservative linear reduction. The former
n+hypot(y,z) had the same pass boundary but gave 0.59326 versus 0.37425 in steel_CHS_c1.
Here n uses plastic yield force. Net fracture has its own axial check.

**Half shear — REFUTED reference branch.** In steel_bnd_plastic_high_n_and_v05 station 0,
the input is half the plastic resistance. The reference computes ρ≈4.93e−32 from
floating-point evaluation and switches to elastic addition (0.80362). At equality the
reduction is zero. Retain the compact section and (6.41) interaction (0.04498).
The reference index is higher. Both pass and neither tolerance nor threshold changed.

**Hollow torsion — both original readings incomplete.** The old library added n+y+z+v+t.
The reference adds t to the normal ratio reduced using v alone. EC3 §6.2.7(9)
(6.25,6.28) reduces available shear resistance by the factor 1−t for hollow sections.
Use s=v/(1−t) also in §6.2.8(4). The normal row excludes torque. Check elastic yield
separately under §6.2.1(5) (6.1) with hypot(n+y+z,v+t), assuming peak wall shear areas
and conservatively coincident magnitudes. Seven low-shear normal rows are 0.25–0.30
below the reference. Three high-shear rows exceed it by 0.23810–0.31943.
For steel_RHS_c4 station 2 the old conservative 1.37426 becomes 1.08403.
The reference gives an unsafe 0.76460.

The validator reports ten additional rows each for elastic stress (0.39051–1.01731),
shear with torsion (0–0.875) and unreduced axial and bending under high shear
(0.30–0.85). Each is present only in the library. These are the 30 missing checks.

**D9 — CONFIRMED conservative envelope.** EN 1993-1-5 §§4.3–4.4 and EC3 §6.2.5
require consideration of the critical fibre. Under minor bending the tension tip
remains at b/2. The reference divides reduced inertia by b/2 minus the removed strip,
overestimating resistance relative to the gross extreme distance. Retain b/2 with
the uniform compression envelope. Both class 4 I cases at station 3 differ in
combined (up to 0.01768) and (6.61) and (6.62) (up to 0.01838 each).

**D11 — CONFIRMED coefficient choice.** EC3 §6.3.2 (6.55–57) uses elastic critical
moment without fixing transverse coefficients. The reference uses legacy Annex F
pairs 1.132/0.459 and 1.365/0.553 for distributed and midpoint loads. Keep SN003a
Table 3.2 pairs 1.127/0.454 and 1.348/0.630 for fork supports. The resulting χLT
changes 17 lateral rows and 16 each under (6.61) and (6.62). Maximum increases are
0.04161, 0.03537 and 0.04161 respectively. This is conservative in the sampled loads.
Input critical moments and uniform moments agree.

## Timber

**D3 and D4 — CONFIRMED.** EC5 §2.4.1 (2.14) scales characteristic strengths by
kmod/γM. Adopt EN 338:2016 Table 1 in place of the older solid values.
C16 tension changes from 10 to 8.5 MPa, correcting 17.65% excess capacity.
C24 and C30 tension increase from 14 to 14.5 and 18 to 19 MPa respectively.
C30 compression increases from 23 to 24 MPa. These last three changes remove
conservatism. EN 14080:2013 Table 4 gives GL28h tension 22.3 MPa in place of
22.4, correcting 0.45% excess capacity. All revised inputs agree with the reference.
The changes affect 16 parallel and 16 combined rows under §§6.1.2, 6.1.4, 6.2.3
and 6.2.4. Three §6.3.2 and one §6.3.3 stability ratios decrease by up to 0.00408.

**D8 — CONFIRMED conservative approximation.** EC5 §6.1.7 (6.13) checks shear stress.
For the rectangular model the two orthogonal stresses peak at the centre.
Use their vector norm as in the reference. Summing magnitudes overstated demand
by up to √2 in principle and by 0.11394 utilisation in the sample.

## Verification changes

The grid retains all cases and adds 360 comparisons for the separate normal check.
Worked example T9 retains the published 0.82 check by restoring the 14 MPa axial term
after checking the 14.5 MPa calculation independently (0.794833816 versus 0.820216936).
The steel example digest changes from 6269912527514031362 to 5844372156617061949
for the specific combined clause and removal of inactive ρ. The timber digest changes
from 16558294105353715081 to 8809207559669117043 for sign-specific clause identifiers.
The concrete digest remains unchanged.
