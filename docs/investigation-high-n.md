KB consulted: no relevant column example found.

# High axial load in conc_col_high_n

CONFIRMED on 5827677. The CLI passed at 0.85850. Changing only the demand gives
1.12056, consistent with the unchanged independent rectangular model. Applying the
corner reduction as well gives 1.47904. Both corrections matter.

## Nominal curvature

Use mm and N, fcd = 30/1.5 = 20 MPa and fyd = 500/1.15 = 434.783 MPa.
For the 300 × 400 section with four 490.87 mm² bars, n = 1 and ω = 0.35570.
Thus Kr = ω/(0.6 + ω) = 0.37219. Both slendernesses (34.64 and 46.19)
exceed 14.77. With creep 1.2, Kφ = 1 + 1.2(0.5 − λ/150) gives 1.32287 and 1.23050.
For effective depths 350 and 250, calculate

    M2 = N × (4000²/10) × Kr Kφ × (fyd/200000)/(0.45 d)

to get 26.096 and 33.983 kNm. The isolated member imperfection is 4000/400 = 10 mm,
adding 24 kNm on the selected axis. Try each direction separately and retain
the larger strain utilisation (§5.8.9(2)). Both trials here reach the same minimum
on both axes. The library takes rm as the signed ratio M01/M02.

    M02 = max(|M| + N ei, N max(h/30, 20 mm))
    M01 = rm M02
    M0e = max(0.6 M02 + 0.4 M01, 0.4 M02)
    MEd = max(M0e + M2, M02, M01 + 0.5 M2)

The [Concrete Centre braced-column guide][guide] gives the envelope.
[Lecture 8, page 16][lecture] shows the equivalent moment and a separate minimum
on the final demand. Attribution of the first-order floor to that lecture is REFUTED.
The library adopts the conservative first-order floor for §6.1(4).

[guide]: https://www.concretecentre.com/TCC/media/TCCMediaLibrary/Events/Online%20course/CCIP_EC2_Bridges.pdf#page=49
[lecture]: https://www.concretecentre.com/TCC/media/TCCMediaLibrary/Presentations/Lecture-8-Columns-jb-9-Nov-16.pdf#page=16

## Equilibrium

Here rm = 1, so M01 = M02 = M0e = 48 kNm. Demands are 74.096 and 81.983 kNm.
The old convention with simultaneous imperfections gave 65.096 and 57.983 kNm.

The inclined front tapers to the compressed corner. Take 18 MPa for concrete
including the concrete displaced by bars (§3.1.7(3)). At angle 1.160032 rad and
depth 405.963 mm the section balances 2400 kN with moments 50.097 and 55.430 kNm.
Each demand divided by the corresponding resistance gives 1.479 within rounding.
Uniform compression still permits 20 MPa and steel at 400 MPa, giving 3146.12 kN.
The separate axial utilisation of 0.763 cannot establish bending resistance.

## House columns

C24, 200 × 200 mm, four H12 bars at ±65 mm in each coordinate, fyk 500 MPa,
both effective depths 165 mm and lengths 2700 mm, creep 1, rm 1, My 5 kNm,
Mz zero, default annex. The issue leaves cover and creep unspecified.
Run the house_column test with output enabled to reproduce the governing ratios.

| N (kN) | 5827677 | Both fixes | Outcome |
|---:|---:|---:|---|
| 300 | 0.727 | 0.914 | pass → pass |
| 400 | 0.844 | 1.130 | pass → fail |
| 500 | 0.967 | 1.460 | pass → fail |
| 600 | 1.225 | 2.099 | fail → fail |
| 700 | 1.944 | 5.183 | fail → fail |
| 800 | 14.557 | no equilibrium | fail → fail |
| 900 | 1.106 | 1.106 | fail → fail |

At 800 kN the reduced block cannot balance N and the solver reports its failure
sentinel. At 900 kN the axial limit is exceeded and the solver skips bending.
The last ratio therefore measures axial overload only.
