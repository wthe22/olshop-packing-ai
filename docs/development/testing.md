# Testing

What to test and what not is in the [code rules](code-rules.md); what a test covers is said by its name and
stands in no document.

| Level | Where | Run |
|---|---|---|
| Rust: the crates and the app's commands | `crates/*/tests/`, a `tests.rs` beside the code | `cargo test --workspace`, or `-p packing-engine` for one crate |
| Front end: the state behind the screens, and each screen drawn in jsdom and pressed | `app/tests/*.test.mjs` | `cd app && npm test`, or `npx vitest run tests/DayScreen.test.mjs` for one file |
| By eye: saved PDFs beside the download, a screen's pictures | a sample run ([cli.md](cli.md)), `tools/look.mjs` ([app.md](app.md#look-at-a-screen)) | |

## Shared test code

- `crates/testkit`: a fixture that three or more test files use, a fresh temp folder, and the places of
  `testdata/` and `vendor/`. It is a `[dev-dependencies]` entry, never built into the app.
- `testkit::pdfium_lock()`: a test that binds PDFium or starts a `PdfWorker` holds this guard for its whole run,
  since PDFium is not thread-safe and the tests of one binary run on several threads.
- `testdata/`: made-up labels and their expected answers, written by `packing-fixtures`
  ([cli.md](cli.md#packing-fixtures)). A changed fixture is written again, never edited by hand.
- `app/tests/backend.mjs`: a fake of the back end; it answers the commands a test names and records every call.
- `app/tests/fixtures.ts`: the data the commands send, typed, so a field no longer sent fails the type check.

## The samples

`crates/cli/tests/samples_baseline.rs` reads each `samples/*.pdf` and compares it with
`work/baseline-copies/<file>.json`; it is skipped without `samples/`. Both are confidential and never committed. A
missing baseline file is written from the code of the day: a change meant to alter the reading deletes the files it
alters, runs the test again and states the difference in its commit message.

## Coverage

`bash tools/check.sh --coverage` measures both languages, before a beta, an rc and a release, and compares them with the
floor in `tools/baselines/coverage.json`. It fails when a compared figure (the Rust totals, each crate, the front end's
totals) is more than 0.1 point lower while more is left uncovered, so deleting tested dead code passes. At each release
`node tools/check-coverage.mjs --record` compares the same way and then writes the numbers of the run: the floor never
falls.

The Rust measure is a large build of its own, in the folder `CARGO_LLVM_COV_TARGET_DIR` names ([setup.md](setup.md)).
Test files and `crates/testkit` are not counted; a front-end file no test loads counts as 0 %. No test reaches
`app/src-tauri/src/main.rs` and what only a running window calls.
