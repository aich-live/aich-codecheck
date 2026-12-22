#!/usr/bin/env bash
# Run on the release host with the shared absolute target directory.
# Keep both sets of reports for inspection if any comparison fails.
set -euo pipefail
cd "$(dirname "$0")/.."
baseline=f93a8a40e37f16e34c1404f6e3620ee0f399a612
echo "Baseline $baseline"
git rev-parse HEAD
[[ ${CARGO_TARGET_DIR:?shared target required} = /* ]]
out=$(mktemp -d)
echo "Comparison files in $out"
git archive "$baseline" Cargo.toml Cargo.lock src python wasm | tar -x -C "$out"
cargo build --manifest-path "$out/Cargo.toml" --release --locked
driver="$CARGO_TARGET_DIR/release/aich-codecheck"
cases=(steel concrete timber slab pad)
for name in "${cases[@]}"; do
    "$driver" < "docs/examples/$name.json" > "$out/$name.before"
done
bash tools/verify.sh
for name in "${cases[@]}"; do
    "$driver" < "docs/examples/$name.json" > "$out/$name.after"
    cmp "$out/$name.before" "$out/$name.after"
    echo "$name byte-identical"
done
