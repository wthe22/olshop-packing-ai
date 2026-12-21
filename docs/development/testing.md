# Testing

Every Rust level runs with `cargo test --workspace` from the repository root; the front-end level with
`cd app && npm test`. Each section says what the level covers and what it expects.

The levels of the crates (engine, PDF, verifier, command line, batch steps, rules file, store) are in
[crate-tests.md](crate-tests.md); the app's levels are below.

## App

`app/src-tauri/src/commands/*/tests.rs`: a first start writes `packing-app.toml` and, in the chosen data
folder, the bundled `parser.toml` and `config.toml`, and a second copy opens the same folder; dates with a
journal: the start asks first, read-only writes nothing, and **Open** leaves those dates read-only; two copies
on one data folder (`changes/tests.rs`): a batch one saves found by the other's look and its write following
it, a write waiting for the other's lock and a date viewed meanwhile opened again, a date the other made
listed; the repeat fixture read and saved through the commands gives the same Day screen after a restart;
Sent, Printed, an amend and a revert committing the date; a one-off group, a rename and a skip changing this
batch only; a label order changed for one batch making it *Custom* and its amend sorting as saved; the newest batch's sort rule preselected and its files *used in batch 1*; a logo answer remembered
in the rules; a saved order found and a lost output written again; **Open** writing a deleted
summary again; the panel's dates with their orders; *Keep the last copies* and a repeat left out whole saved;
a sort rule saved with the file's comments kept and the open plan following it; a changed file accepted or
kept read only, and a deleted `orders.csv` named and read again from the labels through the commands; the
Shops page: accounts made, renamed, given shops and deleted in `config.toml` by one save, a refused one writing nothing; Archive, and read-only
archiving nothing; the Delete output PDFs number written into `app.toml`, and moved there from a `config.toml`
of 1.x, also after a stop between the two; the Reminders page's commands (`reminders/tests.rs`), and a
batch's reminders on Sort, then on its Day card

## Front-end flow tests

The start (the data folder, the question about dates with a journal), the batch flow and the Day screen's
commands against a small fake of the back end; the panel (another date opened, a draft asked about first, the
dates folded by month); *Open* writing a missing output again; the changed-file card's answers reaching their
command; Read labels again asked first with its steps; the Check data page (every date checked newest
first after the sort rules, **Stop**, **Fix** asked first writing the legacy order in and reading labels
only where orders differ, then checked again, no check or second fix while it runs, nothing fixed
read-only, the sort rules and a date to fix unfolded); Print, the Sent
mark's ✕ and the printed tick; the Day card's left-out lines; Search (the boxes as filter text,
the rows, a click that opens details and a drag or double click that does not, the
courier list, **Open** on an order, an index still being built asked again); the Shops page (every
change written by one Save, a wrong name or shop told under its box, a delete asked at Save, the separators; the shop
prompt's rows); repeated orders (the copies left out by file, a
changed order waiting for its pick and *Continue* once it has one, files with the same orders
one warning for the pair, struck once one is taken off, the Sort screen's list of copies left out, the file lines, the route file
list → Sort → *Change* → file list); the sort rule preselected, the Sort rules screen's
opening rule, a rule name refused, the open plan rebuilt after a rules save, the *No groups yet* rule; the Day
screen's counts singular and plural; the logo prompt's flow (a courier name, *Not a courier*, *I don't know*,
*Skip all*, Esc) and the counts it shows; a read's problems under their files; the check before saving's
window side (the findings dialog for errors and for warnings alone, the four stage texts of `save-progress`);
Archive; and the look for other copies' writes (the Day screen and the panel read again only where something
changed); the Reminders page (`reminders.test.mjs`: an order added, listed already, edited, refused, deleted,
looked for again, sorted by each head, its label opened, answers that overlap, read-only). No window opens and nothing is written

## Screen tests

Each screen drawn in jsdom and pressed as the owner would (`app/tests/<Screen>.test.mjs`): Day (its counts,
a batch card's group PDFs and their buttons, warnings, errors and left-out copies opened, Amend and Revert on
the newest batch only, read-only and an archived date), Sort (a move, *Use* and a rename sent as plan edits,
another sort rule, a refused change, the batch's label order in one line opened at *Change* and its edits
and a group's own sent as plan edits, an amend's
buttons, *Save batch* and the check before saving), Sort rules (an edit marked unsaved and saved, the rule's
label order's rows added, removed and moved and a group's own saved with it, the last removed for the read order, a group
deleted after its question, leaving unsaved changes asked first,
*Edit file as text*, read-only), Settings (the theme, the data folder, *Archive automatically* and its
question, unknown keys, *About*). The back end is faked; nothing is written

## Local baseline (skipped without `samples/`)

`crates/cli/tests/samples_baseline.rs`: `packing-cli dump` of each `samples/*.pdf` equals
`work/baseline-copies/<file>.json` (the copies the v0.2 reading gives), both confidential and never committed.
A missing baseline file is written from the code of the day; a change meant to alter the reading deletes the
files it alters, runs the test again and states the difference in its commit message

## By eye

Saved PDFs and summary PDFs from a sample run

Run: a sample run ([cli.md](cli.md)), then compare the pages with the download (rendered side by side); the
layout is the [summary PDF](../software-design/labels/summary-pdf.md).

All Rust levels run from the repository root. Setup, run and build commands are in [app.md](app.md);
what each level covers in percent, and where no test reaches, is in [coverage.md](coverage.md).

## Shared test code

`crates/testkit` holds the fixtures three or more test files declare today — a product line, an
order, a read order and a category, a fresh temp folder, and the `testdata/` and `vendor/` locators.
It is a `[dev-dependencies]` entry of the crates whose tests use it and is never built into the app;
its own coverage is left out of the report, since a fixture is not product code.

PDFium is not thread-safe, and the test harness runs the tests of one binary on several threads.
`testkit::pdfium_lock()` returns a guard that a test holds for its whole run whenever it binds
PDFium or starts a `PdfWorker` (the app's `app_state` helper hands the state and the guard back
together, the PDF tests wrap it in their `Bound`), so no two binds run beside each other.

The front-end tests run in vitest (`app/vitest.config.ts`), which compiles a `.svelte` file and a
`.svelte.ts` module as the build does. `app/tests/backend.mjs` replaces the Tauri bridge with a fake
that answers the commands a test names and records every call, so a screen's own state and commands
run with no window.
