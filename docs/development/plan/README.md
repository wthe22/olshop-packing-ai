# Plan

Only the unfinished work. A finished task is deleted from this folder in the commit that finishes it; a
finished phase moves to `archive/`. Phase and task numbers live only here. The code rules apply to every
task: a task report states *size gate passed, no new lint suppression, coverage not lower*.

The status block holds the handoffs since the last release, newest first. A release moves them to
`docs/archive/` in its commit, so the block stays short.

## Status (2026-12-29)

- **Handoff of 2026-12-29 — v0.12.0 released.** At the owner's *"make release build"*: the program is
  v0.12.0-beta.2's, only the version changed, built on the PC (`var/packing-0.12.0.exe`) and tagged `v0.12.0`. No
  stored file changed its shape since v0.11.0, so nothing migrates. Its changelog entry sums up the 9 alphas
  and 2 betas; the handoffs since v0.11.0 moved to
  [the archive](../../archive/handoffs-to-v0.12.0.md). What to try: a day's work on it; Settings › About says
  *v0.12.0*. Where to answer: in chat. A fault found is a fix in v0.12.1, with no change to a stored file's
  shape ([D-APP-67](../../software-design/decisions/versions.md)).
- **Next: the whole repository made faster and simpler**, the owner's words of 2026-12-29: *"next version will be
  full repo optimizations"*. The code review is done, its findings in
  [repo-optimization.md](repo-optimization.md). Nothing is built yet: it waits for the owner's answers, asked in chat,
  on the version it goes into and on the items marked **yes needed**.
- **To ask the owner:** whether the title of a past date should also show that **Read only** is off, as the
  switch is out of view from the top ([UI log](../ui-log.md#a-past-date-read-only)).
- **Reprint has no D- number yet** ([UI log](../ui-log.md#reprint)): the owner's *yes* to the feature in use
  gives it one in `decisions/app-features.md`.
- **Not in v0.12.0: the logos' pictures** ([D-APP-70](../../software-design/decisions/app.md)), chosen and not
  built. The draft, [logo-pictures-draft.md](../../reviews/logo-pictures-draft.md), waits for the owner's answer
  to Q4 (a removed logo's picture file kept or deleted) and the owner's yes; then it is written into
  `software-design/` and `decisions/` (D-APP-52 gets Check's one write) and built in an alpha. It needs no
  migration.
- **Not in v0.12.0: Search reads only what its filter needs** (the owner's words of 2026-12-18: "let it be at
  v0.11a"): no date's file read that cannot change what it finds. Search still reads every file of each date
  of its range ([search](../../software-design/app/search.md#reading-the-dates)).
- **To ask the owner:** removing **Read labels again**, and a change writing only the files that differ, came
  with the date files' draft the owner said to build, with no words of the owner's of their own.
- **Open from the owner's first look:** the warnings are not as expected, [R-UI-61](../../reviews/ui.md),
  drawn again by [UI rules › Few looks](../ui-rules.md#few-looks).

## Where to work

A **local** session on the owner's PC (Windows, Git Bash): it builds, runs `tools/make-portable.sh` and
commits. A cloud session cannot run commands on the PC; it can only read and write files there.

Outside Windows the summary PDF tests fail, because the summary writer loads its fonts from
`C:\Windows\Fonts` (16 tests of `packing-pdf`, `packing-batch` and `packing-app`); that is not a regression.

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
