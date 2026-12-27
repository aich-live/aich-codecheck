"""Detect both additions to and removals from the independent comparison.
Reading the expected set never changes the reference values or the tolerance.
"""
import csv
import sys
from collections import Counter
from pathlib import Path
from typing import Iterable, Mapping, NamedTuple

TABLE = Path(__file__).with_name("known.tsv")


class Key(NamedTuple):
    case: str
    station: int
    name: str
    clause: str
    present: str


def expected(path: Path) -> Counter[Key]:
    keys: Counter[Key] = Counter()
    with path.open(encoding="utf8", newline="") as stream:
        for row in csv.DictReader(stream, delimiter="\t"):
            key = Key(row["case"], int(row["station"]), row["name"], row["clause"], row["present"])
            if key in keys or key.present not in {"cli", "reference", "both"} or not row["reason"].strip():
                raise ValueError(f"Invalid comparison entry at {path.name}:{stream.line_num}")
            keys[key] += 1
    if not keys:
        raise ValueError(f"No comparison entries in {path.name}")
    return keys


def identity(row: Mapping[str, object]) -> Key:
    station = row["station"]
    if not isinstance(station, int):
        raise ValueError(f"Expected station number in {row['case']}")
    if row["kind"] == "utilisation_mismatch":
        side = "both"
    elif row["kind"] == "missing_check" and row["in_cli"] != row["in_ref"]:
        side = "cli" if row["in_cli"] else "reference"
    else:
        raise ValueError(f"Unexpected disagreement in {row['case']}")
    return Key(str(row["case"]), station, str(row["name"]), str(row["clause"]), side)


def changed(rows: Iterable[Mapping[str, object]]) -> bool:
    known = expected(TABLE)
    actual = Counter(map(identity, rows))
    for label, changes in (("Unexpected", actual - known), ("Resolved", known - actual)):
        for key in sorted(changes.elements()):
            print(f"{label} disagreement: {key.case} station {key.station}, {key.name} "
                  f"({key.clause}, present in {key.present})", file=sys.stderr)
    return known != actual
