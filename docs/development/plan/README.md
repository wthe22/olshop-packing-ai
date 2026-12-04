# Plan

Only the unfinished work. A finished task is deleted from this folder in the commit that finishes it; a
finished phase moves to `archive/`. Phase and task numbers live only here. The code rules apply to every
task: a task report states *size gate passed, no new lint suppression, coverage not lower*.

The status block holds the handoffs since the last release, newest first. A release moves them to
`docs/archive/` in its commit, so the block stays short.

## Status (2026-12-04)

- **Handoff of 2026-12-04 (latest) — v0.9.0-alpha.9: Print back on the viewer's toolbar.** The owner's
  words of 2026-12-04 (D-UI-26): in the app's viewer **Print** showed only under the ⋯ menu; make the viewer
  a little wider. The web view moves **Print** there below about 620 px, and a label's viewer was about
  540 px; it is now at least 660 px (44 rem), the page the same size with more room beside it. Built in
  `var/`; no migration. What to try: **Open** on a group PDF: the printer icon is on the viewer's toolbar.
  Findings go into `docs/reviews/ui.md`.

- **Handoff of 2026-12-02 — v0.9.0-alpha.8: the PDF viewer as wide as the page.** The owner's
  words of 2026-12-02 (D-UI-26): the button reads *Open with default app*, and the viewer is just wide
  enough for the page; **Print** stays the web view's full-window preview, the owner's choice. Built in
  `var/`; no migration. What to try: **Open** on a group PDF: the viewer is about a label's width, centred;
  on the summary PDF it is about an A4 page's width; **Open with default app** opens the PC's viewer.
  Findings go into `docs/reviews/ui.md`.

- **Handoff of 2026-12-02 — v0.9.0-alpha.7: an input's shops on the summary, and the first
  migration.** The owner's words of 2026-12-02 (D-APP-50, D-APP-51): the summary did not say which shop an input
  PDF belongs to, so each input in `day.toml` keeps its shops; and dates of an older schema are never
  migrated on their own: the app names the files and asks. **Migration: `day.toml` 3.0 to 3.1.** Built in
  `var/`. What to try: (1) start on a data folder with dates saved by alpha.6: the card *Some dates are in an
  older format* lists each `day.toml`; **Open read-only** opens them untouched (the Inputs still show
  their shops, taken from the orders); a start again asks again; **Migrate** shows *Migrating dates: n of
  m* and then opens the Day screen; a second start asks nothing. (2) Open **Summary** or **Day summary**:
  the Inputs table has a **Shops** column; **Save to PDF** prints the shops after each file name. (3)
  A date with `orders.csv` changed outside the program stays at 3.0 after **Migrate**, is named with its
  reason, and the card asks again. Findings go into `docs/reviews/ui.md`. Not decided for you: an input
  whose orders were all left out shows no shops (the field counts orders written, like `couriers`).

- **Handoff of 2026-12-02 — v0.9.0-alpha.6: PDFs open in the app.** The owner's words of
  2026-12-02 (D-UI-26): view PDFs in the app, with a button to open them in the PC's viewer, and Search
  opening at the order's page. Built in `var/`; no migration. What to try: on the Day screen, **Open** on a
  group PDF, the summary PDF or a reprint shows it over the screen; its **Open** sends it to the PC's PDF
  viewer, the ✕ or Escape closes it. In Search, **Open** on a card shows its group PDF at the order's
  label; closing returns to the cards. Findings go into `docs/reviews/ui.md`.

- **Handoff of 2026-12-02 — v0.9.0-alpha.5: screen tests, a check of what changed, AGENTS.md
  as a router; nothing changes on the screens.** The owner's answers of 2026-12-02 to the three choices of
  alpha.3, all yes. Not built on its own: nothing on the screens changes, and the working copy held
  another session's unfinished PDF viewer, so the alpha.6 build carries it; no migration. What changed: the front-end tests run in vitest, and the
  Day, Plan, Sort rules and Settings screens are tested drawn and pressed (`app/tests/<Screen>.test.mjs`);
  the coverage gate measures the front end with vitest over every `.ts` and `.svelte` file, a new floor
  ([coverage.md](../coverage.md)); `bash tools/check.sh` before a commit checks the crates the changes
  touch and those that use them, and the front end when it changed, and `bash tools/check.sh --coverage`
  runs everything before each build ([code-rules.md](../code-rules.md), *The checks*); `AGENTS.md` holds
  the hard rules and a table of the guides, the rest moved into them. Nothing to try on the screens.

