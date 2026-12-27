# Reference calculations

Use N, mm and MPa. Each file contains one station. Values below are calculated from the
specified properties and rounded only for display.

## Gross tension, steel.json

1. EN 1993-1-1 §5.5. At 235 MPa the material scaling factor is sqrt(235/235) = 1.
   The outstand ratio 9 and compressed web ratio 33 meet the class 1 bounds exactly.
   The compression classification is informational here.
2. §6.2.3. There are no holes. The design yield force is 4000 × 235 / 1 = 940000 N.
3. The action is tensile. Use its magnitude 470000 N. There is no member compression,
   moment or shear. The combined check therefore ties the tension check at 470000/940000 = 0.5.

## Major-axis bending, timber.json

1. EN 1995-1-1 §2.4.1. Medium duration in service class 1 gives 0.8.
   Design strength is 24 × 0.8 / 1.3 = 14.76923077 MPa.
2. §6.1.6. Section modulus is 100 × 300² / 6 = 1500000 mm³.
   Design stress is 12000000 / 1500000 = 8 MPa. The ratio is 8 / 14.76923077 = 0.54166667.
3. §6.3.3. Elastic critical stress is 0.78 × 100² × 7400 / (300 × 1500) = 128.266667 MPa.
   Relative slenderness is sqrt(24/128.266667) = 0.43256235. The reduction is 1.
   Axial and shear actions are zero. No other check increases the bending ratio.

## Linked beam, concrete.json

1. EN 1992-1-1 §§3.1, 3.2. Design strengths are 30 / 1.5 = 20 and
   500 / 1.15 = 434.782609 MPa. Each layer has 2 × 500 = 1000 mm².
2. §9.2.1.1. Mean tensile strength is 0.3 × 30^(2/3) = 2.89647 MPa.
   Required area is max(0.26 × 2.89647 / 500, 0.0013) × 300 × 450 = 203.332 mm².
   Maximum area is 0.04 × 300 × 500 = 6000 mm². The larger ratio is 0.203332.
3. §6.1. Assume yielding bottom steel and elastic top steel. For neutral depth x,
   the block force is 20 × 300 × 0.8x = 4800x. The top layer lies 50 mm from the face.
   Its net force after deducting displaced concrete is 1000 × (700 × (1 − 50/x) − 20).
   Equating their sum to 434782.609 gives 4800x² + 245217.391x − 35000000 = 0.
   The positive root is 63.5864 mm. The block extends 50.8691 mm. Top stress is
   149.568 MPa and bottom trial stress magnitude is 700 × (450/63.5864 − 1) > 434.783 MPa.
4. Taking moments about the bottom layer gives 305214.74 × (450 − 0.4 × 63.5864)
   + 129567.87 × 400 = 181410777 N mm. The bending ratio is 50000000 / 181410777 = 0.27562.
5. §9.2.2. Minimum link area per length is 0.08 × sqrt(30) × 300 / 500 = 0.262907.
   Dividing by 0.5 gives 0.525814.
6. §6.2.3. Lever arm is 0.9 × 450 = 405 mm. Link resistance is
   0.5 × 405 × 434.782609 × 2 = 176086.957 N. Strut resistance is
   300 × 405 × 0.6 × (1 − 30/250) × 20 / (2 + 1/2) = 513216 N.
   The lower resistance controls. The ratio is 120000 / 176086.957 = 0.68148148.

For the single-layer variant in the tests, remove the top layer. The block depth becomes
434782.609 / (20 × 300) = 72.46377 mm. The neutral depth is 72.46377 / 0.8 = 90.57971 mm.
The bottom trial stress is 700 × (450 / 90.57971 − 1) > 434.783 MPa.
The moment is 434782.609 × (450 − 72.46377 / 2) = 179899181 N mm.

## Lightly bent column, column.json

1. EN 1992-1-1 §3.1. Design strengths are 24 / 1.5 = 16 and 500 / 1.15 = 434.782609 MPa.
   Relative force is 350000 / 640000 = 0.546875 and ω is 452.4 × 434.782609 / 640000 = 0.307337.
2. §5.2. The imperfection is 4000 / 400 = 10 mm. The end moment of 1 kNm is below
   350 × 0.010 = 3.5 kNm in plane y and zero in plane z.
3. §5.8.3.1. Both planes therefore take rm = 1 in place of the declared −1. With
   A = 1 / 1.2 the limit is 20 × 0.833333 × sqrt(1 + 2ω) × 0.7 / sqrt(0.546875) = 20.047.
   Slenderness is 4000 × sqrt(12) / 200 = 69.282, so second-order moments apply.
   The declared ratio would give a limit of 77.323 and omit them.
4. §5.8.8. Kr is (1.307337 − 0.546875) / 0.907337 = 0.838125 and
   Kφ is 1 + 0.35 + 24/200 − 69.282/150 = 1.008120. Curvature is
   0.844931 × 434.782609 / (200000 × 0.45 × 165) = 2.47382e-5 per mm.
   The second-order moment is 350000 × 2.47382e-5 × 4000² / 10 = 13.8534 kNm in each plane.
