#!/usr/bin/env bash
# Run the release checks in an isolated interpreter environment.
# Requires the wasm32 target, binding generator and a JS runtime.
set -euo pipefail
git rev-parse HEAD
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/target}"
export PATH="$CARGO_TARGET_DIR/binding-tools/bin:$PATH"
cargo fmt --all --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --release --locked -- --test-threads=1
cargo test --release --locked -- --test-threads=8
cargo build --release --locked
python3 -m venv .venv
source .venv/bin/activate
python -m pip install -q maturin
maturin develop --locked --release -m python/Cargo.toml
python -m unittest discover -s python -v
npm --prefix wasm run build
npm --prefix wasm test
python tools/validation/grid.py
python tools/validation/worked.py
