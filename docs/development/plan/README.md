# Plan

Only the unfinished work. A finished task is deleted from this folder in the commit that finishes it; a
finished phase moves to `archive/`. Phase and task numbers live only here. The code rules apply to every
task: a task report states *size gate passed, no new lint suppression, coverage not lower*.

The status block holds the handoffs since the last release, newest first. A release moves them to
`docs/archive/` in its commit, so the block stays short.

## Status (2026-12-28)

- **Handoff of 2026-12-28 (latest) — the Reprint list, not built yet**, on `main`, after beta.1. Smaller chips and each
  name on one line, which *"so far looks good"*; then, at the owner's word, a small clock for a group PDF sent and not ticked
  **Printed**, and a clearer dash ([UI log](../ui-log.md#reprint), looks 7 to 9). Pictures of the dev build are in
  chat. To answer, in chat: which of the six signs shown takes the clock's place (look 10), and whether the rest looks right. A *yes* builds it as v0.12.0-beta.2, with its changelog entry and the full check. No stored file changes.
- **Handoff of 2026-12-28 — v0.12.0-beta.1: the first beta**, built on the PC (`var/Packing.exe`), on
  `main`. The owner's words, on the pictures of the new top bar: *"this button layout is already correct"*,
  *"build as beta"*. New since alpha.9: **Shops**, **Sort rules**, **Parse rules** and **Settings** under **More**
  ([UI log](../ui-log.md#title-bar)); the sidebar's *today* no longer cut off
  ([UI log](../ui-log.md#a-past-day-told-from-today), look 3); the changelog with each page over its changes, as the
  owner typed it ([UI log](../ui-log.md#changelog), look 2). No stored file changed its shape since v0.11.0, so
  nothing migrates, and from this beta on none does
  ([D-APP-67](../../software-design/decisions/versions.md)); the next builds are `0.12.0-beta.N`. What to try: a
  day's work on it, and the parts of the alphas below that still wait for a look. Where to answer: in chat.
- **Handoff of 2026-12-28 — Reminders in three lines, items as a table, v0.12.0-alpha.9**, built on the
  PC (`var/Packing.exe`), on `main`. At the owner's *"i choose 3 lines"* and *"option A is obviously the
  choice"*: each reminder is three lines under *Order*, *Label*, *Notes*, and **Details** opens its items as a
  framed table ([Reminders](../../software-design/ui/reminders.md), [UI log](../ui-log.md#reminders)). Also in
  it, Reprint's smaller page chips and its list's *printed* mark ([UI log](../ui-log.md#reprint)). What to try:
  open **Reminders** and press **Details**; open **Reprint** and type a few pages. No stored file changes. Where
  to answer: in chat.
- **Handoff of 2026-12-25 — a short changelog and even margins, v0.12.0-alpha.8**, built on the PC
  (`var/Packing.exe`), on `main`. At the owner's *"fix those layout problem. i think the changelog is still too
  verbose"*: a change is its headline alone; buttons as high as their boxes, both side margins equal
  ([UI log](../ui-log.md#changelog)). What to try: Settings › **View Changelog**; open **Reminders**. No stored
  file changes. Where to answer: in chat.
- **Handoff of 2026-12-25 — Reminders reworked, v0.12.0-alpha.7**, built on the PC
  (`var/Packing.exe`), on `main`. At the owner's *"its a bit ugly and not providing enough infos i need"*: a
  found order shows its shop, courier, tracking ID and *Printed* tick, its items folded; found and not
  printed stands first; several reminders are ticked and deleted at once
  ([UI log](../ui-log.md#reminders)). What to try: open **Reminders**; open an order's items; tick two and
  **Delete**. No stored file changes. Where to answer: in chat.
- **Handoff of 2026-12-25 — a past date opens read only, v0.12.0-alpha.6**, built on the PC
  (`var/Packing.exe`), and merged into `main` at the owner's *"merge all branch to main"*: a fix for the
  release starts from the tag `v0.11.0`. At the owner's *"how about if past dates are
  read only by default?"*: **+ New batch**, **Amend**, **Revert** and the **Printed** ticks of a past date wait until
  **Read only**, at the end of its page, is switched off; no stored file changes
  ([UI log](../ui-log.md#a-past-date-read-only)). What to try: a past date, the grey buttons; scroll to the end,
  switch off; **Print** on a locked date leaves no *Sent*. One thing is not decided: whether the date's title
  should also show that read only is off, as the switch is out of view from the top. Where to answer: in chat.
- **Handoff of 2026-12-24 — Reprint and small changes, v0.12.0-alpha.4; a past day told from today,
  v0.12.0-alpha.5**, on branch `claude/confident-cray-3cctc0`; `main` stays the release. At the owner's *"i want
  to build reprint feature, v0.12"*: **Reprint** on the Day screen, the pages of a group PDF typed as chips and
  printed until none is left, and a page found by an ID on its label and looked at
  ([Reprint](../../software-design/ui/reprint.md)). The pages of each group PDF are off the Day screen at the
  owner's *"it looks ugly"*; Reprint's list shows them. After the owner's try of alpha.2 the page shown takes
  the whole height, in the program's window too, a page is gone to by its number, and *7-* and *-3* are ranges
  ([UI log](../ui-log.md#reprint)). In alpha.4 a read with warnings waits for **Continue**, the Sort screen
  names the shops without counts, the Day screen no longer counts group PDFs, and warnings have an icon and
  answer Enter with **Cancel** ([UI log](../ui-log.md#day-new-batch-and-sort-small-changes)). In alpha.5 today
  stands on its own in the side panel, the open date is orange or grey, a title says *2 days ago*, and the date
  and buttons stay in view ([UI log](../ui-log.md#a-past-day-told-from-today)). The workflow was checked for
  traps and eight faults fixed, the worst a new batch that went into the date Search opened last ([UI
  log](../ui-log.md#the-workflow-checked-for-traps)). No stored file changes. Built in the cloud session and
  sent to the owner in chat as a zip of `Packing.exe`, as an exe does not reach the owner; it goes beside the
  owner's own `pdfium.dll` and `WebView2Loader.dll` ([setup](../setup.md#build-for-windows-on-linux)). What to
  try: in the window as it opens, a group PDF, pages *7, 9, 11-12*, **Print**, and that the preview holds those
  4 pages; a page number typed between **‹** and **›**; *30-*; the printer itself was never tried. The agent's
  choices are listed in the [UI log](../ui-log.md#reprint). Where to answer: in chat. A *yes* gives the feature
  its D- number in `decisions/app-features.md`; a change is a next alpha.
- **Handoff of 2026-12-24 — v0.11.0 released.** At the owner's *"release as v0.11, merged to
  main"*: the program is v0.11.0-beta.3's, only the version changed; branch `v0.11` is in `main`. **The tag is
  still to push**, from the PC, as the cloud session may not push tags: `git fetch`, `git tag -a v0.11.0
  7a866def -m "v0.11.0"`, `git push origin v0.11.0`. Its changelog entry sums up the 14 alphas and 3 betas, marked Migration: `day.toml` 4.0 with the
  date's other five files, and `config.toml` 2.0, which v0.10 cannot read. The handoffs since v0.10.0 moved to
  the archive. Released from a cloud session, which cannot build the Windows program: on the PC, `git
  checkout main`, `git pull`, then `bash tools/check.sh --coverage` and `bash tools/make-portable.sh`. What to
  try: `var/Packing.exe` on a copy of the data folder: **Migrate**, a batch read, sorted and saved; Settings ›
  About says *v0.11.0*. Where to answer: in chat. A fault found is a fix in v0.11.1, with no change to a
  stored file's shape ([D-APP-67](../../software-design/decisions/versions.md)).
- **Not in v0.11.0: the logos' pictures** ([D-APP-70](../../software-design/decisions/app.md)), chosen and not
  built. The draft, [logo-pictures-draft.md](../../reviews/logo-pictures-draft.md), waits for the owner's answer
  to Q4 (a removed logo's picture file kept or deleted) and the owner's yes; then it is written into
  `software-design/` and `decisions/` (D-APP-52 gets Check's one write) and built in an alpha. It needs no
  migration.
- **Not in v0.11.0: Search reads only what its filter needs** (the owner's words of 2026-12-18: "let it be at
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
