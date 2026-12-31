#!/usr/bin/env node
// Coverage compare (code-rules.md, "Coverage is the measure"): records and compares the coverage
// baseline per language, tools/baselines/coverage.json.
//
// Rust: `cargo llvm-cov --workspace --json --summary-only`, lines/regions/functions per crate and in
// total. The instrumented build is large: the script honours CARGO_LLVM_COV_TARGET_DIR when it is set
// (setup.md says to point it at a drive with room).
// Front end: `vitest run --coverage` from `app/` (app/vitest.config.ts), lines/branches/functions
// over every `.ts` and `.svelte` file of `app/src`, a file no test loads counted as uncovered.
//
// Compare mode (default) fails when a compared number dropped by more than 0.1 point while more is left
// uncovered than before (tested code that is deleted lowers the percentage and uncovers nothing), or when a crate
// of the report, or the front end, is not in the baseline. The compared numbers are the Rust totals,
// every crate's figures and the front end's totals; the front end's per-file detail is recorded for
// reading only, since splitting a file changes it without changing the coverage. `--record` runs the
// same compare (a part not yet listed is added, not refused) and then writes this run's numbers, so
// the floor rises with the tests and never falls.

import { spawnSync } from "node:child_process";
import { mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync, existsSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, isAbsolute, join, relative } from "node:path";
import { fileURLToPath } from "node:url";

const ROOT = dirname(dirname(fileURLToPath(import.meta.url)));
const BASELINE_PATH = join(ROOT, "tools", "baselines", "coverage.json");
const TOLERANCE = 0.1;

// Crates holding test fixtures rather than product code: left out of the report and the totals.
const IGNORED_CRATES = new Set(["crates/testkit"]);

const RECORD = process.argv.includes("--record");

/** A covered/count pair as its percentage, with two decimals, and how many are not covered.*/
function figure(covered, count) {
  const pct = count === 0 ? 0 : Math.round((covered / count) * 10000) / 100;
  return { pct, uncovered: count - covered };
}

function repoPath(fileName) {
  const posix = fileName.split("\\").join("/");
  if (!isAbsolute(fileName)) return posix;
  return relative(ROOT, fileName).split("\\").join("/");
}

/** `crates/engine/src/rules.rs` → `crates/engine`; `app/src-tauri/src/lib.rs` → `app/src-tauri`.*/
function crateOf(repoPathName) {
  const parts = repoPathName.split("/");
  if (parts[0] === "crates") return `crates/${parts[1]}`;
  if (parts[0] === "app" && parts[1] === "src-tauri") return "app/src-tauri";
  return parts.slice(0, 2).join("/");
}

/** The linked programs and the app's library of earlier runs deleted: `cargo llvm-cov` counts each one it finds, so one of an
 * older version adds its code once more, as covered by nothing. Cargo links the ones it needs again.*/
function forgetOldPrograms() {
  const target = process.env.CARGO_LLVM_COV_TARGET_DIR ?? join(ROOT, "target", "llvm-cov-target");
  const deps = join(target, "debug", "deps");
  if (!existsSync(deps)) return;
  for (const name of readdirSync(deps)) if (/\.(exe|pdb)$|^packing.*\.dll$/.test(name)) rmSync(join(deps, name), { force: true });
}

function rustCoverage() {
  forgetOldPrograms();
  const scratch = mkdtempSync(join(tmpdir(), "packing-cov-"));
  const report = join(scratch, "rust.json");
  try {
    const run = spawnSync(
      "cargo",
      ["llvm-cov", "--workspace", "--json", "--summary-only", "--output-path", report],
      { cwd: ROOT, encoding: "utf8", maxBuffer: 256 * 1024 * 1024 },
    );
    if (run.error) throw run.error;
    if (run.status !== 0) {
      console.error(run.stdout?.slice(-4000) ?? "");
      console.error(run.stderr?.slice(-4000) ?? "");
      throw new Error(`cargo llvm-cov failed with exit code ${run.status}`);
    }
    const data = JSON.parse(readFileSync(report, "utf8")).data[0];

    const crates = {};
    for (const file of data.files) {
      const crate = crateOf(repoPath(file.filename));
      if (IGNORED_CRATES.has(crate)) continue;
      const into = (crates[crate] ??= { lines: { c: 0, n: 0 }, regions: { c: 0, n: 0 }, functions: { c: 0, n: 0 } });
      for (const key of ["lines", "regions", "functions"]) {
        into[key].c += file.summary[key].covered;
        into[key].n += file.summary[key].count;
      }
    }
    const cratesOut = {};
    const totals = { lines: { c: 0, n: 0 }, regions: { c: 0, n: 0 }, functions: { c: 0, n: 0 } };
    for (const crate of Object.keys(crates).sort()) {
      const v = crates[crate];
      for (const key of ["lines", "regions", "functions"]) {
        totals[key].c += v[key].c;
        totals[key].n += v[key].n;
      }
      cratesOut[crate] = {
        lines: figure(v.lines.c, v.lines.n),
        regions: figure(v.regions.c, v.regions.n),
        functions: figure(v.functions.c, v.functions.n),
      };
    }
    return {
      totals: {
        lines: figure(totals.lines.c, totals.lines.n),
        regions: figure(totals.regions.c, totals.regions.n),
        functions: figure(totals.functions.c, totals.functions.n),
      },
      crates: cratesOut,
    };
  } finally {
    rmSync(scratch, { recursive: true, force: true });
  }
}

