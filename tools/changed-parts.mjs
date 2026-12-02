#!/usr/bin/env node
// The parts of the workspace the uncommitted changes touch, for the per-commit check (tools/check.sh):
//
//   node tools/changed-parts.mjs crates      the Cargo packages to test, one per line, or `*` for all
//   node tools/changed-parts.mjs front-end   `yes` when the front end (app/, not app/src-tauri/) changed
//
// A changed crate brings every crate that depends on it, since its tests are where a change to a
// shared crate shows. The workspace's own Cargo files and the fixtures in testdata/ bring every crate.
// The changes are the working tree's and the index's against HEAD, new files included, whoever made
// them.

import { spawnSync } from "node:child_process";
import { dirname, relative } from "node:path";
import { fileURLToPath } from "node:url";

const ROOT = dirname(dirname(fileURLToPath(import.meta.url)));
const EVERY_CRATE = [/^Cargo\.(toml|lock)$/, /^testdata\//, /^\.cargo\//, /^rust-toolchain/];

function run(command, args) {
  const result = spawnSync(command, args, { cwd: ROOT, encoding: "utf8", maxBuffer: 64 * 1024 * 1024 });
  if (result.status !== 0) throw new Error(`${command} ${args.join(" ")} failed: ${result.stderr}`);
  return result.stdout;
}

function changedPaths() {
  return run("git", ["status", "--porcelain=v1", "-uall"])
    .split("\n")
    .filter((line) => line.length > 3)
    .flatMap((line) => line.slice(3).split(" -> "))
    .map((path) => path.replace(/^"|"$/g, ""));
}

// Each workspace package: its folder from the root, and the workspace packages it depends on.
function packages() {
  const metadata = JSON.parse(run("cargo", ["metadata", "--no-deps", "--format-version", "1"]));
  return metadata.packages.map((pkg) => ({
    name: pkg.name,
    folder: `${relative(ROOT, dirname(pkg.manifest_path)).split("\\").join("/")}/`,
    uses: pkg.dependencies.filter((dep) => dep.path).map((dep) => dep.name),
  }));
}

function crates(paths) {
  if (paths.some((path) => EVERY_CRATE.some((pattern) => pattern.test(path)))) return ["*"];
  const all = packages();
  const chosen = new Set(all.filter((pkg) => paths.some((path) => path.startsWith(pkg.folder))).map((pkg) => pkg.name));
  for (let grew = true; grew; ) {
    grew = false;
    for (const pkg of all) {
      if (!chosen.has(pkg.name) && pkg.uses.some((name) => chosen.has(name))) {
        chosen.add(pkg.name);
        grew = true;
      }
    }
  }
  return [...chosen].sort();
}

const frontEnd = (paths) => paths.some((path) => path.startsWith("app/") && !path.startsWith("app/src-tauri/"));

const part = process.argv[2];
const paths = changedPaths();
if (part === "crates") {
  for (const name of crates(paths)) console.log(name);
} else if (part === "front-end") {
  console.log(frontEnd(paths) ? "yes" : "no");
} else {
  console.error("usage: node tools/changed-parts.mjs crates|front-end");
  process.exit(2);
}
