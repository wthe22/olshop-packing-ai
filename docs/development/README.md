# Development

How work is done in this repository: setup, build, run, test, and the plan of the unfinished work.
What to build is in [../software-design/](../software-design/README.md); what the business does today is in
[../business-process/](../business-process/README.md).

| File | Content |
|---|---|
| [setup.md](setup.md) | From a fresh clone to a working build: tools to install and the commands in order |
| [app.md](app.md) | Run the app in development, build the portable program folder, the gates |
| [cli.md](cli.md) | The command-line tools: `packing-cli` (batch steps for tests and sample runs, the read as JSON) and `packing-fixtures` (the made-up input PDFs) |
| [code-rules.md](code-rules.md) | The seven code rules, how they are applied, the glossary, the test rules, the checks and changing code. Binding for every task |
| [ui-rules.md](ui-rules.md) | How to build a screen, a dialog or a text: the shared parts, the words, the sizes, a slow PC. Binding for every change the owner sees |
| [schema-rules.md](schema-rules.md) | How to design or change stored data: three reviews, what is asked first, what a draft must hold, the reviewer. Binding for every change to a stored file or field |
| [ui-log.md](ui-log.md) | How many of the owner's looks each screen took, why, and the designs tried and dropped. Read a screen's entry before changing it |
| [testing.md](testing.md) | How to run the tests, the shared test code, the samples, the coverage floor |
| [plan/](plan/README.md) | Only the unfinished work: status, next step, the reading list for a new session, one file per task |

## Start of every session

1. Read this file, then [plan/README.md](plan/README.md): the first unfinished task is the work. Open its
   file in `plan/`. With no task file left, the plan's Status block says what comes next (usually the
   owner's review).
2. Read the workflow ([../software-design/workflow/README.md](../software-design/workflow/README.md): the steps, the
   invariants and the verification matrix), the [stored data](../software-design/data/README.md) and the design files
   the task names; [../business-process/02-data-sources.md](../business-process/02-data-sources.md) before touching any
   PDF code.
3. Read the guide for the work, from the table in [AGENTS.md](../../AGENTS.md); then the code.
4. `git status` and `git log --oneline -5` show where the last session stopped.

## Rules

The rules of [AGENTS.md](../../AGENTS.md) hold for every session. This file adds the rules of the build itself.

- This repository is the PC app. The shell is Git Bash on Windows; the app is Rust and Node, and a simple
  tool the app does not need (a one-off conversion, a backup cleanup) is a Python script in `tools/`, the
  owner's preference.
- A one-time setup step (install, SDK, key) is written into [setup.md](setup.md) as part of the
  procedure, with the exact command or click path. `setup.md` is a procedure, not a log.
- Commits are small and their message says what works. The remote is `origin main`
  (`https://github.com/wthe22/olshop-packing-ai`).
- **Version numbers** follow semantic versioning: now `0.13.0-alpha.14`.
  Before a version is released, every build is a pre-release of it; only the number after `alpha.`,
  `beta.` or `rc.` goes up, never the patch or minor number (`0.9.10-alpha` is wrong). It goes up only
  for a new build: a change made before the version now set was built goes into that version. The version is set
  in `Cargo.toml` and `app/package.json`, and the docs that show it follow; a release is tagged
  `v<version>`.
- **Old builds:** `make-portable.sh` keeps in `var/` the build just made and the two dev builds before it (at
  beta.3: beta.1 and beta.2), and deletes the older alphas, betas and rcs. A release's build is never deleted.
- **Every build adds its entry to `app/CHANGELOG.md`** at the top: `## <version> — <date>`, a `### <area>`
  heading for each page or output it changed, and under it one `- [Kind] Headline` line per change the
  owner would notice, with nothing under it; `[Kind, To do]` when the change asks the owner for a step, once
  (the areas, the kinds and how to write them are in the file's note). A release replaces its
  alpha, beta and rc entries with one entry that sums them up
  ([D-APP-49](../software-design/decisions/versions.md)); `app/tests/changelog.test.mjs` checks the form.
- **A build that raises the X of a saved file's schema** (the `*_SCHEMA`
  constants) writes the line `Migration` right under its changelog
  heading and changes that file's line in the note's record (``- `day.toml` 4 since 0.9.0-beta.3``): the
  version before it cannot open what it saves. The test fails while the record and the code differ, or the
  raise is not marked. A raise of Y is no migration.

## Repository layout

```
Cargo.toml, Cargo.lock     Rust workspace
crates/engine/             rules, labels and slips → orders, plan, runs, day state (no PDF code)
crates/pdf/                PDFium: read text, copy pages, packing lists, the batch steps
crates/cli/                developer command line (tests, sample runs, the samples baseline)
crates/store/              the data folder: lock, a date's files and their commit, inputs and outputs, each date's summary, the orders of a date as Search finds them
crates/batch/              the batch steps over the crates above: read, save, revert, amend, Printed
crates/verify/             the independent verifier: lopdf only, page digests, the checks of a batch
crates/fixtures/           writes the made-up input PDFs of testdata/ and their answer (lopdf only)
crates/testkit/            fixtures the tests share (never built into the app)
app/                       Tauri app: Svelte screens (src/), Rust commands (src-tauri/), the changelog (CHANGELOG.md)
tools/get-pdfium.sh        downloads the pinned pdfium.dll into vendor/ (git-ignored)
tools/make-portable.sh     builds packing-<version>.exe and pdfium.dll into var/
tools/delete-old-builds.sh deletes stale dev builds; make-portable.sh runs it on var/
tools/make-portable.bat    the same, for Explorer or cmd (runs the .sh through Git's bash)
tools/run-dev.bat          run the app as a debug build with the Vite dev server (no release build)
tools/guide-pictures.mjs   the user guide's pictures from the built program on testdata/ (WebView2 DevTools)
tools/look.mjs             pictures of the dev build at the owner's screens, light and dark (look-dev.json: its ports)
tools/check.sh, *.mjs      the gates of code-rules.md
testdata/                  made-up fixtures for the tests
docs/                      see ../README.md
samples/  work/  tmp/      confidential real files and output, git-ignored
```
