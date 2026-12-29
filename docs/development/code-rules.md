# Code rules

Binding for all code in this repository, written by the owner, an agent or a subagent: Rust, Svelte and
TypeScript. The project is in heavy development: build for what is decided now, add no compatibility layer
or option for a change that might come. Stored user data is the exception: a change to its shape is a
migration, which runs only when the owner chooses it, with its progress shown; read-only mode writes
nothing ([D-APP-33](../software-design/decisions/app.md)).

Every rule states its reason. An exception to a rule is allowed only with a one-line reason in the commit
message that makes it.

## The seven rules

1. Every module, class and component has one clear responsibility. No god class, no tangled or mixed logic.
   *Why: a reader can check one job at a time, and a change touches one place.*
2. No big piles of code in a file. A big file is broken into smaller parts or simplified.
   *Why: a file that fits in one reading can be reviewed whole.*
3. Do not over-generalise: no complex abstraction for cases that do not exist. A value that differs per user
   is a setting, a fixed value is a constant. *Why: every abstraction is code to read and test, and a case
   that does not exist cannot tell what the abstraction should be.*
4. Do not over-engineer: no abstraction without a user. Fixed things stay hardcoded and simple.
   The same holds for what the program does: no state, flag or branch with an outcome of its own for a
   case nobody has met. A guard ends in an error or a listed problem that already exists
   ([AGENTS.md](../../AGENTS.md), few outcomes).
   *Why: the same — and the simplest code is the easiest to prove right.*
5. Minimise duplication without over-engineering: extract on the third copy.
   *Why: two copies are cheaper than a wrong abstraction; three show what the shared part is.*
6. Comment only what is not obvious at a glance. No comment repeats the code. No ticket, decision, question or
   review ID, no task number and no history in a comment (that belongs in the commit message).
   *Why: a comment that repeats the code goes stale; history lives in git.*
