"""Run the Python example shared with the documentation.
Compare the complete output including its final newline.
"""
from pathlib import Path
import re
import subprocess
import sys
import unittest


class Examples(unittest.TestCase):
    def test_readme(self) -> None:
        readme = Path("README.md").read_text(encoding="utf8")
        pairs = re.findall(r"^```python\n(.*?)^```\n\n```plaintext\n(.*?)^```$", readme, re.M | re.S)
        self.assertEqual(len(pairs), 1)
        self.assertEqual(readme.count("```python"), len(pairs))
        for code, expected in pairs:
            output = subprocess.check_output([sys.executable, "-c", code], text=True)
            self.assertEqual(output, expected)
