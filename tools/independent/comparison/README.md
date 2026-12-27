# Independent comparison baseline

Run `cargo build --release --locked` and `python3 tools/independent/validate.py` at the repository root.
The run covers 161 cases, including 18 worked examples. At the default tolerance of 0.0001 it
compares 1,837 pairs and finds 100 differing pairs and 30 checks present only in the CLI.

[The table](known.tsv) lists each discrepancy by case, zero-based station, check, clause and
which implementations returned a row. Its reason codes group the calculation differences below.
See the [adjudication](../../../docs/adjudication.md) for the original comparisons.

| Reason | Count | Source of the difference |
|---|---:|---|
| additional | 30 | The reference omits separate checks for elastic stress, shear with torsion and unreduced axial and bending interaction. |
| boundary | 1 | At half shear a rounding residual sends the reference to its reduced elastic branch. |
| torsion | 10 | The reference adds a torque ratio. The CLI reduces the available shear resistance. |
| modulus | 6 | The two class 4 I sections use different extreme distances for the minor-axis modulus. |
| lateral | 49 | Different transverse load coefficients change the critical moment and both interaction checks. |
| linked | 3 | The reference varies the shear compression factor with axial load. The CLI uses unity for these members. |
| curve | 18 | The CLI uses the parabola-rectangle law in uniaxial compression without a column model. The reference uses a rectangular block. |
| crossing | 1 | The rectangular block crosses the compression bars. The two depth searches select different equilibrium roots. |
| column | 12 | The reference applies imperfections on both axes and adds the full curvature moment. The CLI takes the governing trial and reduces stress on inclined partial blocks. |

The exit status is nonzero if a key appears, disappears, changes side or occurs an extra time.
Changes in the numerical size of a difference that remains above tolerance keep the same key.
Use `--json-out results.json` to inspect the measured values. A custom `--tol` also compares
against this same table. The existing CLI error, invalid input and protected case checks still apply.

Review both results before editing the table. A resolved row needs removal after review.
The validator never rewrites the table. Run the exit-status tests without building a binary
with `python3 -B -m unittest discover -s tools/independent/comparison -v`.
