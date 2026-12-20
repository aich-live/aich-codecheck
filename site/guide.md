# Guide

## Model one member

Choose steel (EN 1993-1-1:2005), reinforced concrete (EN 1992-1-1:2004)
or timber (EN 1995-1-1:2004). Use the adopted national annex to set partial factors.
Enter lengths in mm, areas in mm², section moduli in mm³, inertias in mm⁴ and strengths in MPa.

## Assemble a load case

For each station, supply forces in N and moments in N mm acting together.
Positive axial force means compression. In the [beam example](./examples.md),
the support carries maximum shear while the centre carries maximum bending.
Combining both maxima at one station would describe a different loading condition.

## Read the report

Compare each utilisation with 1. A value above 1 fails the check.
Use the governing index to look up the critical station and clause in the [report](./api.md).

## Limits

<!--@include: ../README.md#limits-->
