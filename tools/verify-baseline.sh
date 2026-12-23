#!/usr/bin/env bash
# Run on the release host with the shared absolute target directory.
# Keep both sets of reports for inspection if any comparison fails.
set -euo pipefail
cd "$(dirname "$0")/.."
baseline=4e4fe176efae5e16e008311d942d05be0212fd38 # 0.6.1
echo "Baseline $baseline"
git rev-parse HEAD
[[ ${CARGO_TARGET_DIR:?shared target required} = /* ]]
out=$(mktemp -d)
echo "Comparison files in $out"
git archive "$baseline" Cargo.toml Cargo.lock src python wasm | tar -x -C "$out"
# A shared target can leave the baseline build in place when the checkout has older timestamps.
CARGO_TARGET_DIR="$out/target" cargo build --manifest-path "$out/Cargo.toml" --release --locked
before="$out/target/release/aich-codecheck"
driver="$CARGO_TARGET_DIR/release/aich-codecheck"
cases=(steel concrete timber slab pad masonry wall plain-wall footing plain-footing)
for name in "${cases[@]}"; do
    "$before" < "docs/examples/$name.json" > "$out/$name.before"
done
bash tools/verify.sh
for name in "${cases[@]}"; do
    "$driver" < "docs/examples/$name.json" > "$out/$name.after"
    cmp "$out/$name.before" "$out/$name.after"
    echo "$name byte-identical"
done
python3 tools/validation/baseline.py "$before" "$driver"
