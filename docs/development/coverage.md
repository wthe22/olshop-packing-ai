# Coverage

Coverage per language, measured by `tools/check-coverage.mjs` and held in
`tools/baselines/coverage.json`, the floor. The gate compares the Rust totals, every crate's figures
and the front end's totals, and fails when one is lower than the floor by more than 0.1 point or when a
crate of the report, or the front end, is not listed. `node tools/check-coverage.mjs --record` runs the
same compare and then writes the numbers of the run, so the floor rises with the tests and never falls.
Run the compare with `bash tools/check.sh --coverage`, before each build.

The two measurements are `cargo llvm-cov --workspace --json --summary-only` (Rust; the instrumented
build goes to the folder in `CARGO_LLVM_COV_TARGET_DIR`, see [setup.md](setup.md)) and `vitest run
--coverage` from `app/` (the front end). `cargo llvm-cov` leaves out a file named `tests.rs` or under a
`tests/` folder, so the figures are production code only; `crates/testkit` is left out, since a fixture
is not product code.

## Rust

The floor at commit `3caaea8` (2026-12-02):

| Scope | Lines % | Regions % | Functions % |
|---|---|---|---|
| Total | 88.50 | 87.61 | 82.64 |
| `app/src-tauri` | 75.00 | 74.31 | 62.81 |
| `crates/batch` | 89.35 | 87.73 | 93.04 |
| `crates/cli` | 82.51 | 84.86 | 84.51 |
| `crates/engine` | 95.66 | 95.25 | 95.67 |
| `crates/fixtures` | 97.68 | 97.39 | 96.72 |
| `crates/pdf` | 94.62 | 93.17 | 93.33 |
| `crates/store` | 90.53 | 87.59 | 83.13 |
| `crates/verify` | 92.33 | 89.71 | 92.57 |

`app/src-tauri` is the lowest: its commands are reached through the command tests, but the window's
start (`main.rs`) and the parts only a running window calls are not.

## Front end

Every `.ts` and `.svelte` file of `app/src`, a file no test loads counted as 0 %. The floor at commit
`3caaea8` (2026-12-02), the first measured with vitest (Node's own coverage counted comment lines, so
its numbers do not compare):

| Scope | Lines % | Branches % | Functions % |
|---|---|---|---|
| Total | 61.40 | 56.05 | 64.67 |

The screens drawn by a test ([testing.md](testing.md), *Screen tests*), lines %:

| Screen | Lines % |
|---|---|
| `DayScreen.svelte` | 90.21 |
| `PlanScreen.svelte` | 86.55 |
| `SortRulesScreen.svelte` | 77.77 |
| `SettingsScreen.svelte` | 98.48 |

The total is low because the other screens (Search, Accounts, Archive, Summary, the batch's file list
and prompts) are not drawn by a test yet; each one drawn raises the floor.

## What no test reaches

- The screens no test draws, above; the `.ts` modules behind them are driven with a faked `invoke`.
- `app/src-tauri/src/main.rs`: it only starts the window.
