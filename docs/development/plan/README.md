# Plan

Only the unfinished work. A finished task is deleted from this folder in the commit that finishes it; a
finished phase moves to `archive/`. Phase and task numbers live only here. The code rules apply to every
task: a task report states *size gate passed, no new lint suppression, coverage not lower*.

The status block holds the handoffs since the last release, newest first. A release moves them to
`docs/archive/` in its commit, so the block stays short.

## Status (2026-12-18)

- **Handoff of 2026-12-18 (latest) — v0.10.0 built; its tag waits for the owner's try.** The
  owner tries the build first; the tag `v0.10.0` comes after the owner's yes. Its changelog entry sums up
  the 20 alphas and 4 betas, and the folds built since beta.4: the copies left out and the orders found on
  the 7 dates before, each a line that opens a table, last on the Day, New batch and Sort screens. It is
  marked Migration: `parser.toml` 2.0, which v0.9 cannot read, and `day.toml` 3.2. The handoffs since
  v0.9.0 moved to the archive. What to try: `Packing-v0.10.0.7z` (Packing.exe with pdfium.dll) on a copy
  of the data folder: **Migrate** at the start, a batch with copies left out, the Day screen's **Check**;
  Settings › About says *v0.10.0*. Where to answer: in chat; a yes tags `v0.10.0`.
- **Handoff of 2026-12-18 — the date files draft.** [day-toml-draft.md](../../reviews/day-toml-draft.md)
  has the owner's answers to Q1 to Q5 (each as recommended). Q6 to Q8 can wait until the build. Nothing is
  built until the owner says the draft is ready; then it goes into `software-design/data/` and `decisions/`.
  The reminders wait for the owner's own design: "for reminders i need to think about how it will work first
  in details" (2026-12-18).
- **v0.11 is built on branch `v0.11`, in this checkout, once v0.10.0 is released** (the owner's words of
  2026-12-18: "do it here"). The owner's words of 2026-12-17: "start a new branch for v0.11 dev", "schema
  change and major breaking stuffs should be v0.11". `main` stays v0.10 until its release: only changes that
  touch no stored data and no screen's workflow. **Not started:** the owner's words of 2026-12-18: "wait stop
  dev first"; the date files wait for the owner's draft ("still drafting"), the reminders' file name is open
  ("tbd").
- **Next, once v0.10.0 is released: v0.11, reminders** ([v0.11-reminders.md](v0.11-reminders.md)). The
  owner's words of 2026-12-17: "this will only be a plan for the future": nothing of it is built in a
  v0.10 build. The owner chose a new file for the reminders, its name still open
  ([Q-APP-30](../../software-design/questions/app.md)), and a reminder marked done when its order is saved
  ([D-APP-66](../../software-design/decisions/reminders.md)).
- **v0.11 also: a review of `day.toml`'s schema** ([Q-APP-31](../../software-design/questions/app.md)): the
  warnings and errors as data, not messages kept twice; the left-out pages per input. The owner's words of
  2026-12-17: "all schema changes go to next version, v0.11. then for this release only ui changes"; "i need
  a thorough review of day.toml schema". It opens v0.11, before the reminders' code, so every change to the
  date's files is one migration.
- **v0.11 also: Search reads only what its filter needs** (the owner's words of 2026-12-18: "let it be at
  v0.11a"): no date's file read that cannot change what it finds; the date files' draft names what each
  filter reads ([day-toml-draft.md](../../reviews/day-toml-draft.md), *Who reads what*).
- **v0.11 also: check the code of a one-off group** (Sort screen › **Add group**). The owner's words of
  2026-12-17: "note this down for v0.11 check". A code in `config.toml` must be 1 to 3 letters or digits,
  once in its rule ([config.md](../../software-design/rules-file/config.md)); a one-off group's code is taken
  as typed (`app/src-tauri/src/commands/batch/plan_view.rs`, `PlanEdit::Add`): no length or character check,
  none against the other groups' codes. It goes into the group PDF's name and `orders.csv`. Done: the same
  check as the rules file, the refusal shown in the Add group form, with a test.
- **Open from the owner's first look:** the warnings are not as expected, [R-UI-61](../../reviews/ui.md),
  drawn again by [UI rules › Few looks](../ui-rules.md#few-looks).
- **Question for the owner (open).** Drop `summary_pdf_path` from `day.toml` in the same migration as the
  planned `orders.csv` column change? It is empty for new batches and ignored on older ones. Default: yes,
  once the owner confirms the `orders.csv` columns.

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
