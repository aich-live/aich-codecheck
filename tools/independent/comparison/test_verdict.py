"""Exercise the validator exit status with a fixed CLI comparison result.
No release binary or changes to the stored table are required.
"""
import csv
import io
import sys
import unittest
from contextlib import redirect_stderr, redirect_stdout
from pathlib import Path
from unittest.mock import patch

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
import validate


def baseline() -> list[dict[str, object]]:
    with (HERE / "known.tsv").open(encoding="utf8", newline="") as stream:
        entries = list(csv.DictReader(stream, delimiter="\t"))
    return [dict(case=row["case"], station=int(row["station"]), name=row["name"], clause=row["clause"],
                 kind="missing_check" if row["present"] == "cli" else "utilisation_mismatch",
                 in_cli=True, in_ref=row["present"] == "both") for row in entries]


def verdict(rows: list[dict[str, object]]) -> tuple[int, str]:
    output = io.StringIO()
    result = dict(status="ok", comparisons=[], disagreements=rows)

    def empty() -> list[object]:
        return []

    with patch.multiple(validate, find_binary=lambda: Path("fixture"), build_steel_cases=lambda: [{}],
                        build_concrete_cases=empty, build_timber_cases=empty, get_worked_examples=empty,
                        build_error_cases=empty, compare_columns=lambda cases: None,
                        compare_case=lambda *args, **kwargs: result), patch.object(sys, "argv", ["validate.py"]):
        with redirect_stdout(output), redirect_stderr(output):
            status = validate.main()
    return status, output.getvalue()


class Verdict(unittest.TestCase):
    def test_exact_list_in_any_order(self) -> None:
        rows = baseline()
        self.assertEqual(len(rows), 130)
        self.assertEqual(verdict(rows[::-1])[0], 0)

    def test_unexpected_and_resolved_are_both_reported(self) -> None:
        rows = baseline()
        changed = [dict(rows[0], case="new_case"), *rows[1:]]
        status, text = verdict(changed)
        self.assertNotEqual(status, 0)
        self.assertIn("Unexpected", text)
        self.assertIn("Resolved", text)
        self.assertIn("new_case", text)

    def test_resolution_alone_fails(self) -> None:
        self.assertNotEqual(verdict(baseline()[1:])[0], 0)

    def test_duplicate_is_an_extra_occurrence(self) -> None:
        rows = baseline()
        self.assertNotEqual(verdict(rows + rows[:1])[0], 0)

    def test_missing_side_matters(self) -> None:
        rows = baseline()
        missing = next(row for row in rows if row["kind"] == "missing_check")
        missing.update(in_cli=False, in_ref=True)
        self.assertNotEqual(verdict(rows)[0], 0)
