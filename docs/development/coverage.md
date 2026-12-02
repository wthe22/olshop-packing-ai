# Coverage

Coverage per language, measured by `tools/check-coverage.mjs` and held in
`tools/baselines/coverage.json`, the floor. The gate compares the Rust totals, every crate's figures
and the TypeScript totals, and fails when one is lower than the floor by more than 0.1 point or when a
crate of the report is not listed. `node tools/check-coverage.mjs --record` runs the same compare and
then writes the numbers of the run, so the floor rises with the tests and never falls. Run the compare
with `bash tools/check.sh --coverage`.

The two measurements are `cargo llvm-cov --workspace --json --summary-only` (Rust; the instrumented
build goes to the folder in `CARGO_LLVM_COV_TARGET_DIR`, see [setup.md](setup.md)) and `node --test
--experimental-test-coverage` from `app/` (TypeScript). `cargo llvm-cov` leaves out a file named
`tests.rs` or under a `tests/` folder, so the figures are production code only; `crates/testkit` is left
out, since a fixture is not product code.

## Rust

The floor at commit `acd7a79` (2026-12-02):

| Scope | Lines % | Regions % | Functions % |
|---|---|---|---|
| Total | 88.49 | 87.59 | 82.61 |
| `app/src-tauri` | 74.94 | 74.27 | 62.73 |
| `crates/batch` | 89.35 | 87.73 | 93.04 |
| `crates/cli` | 82.51 | 84.86 | 84.51 |
| `crates/engine` | 95.66 | 95.25 | 95.67 |
| `crates/fixtures` | 97.68 | 97.39 | 96.72 |
| `crates/pdf` | 94.62 | 93.17 | 93.33 |
| `crates/store` | 90.53 | 87.59 | 83.13 |
| `crates/verify` | 92.33 | 89.71 | 92.57 |

`app/src-tauri` is the lowest: its commands are reached through the command tests, but the window's
start (`main.rs`) and the parts only a running window calls are not.

## TypeScript

Only the files a test loads are instrumented, so the run adds `--test-coverage-include-all` to count a
`.ts` file no test loads as 0 %.

| Scope | Lines % | Branches % | Functions % |
|---|---|---|---|
| Total | 97.25 | 94.65 | 84.75 |

The branches left uncovered are mostly `$derived` initialisers that only the Svelte compiler evaluates.

## What no test reaches

- The Svelte components under `app/src` (`.svelte` files): no test renders a component
  ([code-rules.md](code-rules.md), "Standing choices"). `svelte-check` and the front-end tests, which
  drive the `.ts` modules behind the screens with a faked `invoke`, are the only guard. The gate lists
  them under *source files no test loads*.
- `app/src-tauri/src/main.rs`: it only starts the window.
