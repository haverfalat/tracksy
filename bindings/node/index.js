import { existsSync } from "node:fs";
import { createRequire } from "node:module";
import { fileURLToPath } from "node:url";
import { dirname, join } from "node:path";

const require = createRequire(import.meta.url);
const dir = dirname(fileURLToPath(import.meta.url));

function binaryName() {
  if (process.platform === "win32" && process.arch === "x64") {
    return "tracksy.win32-x64-msvc.node";
  }
  if (process.platform === "darwin" && process.arch === "arm64") {
    return "tracksy.darwin-arm64.node";
  }
  if (process.platform === "darwin" && process.arch === "x64") {
    return "tracksy.darwin-x64.node";
  }
  if (process.platform === "linux" && process.arch === "x64") {
    return "tracksy.linux-x64-gnu.node";
  }
  return "tracksy.node";
}

const candidate = join(dir, binaryName());
const fallback = join(dir, "tracksy.node");
const target = existsSync(candidate) ? candidate : fallback;

const { Tracksy } = require(target);

export { Tracksy };