5. §5.8.8.2. In plane z both end moments are 350 × 0.010 = 3.5 kNm. The uniform minimum of
   350 × 0.020 = 7 kNm governs M0e, so the total is 20.8533 kNm.
   Plane y has no imperfection in this trial. Its end moments are 1 and −1 kNm, so M0e is
   max(0.6 − 0.4, 0.4) × 1 = 0.4 kNm and the total 14.2533 kNm.

## Masonry piece under wind, masonry-wind.json

1. EN 1996-1-1 §2.4.1. Design strength is 2.5 / 2.7 = 0.925926 MPa, so A fd is 200 × 3000 × 0.925926 = 555556 N.
   Slenderness is 2800/200 × sqrt(2.5/2500) = 0.442719 and the initial eccentricity 2800/450 = 6.222 mm.
2. §6.1.2.2, facing wall. The governing section is 1073.33 mm below the roof, x = 0.383333 of the height.
   The wind moment is 0.0006 × 4000 × 2800² / 2 × x (1 − x) = 2223947 N mm and the roof load adds
   32000 × 20 × (1 − x) = 394667, together 2618613 N mm.
   The force is 32000 + 30240 x = 43592 N and the eccentricity 60.071 mm.
3. Annex G carries that force at 78.775 mm: u is (0.442719 − 0.063) / (0.73 − 1.17 × 0.393877) = 1.410734
   and Φ is (1 − 0.787754) × exp(−u²/2) = 0.078465 = 43592/555556. Creep of 0.002 × 1.5 × 2800/200 ×
   sqrt(200 em) takes 5.098 mm of it, where em is 73.677 mm. The use is 60.071 / (73.677 − 6.222) = 0.890536.
4. Overturning. The governing section is 1166.67 mm below the roof, with 32000 + 30240 × 0.416667 = 44600 N.
   The moment in the plane is 12000 × 1166.67 = 14000000 N mm and the eccentricity 313.901 mm. Across the wall
   the eccentricity is 59.641 + 6.222 + 4.820 = 70.684 mm with creep and the factor 0.142740. The use is
   44600 / (0.142740 × 555556) + 2 × 313.901 / 3000 = 0.562422 + 0.209268 = 0.771689.
5. §6.2, shear. The joint below the roof carries the least weight, 32000 N, and stays pressed over its whole
   length. The stress is 32000 / (200 × 3000) = 0.053333 MPa and the strength 0.2 + 0.4 × 0.053333 =
   0.221333 MPa. The ratio is 12000 × 2.5 / (0.221333 × 200 × 3000) = 0.225904.
6. At the base the eccentricity is 12000 × 2800 / 62240 = 539.846 mm and the pressed length
   3 × (1500 − 539.846) = 2880.463 mm. The joint opens. Under the characteristic forces it stays closed,
   8000 × 2800 / 62240 = 359.897 mm against 3000/6, so the bond counts. The strength is
   0.2 + 0.4 × 62240 / (200 × 2880.463) = 0.243215 MPa and the ratio 0.214110, below the one at the roof.
7. Sliding across. Below the roof the shear is 0.0006 × 4000 × 2800 / 2 + 32000 × 20 / 2800 = 3588.571 N. The
   eccentricity of 20 mm leaves the whole thickness pressed. The resistance is
   (0.2/1.5 × 200 × 3000 + 0.6/1.5 × 32000) / 2.5 = 37120 N and the ratio 0.096675.

## Slender wall in double curvature, double-curvature.json

1. EN 1992-1-1 §3.1. Design strengths are 30 / 1.5 = 20 and 500 / 1.15 = 434.782609 MPa.
   Relative force is 2000000 / 4000000 = 0.5 and ω is 1600 × 434.782609 / 4000000 = 0.173913.
2. §5.2. The end moments from analysis are 2000 × 0.040 = 80 and −80 kNm. The imperfection is
   3800 / 400 = 9.5 mm and adds 19 kNm, so M02 is 99 and M01 is −61 kNm.
3. §5.8.3.1. C is 1.7 + 61/99 = 2.316162. With A = 1 / 1.3 the limit is
   20 × 0.769231 × sqrt(1 + 2ω) × 2.316162 / sqrt(0.5) = 58.504.
   Slenderness is 3800 × sqrt(12) / 200 = 65.818, so second-order moments apply.
4. §5.8.8. Kr is (1.173913 − 0.5) / 0.773913 = 0.870787 and
   Kφ is 1 + 1.5 × (0.35 + 30/200 − 65.818/150) = 1.091821. Curvature is
   0.950743 × 434.782609 / (200000 × 0.45 × 160) = 2.87060e-5 per mm.
   The second-order moment is 2000000 × 2.87060e-5 × 3800² / 10 = 82.903 kNm.
5. §5.8.8.2. At mid-height the uniform minimum of 2000 × 0.020 = 40 kNm governs M0e, giving 122.903 kNm.
   The far end has 80 + 19 + 82.903/2 = 140.451 kNm and governs. The section check gives 1.082, so the
   wall fails. Mid-height alone would give 0.947.
