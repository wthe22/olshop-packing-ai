# Plan

Only the unfinished work. A finished task is deleted from this folder in the commit that finishes it; a
finished phase moves to `archive/`. Phase and task numbers live only here. The code rules apply to every
task: a task report states *size gate passed, no new lint suppression, coverage not lower*.

The status block holds the handoffs since the last release, newest first. A release moves them to
`docs/archive/` in its commit, so the block stays short.

## Status (2026-12-10)

- **Handoff of 2026-12-10 (latest) — v0.9.0 released.** The owner's words of 2026-12-10: everything
  looks good; clean up the code, release as v0.9; next is v0.10. Then: the migration from `day.toml` 3.0
  does not show what version it is on, like the Version column; find out and fill it. rc.1 is released as
  `0.9.0`, tagged `v0.9.0`. Its changelog entry is the draft the owner approved, the 23 alpha, beta and
  rc entries gone; it opens with `[New, To do] Migrate your dates when asked`, as the owner's data is on
  0.8.0's `day.toml` 3.0. Settings › Version support now says `3.0 (v0.8.0)` under *Migration*: the
  changelog's record names the version that raised each Y of `day.toml` (`3.1 since 0.9.0`), and an older
  Y runs from its raise to the release before the next ([D-UI-32](../../software-design/decisions/ui-screens.md)).
  The code was tidied, nothing the owner sees changing: two calls to commands that no longer exist,
  four unused texts and three unused engine functions removed, and the PDF crate's tests made one test
  program, so its last lint suppression (and an unused helper it hid) went. What to do: start v0.9.0 on
  the shop's data folder, **Migrate**, and work as usual; Settings › About says *v0.9.0*. The handoffs
  since v0.8.0 moved to the archive.

## By v0.10, in the owner's words

- **The legacy order goes** (D-RULES-9, 2026-12-08): from v0.10 a rule or group with no label order does
  not sort its labels; until then it uses the legacy order. It changes what a stored file means, so ask the
  owner then whether rules without a label order get the legacy order written in by that version's
  migration.
- **Check data** (2026-12-10): it is unclear what it does and how it helps at this point; look at it
  first. It names the empty shop, area and weight cells the stored label PDFs fill, for dates converted
  from v0.7 ([D-APP-41](../../software-design/decisions/date-files.md)). In the 32 dates of the test folder
  no order lacks its shop or area; the 365 without a weight are labels that print none, which it does not
  name, so it finds nothing. The owner is asked whether it goes, shows itself only when cells are empty,
  or stays with clearer words.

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
