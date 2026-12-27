// Exercise the web module with explicit bytes.
// Compare the complete report to the native CLI.
import assert from "node:assert/strict";
import {execFileSync} from "node:child_process";
import {readFileSync} from "node:fs";
import test from "node:test";
import init, {check} from "./pkg/check.js";

await init({module_or_path: readFileSync("pkg/check_bg.wasm")});
const root = process.env.CARGO_TARGET_DIR ?? "../target";
for (const name of ["steel", "concrete", "column", "timber", "slab", "pad",
                    "masonry", "masonry-wind", "wall", "double-curvature", "plain-wall", "footing", "plain-footing"]) {
    test(name, () => {
        const input = readFileSync(`../docs/examples/${name}.json`, "utf8");
        const native = execFileSync(`${root}/release/aich-codecheck`, {input, encoding: "utf8"});
        assert.equal(check(input), native.trim());
    });
}
test("invalid", () => assert.throws(() => check("{}")));
