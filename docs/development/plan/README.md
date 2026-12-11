# Plan

Only the unfinished work. A finished task is deleted from this folder in the commit that finishes it; a
finished phase moves to `archive/`. Phase and task numbers live only here. The code rules apply to every
task: a task report states *size gate passed, no new lint suppression, coverage not lower*.

The status block holds the handoffs since the last release, newest first. A release moves them to
`docs/archive/` in its commit, so the block stays short.

## Status (2026-12-11)

- **Handoff of 2026-12-11 (latest) — Archive the output PDFs only.** The owner's words of 2026-12-11:
  "also for archive i think i need to add a way only to delete output pdfs. and also this will affect some
  workflow like search, where output pdf is shown. if this happens, show input pdf instead"; and "the main
  purpose of check / fix data is to fix records like orders.toml and order-content.csv. output pdf is not
  important and can be reconstructed from day.toml at any time"
  ([D-APP-54](../../software-design/decisions/date-files.md)). The Archive page's foot has *All PDFs* ·
  *Output PDFs only*; the second keeps the label PDFs. Such a date says *Outputs removed* on the Archive
  page and *Output PDFs removed* on the Day screen, without ⚠ missing marks; **Open** and **Print** write a
  group PDF, summary or reprint again. Search's **Open** shows the label PDF at the order's page when the
  group PDF is gone. Check data and **Fix** no longer need the group PDFs. The owner's later words: the
  Archive page shows each date's PDFs as inputs and outputs and its size as inputs, outputs, data, others
  and total, a folded month adding them up. Open, asked in chat on 2026-12-11 with three drawings: what
  the Day screen shows once some removed outputs are written back (today the grey line goes and the rest
  show ⚠ missing); the answer is built before the next build. What to do: on a copy of the data folder,
  tick an old date, choose *Output PDFs only*, **Archive**; open the date, **Open** a group PDF and a
  reprint; search one of its orders and **Open** it; Check data › **Check** that date. Write anything
  wrong in chat.
- **Handoff of 2026-12-10 — Check data never gives up.** The owner's words of 2026-12-10: "why
  stop at unknown courier? it doent make sense to simply give up. i clearly want every data to be
  consistent"; the check against the latest format on this page; "when asking about a logo, can the pdf
  page also be shown?" ([D-APP-53](../../software-design/decisions/date-files.md)). **Fix** now corrects each
  order field by field and keeps it in its group, on its pages, in its printing order. An unknown logo or
  tag shows **Name**, the logo question with its label page; its orders keep their courier until named. The
  page lists saved values that look wrong, by order, and **Fix** writes an older-format date as this version
  does. The logo question when reading labels shows the label page too. What to do: on a copy of the data
  folder, Settings › Check data › **View**, **Check**, **Name** each logo, then **Fix all**. Write anything
  wrong in chat.
- **Handoff of 2026-12-10 — v0.10.0-alpha.1: the Check data page.** The owner's words of
  2026-12-10: old dates may hold variants with random spaces; check every field, and make it possible to
  re-read: "just add a new page dedicated to check data integrity so the uis are clean. check data, see
  whats different, then add option to reconstruct/reread data. per date or all at once any is fine."
  Settings › Data › *Check data* › **View** opens the page ([check-data](../../software-design/ui/check-data.md),
  [D-APP-52](../../software-design/decisions/date-files.md)): **Check** reads every date's labels again and
  lists each field that differs; **Fix** and **Fix all** write those dates again from their labels. The Day
  screen's Check data button is gone. The reader joins a word cut at a cell's edge without a space
  ([D-LABEL-33](../../software-design/decisions/label.md)). The same build brings the **Read order**
  ([D-RULES-10](../../software-design/decisions/rules.md)), the owner's answers of 2026-12-10: no label
  order, "basically no label ordering", is *Read order*, the labels print as read, and a new rule starts
  with it; **Use legacy order** is gone; Check data lists the sort rules and batches saved before v0.10
  with no label order, and **Fix** writes the legacy order in ("so all data is consistent"). v0.9 cannot
  open a Read order, so every PC updates together. What to do: start the build on a copy of the data
  folder, open Settings › Check data › **View**, **Check**, look at what differs, then **Fix all**; make a
  rule with Read order on Sort rules. Write anything wrong in chat.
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
