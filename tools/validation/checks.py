"""Compare individual report quantities against the scalar reference.
Run inside the verification environment after building the binding.
"""
import json
from math import isfinite
from pathlib import Path
from typing import TypedDict

import aich_codecheck

Model = dict[str, object]


class Row(TypedDict):
    clause: str
    utilisation: float
    values: dict[str, float]


stats: dict[str, list[float]] = {}


def member(name: str) -> Model:
    return json.loads(Path(f"docs/examples/{name}.json").read_text())["member"]


def report(m: Model, **actions: float) -> dict[str, Row]:
    request = json.dumps(dict(member=m, actions=[actions]))
    return {row['name']: row for row in json.loads(aich_codecheck.check(request))['checks']}


def compare(row: Row, **expected: float) -> None:
    for key, target in expected.items():
        found = row['utilisation'] if key == 'u' else row['values'][key]
        error = abs(found-target)/max(1., abs(target))
        if not isfinite(error) or error > 1e-8:
            raise ValueError((row, key, target, error))
        stats.setdefault(row['clause'], []).append(error)
