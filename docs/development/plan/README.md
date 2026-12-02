# Plan

Only the unfinished work. A finished task is deleted from this folder in the commit that finishes it; a
finished phase moves to `archive/`. Phase and task numbers live only here. The code rules apply to every
task: a task report states *size gate passed, no new lint suppression, coverage not lower*.

The status block holds the handoffs since the last release, newest first. A release moves them to
`docs/archive/` in its commit, so the block stays short.

## Status (2026-12-02)

- **Handoff of 2026-12-02 (latest) — v0.9.0-alpha.4: tags in the changelog.** The owner's words of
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
  Left for the owner to decide, each a yes or no in chat:
  - **Component tests** (render a Svelte screen and act on it, as olshop-manager-ai does): a new test
    dependency. Default: no.
  - **A cheaper check per commit** (the touched crates' tests per commit; the whole workspace and
    coverage once per build): it loosens a check. Default: no.
  - **AGENTS.md as a short router** to the guides with only the hard rules in it. Default: no.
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
