#!/usr/bin/env bash
# Run the release checks in an isolated interpreter environment.
# Requires the wasm32 target, Cargo and Node. A shell without login may not have npm in its path.
set -euo pipefail
command -v npm >/dev/null || { echo "npm is not in the path" >&2; exit 1; }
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
version=$(awk '/^name = "wasm-bindgen"$/ {getline; print $3; exit}' Cargo.lock | tr -d '"')
test -n "$version"
if [[ $(wasm-bindgen --version 2>/dev/null || true) != "wasm-bindgen $version" ]]; then
    cargo install wasm-bindgen-cli --locked --version "=$version" --bin wasm-bindgen \
        --root "$CARGO_TARGET_DIR/binding-tools"
    hash -r
fi
npm --prefix wasm run build
npm --prefix wasm test
python tools/validation/grid.py
python tools/validation/worked.py
python tools/independent/sections.py