- **Handoff of 2026-12-02 — v0.9.0-alpha.4: tags in the changelog.** The owner's words of
  2026-12-02 (D-APP-49): tags like breaking, UI, backend or database, to see what changed without reading
  the whole changelog. Built in `var/`; no migration. Each change in `app/CHANGELOG.md` carries tags:
  *New*, *Improved* or *Bug fix*; *UI*, *Backend* or *Data* (the stored files, this app's word for
  database); *Breaking* when the owner must act. What to try: Settings › About › **View Changelog**: each
  line has its tags after its words, each build's head its tags with their counts (*UI 2*).

- **Handoff of 2026-12-02 — v0.9.0-alpha.3: code quality review; nothing changes on the
  screens.** The owner asked for a review of the code and of the guides, with olshop-manager-ai's guides
  for comparison, and to build as many of its improvements as could be. Built in `var/`; no migration.
  What changed: the coverage gate compares every crate from today's floor and only rises; a component's
  `<style>` no longer counts against its size; the UI rules are in `docs/development/ui-rules.md`; this
  status block keeps only the handoffs since the last release (the older ones are in `docs/archive/`);
  `testing.md` is readable sections (the crates' levels in `crate-tests.md`); code-rules.md has *Changing
  code* and *Standing choices*; screen messages are `string | null`; `texts.ts` is split by screen.
  What to try: Settings › About says *v0.9.0-alpha.3*; the rest works as alpha.2.

- **Handoff of 2026-12-01 — v0.9.0-alpha.2: Accounts counts kept in memory.** The owner's
  words of 2026-12-01 (D-APP-15): a month of five-digit orders overlapped its word on Accounts; the dates
  are read at start, so keep each account's number of orders rather than read them each time. Built in
  `var/`; no migration. What to try: open **Accounts** a little after the start (each date's orders are
  counted by shop right after the panel's dates; until then it says *Reading dates*); another tab, or
  Accounts opened again, shows its dates at once. A month of 10,000 orders or more stands in its column.

- **Handoff of 2026-12-01 — v0.9.0-alpha.1: View Changelog.** The owner's words of 2026-12-01
  (D-UI-25, D-APP-49): the changes since the previous minor release in the app, every alpha and beta build
  listed, a release summing them up. Built in `var/`; no migration. What to try: Settings › About ›
  **View Changelog** opens *Changelog* with v0.9.0-alpha.1's entry; its close returns to Settings. From
  now on every build adds its entry to `app/CHANGELOG.md`.

- The program folder `var/` is rebuilt after each task; a rebuild replaces only `Packing.exe` and
  `pdfium.dll`, so the owner's settings, rules and data there stay.

## Where to work

A **local** session on the owner's PC (Windows, Git Bash): it builds, runs `tools/make-portable.sh` and
commits. A cloud session cannot run commands on the PC; it can only read and write files there.

Outside Windows the summary PDF tests fail, because the summary writer loads its fonts from
`C:\Windows\Fonts` (ten tests of `packing-app`); that is not a regression.

## Reading for a new session

In this order.

1. [../../../AGENTS.md](../../../AGENTS.md) and [../README.md](../README.md): rules, commit and push, layout.
2. The task's own file in this folder, when it has one.
3. [../../software-design/workflow/README.md](../../software-design/workflow/README.md) (the steps, the
   invariants I1–I12 and the verification matrix), then [data/](../../software-design/data/README.md) and the
   design files the task names.
4. [../code-rules.md](../code-rules.md) and [../testing.md](../testing.md); [../ui-rules.md](../ui-rules.md)
   before a change the owner sees.
5. [../../business-process/02-data-sources.md](../../business-process/02-data-sources.md) before touching
   any PDF code.
6. Code, after the documents: `crates/` and `app/`; then `git status` and `git log --oneline -5`.

`samples/` and `work/` are confidential: never commit them or copy real data from them.
