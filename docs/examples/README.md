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
