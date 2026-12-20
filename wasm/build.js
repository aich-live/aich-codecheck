// Generate a browser module with asynchronous initialization.
// The workspace shares a single target directory.
import {execFileSync} from "node:child_process";
import {copyFileSync} from "node:fs";
import {join} from "node:path";

const root = process.env.CARGO_TARGET_DIR ?? "../target";
const binary = join(root, "wasm32-unknown-unknown/release/aich_codecheck_wasm.wasm");
execFileSync("wasm-bindgen", ["--target", "web", "--out-dir", "pkg", "--out-name", "check", binary]);
for (const file of ["README.md", "LICENSE-MIT", "LICENSE-APACHE", "NOTICE"]) {
    copyFileSync(join("..", file), file);
}