7. Use proper types for editor hints and completion. No overloaded meaning: no value that means two things
   depending on its content (a string that is an ID or a temporary ID, an `Option` that also means "not
   edited", an empty string that means none, a double `Option`, string keys where an enum belongs).
   *Why: the compiler then checks what a reader would otherwise have to remember.*

## How the rules are applied

**Functions.** No line limit: a function is as long as its one job needs. It is too much when it does several
separately named jobs in sequence, nests deeper than about four levels, or needs banner comments. Split by
job, not by length. At most **five parameters**; more means a missing type that groups them: a small struct
with named fields, never an unnamed tuple. A lint suppression for "too many arguments" is not
allowed.

**File size.** A ceiling that starts a split, not a target. Rust: **800 production lines** (the lines before
the first `#[cfg(test)]`); a Rust test file: **800** lines; a Svelte component (its script and markup; the `<style>` block grows with looks, not
with what the component does) or a TypeScript module: **500** lines. `tools/check-size.mjs` fails for a file over the ceiling that is not in `tools/baselines/size.json` or
that has grown. A small file with two jobs is still wrong (rule 1).

**Lint ratchet.** `clippy.toml` sets the parameter limit (5) and the cognitive-complexity warning (25). The
parameter limit is a plain deny (`-D clippy::too_many_arguments` in `tools/check.sh`), so a suppression never
hides it. `tools/check-lint.mjs` counts, per file, the cognitive-complexity warning and every lint suppression
(`#[allow`, `svelte-ignore`, `@ts-ignore`, `eslint-disable`) and fails for a file not in
`tools/baselines/lint.json` or one that has grown. A baseline only shrinks; a new suppression is never added.

**Types.** One type per concept, shared by the layers; the TypeScript interfaces mirror the Rust view types by
hand in `app/src/lib/api/` and change in the same commit. IDs are newtypes, not `String` or an integer. A kind
or flag with a fixed set of values is an enum. A parse of an error's text to branch is not allowed; a typed
error is. "Empty text means none" is turned into `Option` (Rust) or `string | null` (TypeScript) once, where
the value comes in; after it no empty string means none, in a message state of a screen neither. `packing-verify` never imports a type of the crates it checks
([architecture](../software-design/app/architecture.md#who-may-use-whom)).

**Naming.** One word per concept, from the glossary below. A stored name (a field of a date's files or of a
TOML file) is the design's word; the code maps it with `serde(rename)` where they differ. Code that still
uses a v0.1 word takes the new one when it is rewritten.

| Concept | Word in code | Not |
|---|---|---|
| One shop owner's named list of shops | `Account` | workspace, namespace, owner |
| A name an account lists, as a label's sender prints it | `Shop` | sender, store |
| One date of the data folder, read from the date's files | `Day` | session, date folder |
| The date's files as read, with the seal of `day.toml` | `DateFiles` | journal, state |
| A change carried out in its working folder from its `operation.toml`, and saved by the rename of `day.toml` | `begin`, then `commit`; the rename is the switch | transaction, save point, `.partial` |
| A named list of label groups | `SortRule` | grouping, set |
| One entry of a sort rule | `LabelGroupRule`; its result in a batch `LabelGroup` | category, pick |
| The output PDF of one label group | `GroupPdf` | saved PDF, output |
| The one A4 file of a batch | `SummaryPdf` | packing list, picking list |
| An order's lines as (name, variation, quantity) | `OrderContent` | run, block, packing key |
| One round of download and save | `Batch`, `BatchId` | job, round |
| A label download, stored by content | `InputPdf`, `PdfId` | file, download |
| A batch read but not yet saved | `Draft` | pending |
| One platform order | `Order`, `OrderId` | |
| An item, as the labels name it | product name and variation | the platform's `SKU ID`, not on the labels |
| The courier's parcel number | `TrackingId` | AWB, waybill, resi |
| One product line of an order | `Line` | item, row |
| The owner's data folder | `DataFolder` | root |
| A time stamp | `*_time` | `*_at` |

**Comments.** `//!`/`///` say what a module or item is for and anything surprising (a PDFium quirk, a unit,
an ordering that matters). A pointer to a design file is by file name, never by number or ID. No banner
comments (`// ------ section`): a section that needs one is a module.

**Duplication.** The third copy is extracted. Test fixtures (a line, an order, a temp folder) live once in a
shared test module, not once per file.

## Tests

*Why: a test is worth its cost when it pins an answer someone checked, at a surface that does not move when
the code inside is rearranged.*

- **The backbone: known-answer fixtures** through read → plan → save → verify. A fixture PDF and its expected
  answer (orders, groups, order contents, the record) are written together by the fixture writer, as the real
  downloads are made (one character per text object). One fixture covers many branches.
- **Tables for fixed truths**: a pure function with a checkable answer (a regex, a sort order, a file name),
  written as one table, not one test per row.
- **Broken outputs the verifier must catch**: a few saved sets with a doubled, a missing, a swapped and a
  foreign page; each test fails when its check is removed.
- **An end-to-end test** (the window, the whole app) only where it proves what nothing smaller can.
- Not tested: a private function, a single field's pass-through, wording or layout.
- **Coverage is the measure**, used to find gaps and dead code, never to chase a number. `cargo llvm-cov` for
  Rust, `vitest run --coverage` for the front end; the baseline per language is in
  `tools/baselines/coverage.json` ([testing.md](testing.md#coverage)). A step leaves no more untested
  than before it; dead code goes, tested or not.
- A later bug gets one high-level scenario that fails before the fix.
- **Mind the run time.** A test that takes seconds stays only if it catches what nothing faster can, and
  says why in a comment. A test that repeats another's check, or tests a removed mechanism, is deleted.
- A test that needs `samples/` skips itself without it; one that needs `vendor/pdfium.dll` fails without it, with
  the command that gets it ([testing.md](testing.md)).

## The checks

- **While working**, the quick check: `cargo test -p <crate>` for the crate being changed, `cd app && npm test`
  for the screens.
- **Before a commit**, the check of what changed: `bash tools/check.sh` runs `cargo fmt --all --check`;
  `cargo clippy` and `cargo test` for the crates the uncommitted changes touch and every crate that uses
  them (`tools/changed-parts.mjs`; the workspace's Cargo files or `testdata/` bring every crate);
  `node tools/check-size.mjs`, `node tools/check-lint.mjs`, `node tools/check-comments.mjs` (zero: no ID,
  task number, numbered design pointer or banner in a comment); and, when `app/` outside `src-tauri/`
  changed, `cd app && npm run check` and `cd app && npm test`. All must be green.
- **Before a beta, an rc and a release**, the full check: `bash tools/check.sh --coverage` runs the same for
  every crate (the slow and `samples/` tests included) and the front end, with the coverage compare; only
  when it is green, `bash tools/make-portable.sh`. A break in a crate a commit did not touch is found here
  and fixed before the build. `--full` runs everything without the coverage compare.
- **An alpha** is built on the commit's check alone, and faster (`[profile.alpha]`).

## Changing code

- A replaced mechanism goes in the same change as its replacement: the old commands, API calls and
  everything only they reach. A dropped feature leaves no trace: screens, words, code and tests go together.
- A refactor does not change what the program does. A small change nobody would notice (a message's wording
  unified, a field order) is allowed and named in its commit message. A change to a mechanism or a workflow
  is its own commit. The existing tests stay green; they are edited only where types change or a small
  change moves an assertion.
- **No hidden state.** What changes what a button does is shown on the screen that has the button, or it
  is not kept.
- **When an agent finds a mistake** the rules did not prevent, it adds one short line to the guide it
  belongs to (this file, [ui-rules.md](ui-rules.md), [setup.md](setup.md)) in the fix's commit: what to
  do, no story.

## Standing choices

- The gate scripts are Node (`tools/*.mjs`): Node is already needed for the app.
- Rust and TypeScript view types stay hand-mirrored (no generator); they change in the same commit.
- The screens are tested drawn: vitest with `@testing-library/svelte` in jsdom presses a screen's buttons and
  reads what it shows, with the back end faked (the owner's choice of 2026-12-02). A module's test runs in
  Node; a screen's test asks for jsdom in its first line.
- Each commit is checked for what it changed, and the whole workspace with coverage before a beta, an rc and
  a release (the owner's words of 2026-12-29: "alphas should not be slow"). It costs a break in a part no
  commit touched showing only at the beta.
- A Tauri command, and the app-state helpers it calls, return `Result<_, String>`: the bridge to the window
  is the one place an error becomes text, and nothing in `app/src-tauri` branches on a kind of error, so a
  typed error there would have no user. The first branch on a kind of error brings its typed error.
- The coverage compare fails on a percentage more than 0.1 point lower with more left uncovered than before
  ([testing.md](testing.md#coverage)): deleting tested dead code passes.
