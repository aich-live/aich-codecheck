KB consulted: no relevant column example found.

# High axial load in conc_col_high_n

CONFIRMED on e669fd4. Both planes received the minimum in each trial. This gave
1.479 at 2400 kN and 1.130 for the house at 400 kN. The corrected ratios are
1.285 and 1.024 respectively.

## Nominal curvature

Use mm and N, fcd = 30/1.5 = 20 MPa and fyd = 500/1.15 = 434.783 MPa.
For the 300 × 400 section with four 490.87 mm² bars, n = 1 and ω = 0.35570.
Thus Kr = ω/(0.6 + ω) = 0.37219. Both slendernesses (34.64 and 46.19)
exceed 14.77. With creep 1.2, Kφ = 1 + 1.2(0.5 − λ/150) gives 1.32287 and 1.23050.
For effective depths 350 and 250, calculate

    M2 = N × (4000²/10) × Kr Kφ × (fyd/200000)/(0.45 d)

to get 26.096 and 33.983 kNm. The isolated member imperfection is 4000/400 = 10 mm,
adding 24 kNm on the selected axis. Try each direction separately and retain
the larger strain utilisation (§5.8.9(2)). Only the selected axis receives the minimum.
The orthogonal plane uses M02 = |M| without ei or the minimum and retains its own M2.
The library takes rm as the signed ratio of the end moments without imperfections.

    M02 = |M| + N ei
    M01 = rm |M| + N ei
    Mmin = N max(h/30, 20 mm)
    M0e = max(0.6 M02 + 0.4 M01, 0.4 M02, Mmin)
    MEd = max(M0e + M2, M02, |rm M| + N ei + 0.5 M2)

The [Concrete Centre column guide][guide], p. 41 and Figure 4, gives the envelope. In double curvature
the far end moment, the adverse imperfection and 0.5 M2 act on the same side, so their magnitudes add.
The Concrete Centre, [Concise Eurocode 2][concise], CCIP-005, p. 35, places
minimum eccentricity after the imperfection in M02 and before adding M2.
The floor above applies to the selected plane only.

[concise]: https://www.concretecentre.com/Resources/Publications/Concise-Eurocode-2.aspx
[guide]: https://www.concretecentre.com/TCC/media/TCCMediaLibrary/Events/Online%20course/CCIP_HowToComp_Feb18.pdf#page=45

## Equilibrium

At rm = 1, the first-order pairs in kNm are (48, 0) and (15, 48).
Adding curvature gives (74.096, 33.983) and (41.096, 81.983). The second governs.
An inclined partial block uses 18 MPa including concrete displaced by bars.
Independent rectangular fibres give 1.285 and parabola–rectangle fibres give 1.063.
Uniform compression permits 20 MPa and steel at 400 MPa, giving 3146.12 kN.

## House columns

C24, 200 × 200 mm, four H12 bars at ±65 mm in each coordinate, fyk 500 MPa,
both effective depths 165 mm and lengths 2700 mm, creep 1, rm 1, My 5 kNm,
Mz zero, default annex. Run the house_column test with output enabled.

| N (kN) | e669fd4 | Corrected | Audit parabola–rectangle |
|---:|---:|---:|---:|
| 300 | 0.914 | 0.844 | 0.806 |
| 400 | 1.130 | 1.024 | 0.972 |
| 500 | 1.460 | 1.259 | 1.165 |
| 600 | 2.099 | 1.716 | 1.474 |
| 700 | 5.183 | 3.903 | 2.218 |
| 800 | No equilibrium | 11.563 | 10.651 |
| 900 | 1.106 | Axial limit | Above squash |

At 400 kN the governing first-order pair is (5, 8) kNm. Both planes add 7.436 kNm.
The two stress laws give different pass decisions here. The rectangular block governs
the library result.

## Full compression and reporting

The stress step from 0.9 fcd to fcd at full coverage leaves a gap in axial force.
Interpolating at one depth holds moment resistance constant for symmetric sections
while curvature demand falls. In the house sweep this lowered utilisation from
7.83 at 730 kN to 7.27 at 780 kN. Instead the interaction diagram uses a secant
from the last partial block (depth 1.25 projected spans) to a full block at twice
the projected span. Interpolate force, moments and reported depth together. This
is a numerical approximation for the transition. The endpoint is a modelling choice.
At 800 kN it gives a ratio 8.6% above the independent fibre result.
The full branch uses unreduced stress and approaches the axial row's squash load.

Keep N fixed to report the fraction of available bending resistance used at that
load. Scaling N and M together would answer a different load-path question.
At or above 813.72 kN for this column, bending resistance is zero. The governing
`axial limit` row represents unbounded utilisation with the maximum finite float.
The separate axial row still reports N/nr (1.106 at 900 kN).
