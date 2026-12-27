"""Compare the extension with the release driver.
Run from the workspace root after installing the wheel.
"""
from pathlib import Path
import os
import subprocess
import sys
import unittest

import aich_codecheck


class Binding(unittest.TestCase):
    def compare(self, name: str) -> None:
        source = Path(f"docs/examples/{name}.json").read_text(encoding="utf8")
        suffix = ".exe" if sys.platform == "win32" else ""
        root = Path(os.environ.get("CARGO_TARGET_DIR", "target"))
        expected = subprocess.check_output(
            [root / f"release/aich-codecheck{suffix}"], input=source, encoding="utf8"
        ).strip()
        self.assertEqual(expected, aich_codecheck.check(source))

    def test_steel(self) -> None:
        self.compare("steel")

    def test_concrete(self) -> None:
        self.compare("concrete")

    def test_column(self) -> None:
        self.compare("column")

    def test_timber(self) -> None:
        self.compare("timber")

    def test_slab(self) -> None:
        self.compare("slab")

    def test_pad(self) -> None:
        self.compare("pad")

    def test_walls(self) -> None:
        for name in ("masonry", "masonry-wind", "wall", "double-curvature", "plain-wall", "footing", "plain-footing"):
            with self.subTest(name=name):
                self.compare(name)

    def test_invalid(self) -> None:
        with self.assertRaises(ValueError):
            aich_codecheck.check("{}")
