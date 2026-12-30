// Compiles the Rust engine to WebAssembly and copies it into the web app.
import { execFileSync } from "node:child_process";
import { copyFileSync } from "node:fs";
import { join } from "node:path";

const root = join(import.meta.dirname, "..");
const target = "wasm32-unknown-unknown";

execFileSync("cargo", ["build", "--release", "--package", "engine-wasm", "--target", target], {
  cwd: root,
  stdio: "inherit",
});
copyFileSync(
  join(root, "target", target, "release/engine_wasm.wasm"),
  join(root, "apps/web/src/lib/engine/engine.wasm"),
);