function frontEndCoverage() {
  const scratch = mkdtempSync(join(tmpdir(), "packing-front-end-cov-"));
  try {
    const vitest = join(ROOT, "app", "node_modules", "vitest", "vitest.mjs");
    const run = spawnSync(
      process.execPath,
      [vitest, "run", "--coverage", "--coverage.reporter=json-summary", `--coverage.reportsDirectory=${scratch}`],
      { cwd: join(ROOT, "app"), encoding: "utf8", maxBuffer: 256 * 1024 * 1024 },
    );
    if (run.error) throw run.error;
    if (run.status !== 0) {
      console.error(run.stdout?.slice(-4000) ?? "");
      console.error(run.stderr?.slice(-4000) ?? "");
      throw new Error(`the front-end test run failed with exit code ${run.status}`);
    }

    const summary = JSON.parse(readFileSync(join(scratch, "coverage-summary.json"), "utf8"));
    const files = {};
    for (const [file, figures] of Object.entries(summary)) {
      if (file !== "total") files[repoPath(file)] = figures.lines.pct;
    }
    const { lines, branches, functions } = summary.total;
    const of = ({ covered, total }) => figure(covered, total);
    return { totals: { lines: of(lines), branches: of(branches), functions: of(functions) }, files };
  } finally {
    rmSync(scratch, { recursive: true, force: true });
  }
}

function readBaseline() {
  return existsSync(BASELINE_PATH) ? JSON.parse(readFileSync(BASELINE_PATH, "utf8")) : null;
}

function record(rust, frontEnd) {
  const commit = spawnSync("git", ["rev-parse", "--short", "HEAD"], { cwd: ROOT, encoding: "utf8" });
  const body = {
    note: "The coverage floor. The gate compares the Rust totals, every crate's figures and the front end's totals (vitest, .ts and .svelte): a percentage must not drop by more than 0.1 point while more is uncovered than before, and every crate of the report must be listed. Only tools/check-coverage.mjs --record writes it, after the same compare passed.",
    measured_time: new Date().toISOString(),
    commit: (commit.stdout ?? "").trim(),
    rust: { totals: rust.totals, crates: rust.crates },
    front_end: { totals: frontEnd.totals, files: frontEnd.files },
  };
  writeFileSync(BASELINE_PATH, `${JSON.stringify(body, null, 2)}\n`);
  console.log(`coverage baseline written (${body.commit || "no commit"}, ${body.measured_time})`);
}

function compare(baseline, rust, frontEnd) {
  const failures = [];
  const check = (label, before, now) => {
    const drop = Math.round((before.pct - now.pct) * 100) / 100;
    const change = `${before.pct.toFixed(2)} → ${now.pct.toFixed(2)} %, uncovered ${before.uncovered} → ${now.uncovered}`;
    console.log(`${label}: ${change}`);
    if (drop > TOLERANCE && now.uncovered > before.uncovered) failures.push(`${label} dropped: ${change}`);
  };

  console.log("Rust");
  for (const key of ["lines", "regions", "functions"]) check(`  total ${key}`, baseline.rust.totals[key], rust.totals[key]);
  for (const crate of Object.keys(baseline.rust.crates).sort()) {
    const now = rust.crates[crate];
    if (!now) {
      failures.push(`${crate} is gone from the coverage report`);
      continue;
    }
    for (const key of ["lines", "regions", "functions"]) check(`  ${crate} ${key}`, baseline.rust.crates[crate][key], now[key]);
  }
  for (const crate of Object.keys(rust.crates).sort()) {
    if (crate in baseline.rust.crates) continue;
    const now = rust.crates[crate];
    console.log(`  ${crate}: ${now.lines.pct.toFixed(2)} / ${now.regions.pct.toFixed(2)} / ${now.functions.pct.toFixed(2)} % (not in the baseline)`);
    if (!RECORD) failures.push(`${crate} is not in the baseline: record it with --record`);
  }

  console.log("Front end");
  const keys = ["lines", "branches", "functions"];
  if (baseline.front_end) {
    for (const key of keys) check(`  total ${key}`, baseline.front_end.totals[key], frontEnd.totals[key]);
  } else {
    console.log(`  ${keys.map((key) => frontEnd.totals[key].pct.toFixed(2)).join(" / ")} % (not in the baseline)`);
    if (!RECORD) failures.push("the front end is not in the baseline: record it with --record");
  }

  if (failures.length > 0) {
    console.error("coverage gate failed:");
    for (const f of failures) console.error(`  ${f}`);
    process.exit(1);
  }
  console.log("coverage gate passed: no compared number is lower than the baseline");
}

function main() {
  mkdirSync(dirname(BASELINE_PATH), { recursive: true });
  const rust = rustCoverage();
  const frontEnd = frontEndCoverage();
  const baseline = readBaseline();
  if (baseline) compare(baseline, rust, frontEnd);
  else if (!RECORD) throw new Error("tools/baselines/coverage.json is missing: record it with --record");
  if (RECORD) record(rust, frontEnd);
}

main();
