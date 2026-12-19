# High axial load in conc_col_high_n

CONFIRMED at 8e0c74a. At 2,400 kN the two strain compatibility utilisations were
0.85850 (CLI) and 1.12639 (reference). The demand models differed.

## Nominal curvature

Use mm and N, fcd = 30/1.5 = 20 MPa and fyd = 500/1.15 = 434.783 MPa.
For the 300 × 400 section with four 490.87 mm² bars, n = 1 and ω = 0.35570.
Thus Kr = ω/(0.6 + ω) = 0.37219. Both slendernesses (34.64 and 46.19)
exceed 14.77. With creep 1.2, Kφ = 1 + 1.2(0.5 − λ/150) gives 1.32287 and 1.23050.
For effective depths 350 and 250, calculate

    M2 = N × (4000²/10) × Kr Kφ × (fyd/200000)/(0.45 d)

to get 26.096 and 33.983 kNm. The isolated member imperfection is 4000/400 = 10 mm,
adding 24 kNm per axis. Apply the 20 mm section minimum to the design eccentricity
(EN 1992-1-1 §§5.2, 5.8.8, 6.1 and the
[Concrete Centre guide](https://www.concretecentre.com/TCC/media/TCCMediaLibrary/Events/Online%20course/CCIP_EC2_Bridges.pdf#page=48)).

    My = max(48, 15 + 24 + 26.096) = 65.096 kNm
    Mz = max(48,  0 + 24 + 33.983) = 57.983 kNm

The old reference omitted ei, raised both first-order moments to 48 kNm and then added
M2 using π² instead of the adopted c = 10. This gives 74.44 and 82.43 kNm and changes
the direction of bending. The minimum is a floor on the final section demand.

## Check equilibrium by hand

Pure compression limits uniform strain to εc2 = 0.002, so steel reaches 400 MPa.
The axial limit is 20 × (120000 − 1963.48) + 400 × 1963.48 = 3146.12 kN.
For projected depth H and neutral depth x > H the strain profile pivots through
εc2 at depth (1 − 2/3.5)H. The extreme strain tends to 0.002 as x tends to infinity.
At x ≤ H the extreme strain is εcu2 = 0.0035. Both solvers implement this distinction.

Check the equilibrium point with compression direction (u,v) = (0.869740,0.493511)
and x = 394.337 mm. H = 300u + 400v = 458.326 mm, so the section still has a tension
corner. Remove a triangle from the opposite corner of the full rectangular block.
Its legs are w/u and w/v with w = H − 0.8x = 142.856 mm. The removed area is
23772.92 mm² with centroid (−150 + w/(3u), −200 + w/(3v)).
Thus concrete supplies 1924.542 kN, 49.215 kNm about y and 45.287 kNm about z.

For each bar take distance s = H/2 − uy − vz and stress 700(1 − s/x) MPa clipped
to ±434.783. Subtract 20 MPa where s ≤ 0.8x before multiplying by the bar area.
For (y,z) = (−100,−150), (−100,150), (100,−150), (100,150) the net forces
are 3.637, 122.827, 145.390 and 203.604 kN. Summing forces and moments gives
2400.000 kN, 75.825 kNm and 67.540 kNm. Both demand/capacity ratios equal 0.8585
within rounding. This confirms the CLI result for the stated model.

## Status: open

This confirms the section solver, not the demand. The check uses the library's own demand,
with the §6.1(4) floor on the total design moment. The Concrete Centre presentation applies
the floor to the first-order moment before the second-order moment is added; with that
placement the reference gives 1.121 and the case fails. The placement stays an open
difference (D10) until a source settles it.
