# Plan

Only the unfinished work. A finished task is deleted from this folder in the commit that finishes it; a
finished phase moves to `archive/`. Phase and task numbers live only here. The code rules apply to every
task: a task report states *size gate passed, no new lint suppression, coverage not lower*.

The status block holds the handoffs since the last release, newest first. A release moves them to
`docs/archive/` in its commit, so the block stays short.

## Status (2026-12-10)

- **Handoff of 2026-12-10 (latest) — v0.10.0-alpha.1: the Check data page.** The owner's words of
  2026-12-10: old dates may hold variants with random spaces; check every field, and make it possible to
  re-read: "just add a new page dedicated to check data integrity so the uis are clean. check data, see
  whats different, then add option to reconstruct/reread data. per date or all at once any is fine."
  Settings › Data › *Check data* › **View** opens the page ([check-data](../../software-design/ui/check-data.md),
  [D-APP-52](../../software-design/decisions/date-files.md)): **Check** reads every date's labels again and
  lists each field that differs; **Fix** and **Fix all** write those dates again from their labels. The Day
  screen's Check data button is gone. The reader joins a word cut at a cell's edge without a space
  ([D-LABEL-33](../../software-design/decisions/label.md)). Not built yet: the Read order change below
  comes into the same build first, so the owner tests it whole.
- **Handoff of 2026-12-10 — v0.9.0 released.** The owner's words of 2026-12-10: everything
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
  not sort its labels; until then it uses the legacy order. v0.10's migration writes the legacy order into
  every rule and saved batch that has none (the owner's answer of 2026-12-10). The owner's answers of
  2026-12-10, after: no label order is named *Read order*, "basically no label ordering": the labels
  print as read; **Use legacy order** goes; the legacy order is written into older batches and sort rules
  by the Check data page, not at start ("so all data is consistent"), and until then they print in it;
  Read order is saved as an empty label order, which v0.9 cannot open, so every PC updates together.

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
