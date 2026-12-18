"""CLI runner for invoking the compiled release binary with JSON input."""

import json
import os
import subprocess
import tempfile
from pathlib import Path
from typing import Any, Dict, Optional, Tuple


def find_binary() -> Path:
    """Locate the release binary without overriding CARGO_TARGET_DIR."""
    target_dir = os.environ.get("CARGO_TARGET_DIR")
    if target_dir:
        candidate = Path(target_dir) / "release" / "aich-codecheck"
        if candidate.is_file():
            return candidate
    repo_root = Path(__file__).resolve().parents[2]
    candidate = repo_root / "target" / "release" / "aich-codecheck"
    if candidate.is_file():
        return candidate
    raise FileNotFoundError(
        "Release binary not found; build with `cargo build --release` first."
    )


def run_cli(
    payload: Dict[str, Any],
    annex_file_data: Optional[Dict[str, Any]] = None,
    binary: Optional[Path] = None,
) -> Tuple[int, Optional[Dict[str, Any]], str]:
    """Run the CLI binary with JSON payload on stdin and optional annex file arg."""
    exe = binary or find_binary()
    cmd = [str(exe)]
    tmp_path = None
    try:
        if annex_file_data is not None:
            fd, tmp_path = tempfile.mkstemp(suffix=".json")
            with os.fdopen(fd, "w", encoding="utf-8") as fh:
                json.dump(annex_file_data, fh)
            cmd.append(tmp_path)
        proc = subprocess.run(
            cmd,
            input=json.dumps(payload),
            text=True,
            capture_output=True,
            check=False,
        )
        if proc.returncode == 0:
            return 0, json.loads(proc.stdout), proc.stderr.strip()
        return proc.returncode, None, proc.stderr.strip()
    finally:
        if tmp_path and os.path.exists(tmp_path):
            os.remove(tmp_path)
