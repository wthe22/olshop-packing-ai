# Coverage

Coverage per language, measured by `tools/check-coverage.mjs` and held in
`tools/baselines/coverage.json`, the floor. The gate compares the Rust totals, every crate's figures
and the front end's totals, and fails when one is lower than the floor by more than 0.1 point while more is
left uncovered than the floor has, or when a crate of the report, or the front end, is not listed. Tested code
that is deleted lowers a percentage and leaves nothing more uncovered, so it passes. `node tools/check-coverage.mjs --record` runs the
same compare and then writes the numbers of the run, so the floor rises with the tests and never falls.
Run the compare with `bash tools/check.sh --coverage`, before a beta, an rc and a release; record at each release.

The two measurements are `cargo llvm-cov --workspace --json --summary-only` (Rust; the instrumented
build goes to the folder in `CARGO_LLVM_COV_TARGET_DIR`, see [setup.md](setup.md)) and `vitest run
--coverage` from `app/` (the front end). `cargo llvm-cov` leaves out a file named `tests.rs` or under a
`tests/` folder, so the figures are production code only; `crates/testkit` is left out, since a fixture
is not product code.

The figures stand in `tools/baselines/coverage.json` alone. `app/src-tauri` is the lowest: its commands are reached
through the command tests, but the window's start (`main.rs`) and the parts only a running window calls are not. In
the front end every `.ts` and `.svelte` file of `app/src` counts, a file no test loads as 0 %.

## What no test reaches

- The screens no test draws; the `.ts` modules behind them are driven with a faked `invoke`.
- `app/src-tauri/src/main.rs`: it only starts the window.
