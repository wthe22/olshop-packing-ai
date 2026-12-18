# Plan

Only the unfinished work. A finished task is deleted from this folder in the commit that finishes it; a
finished phase moves to `archive/`. Phase and task numbers live only here. The code rules apply to every
task: a task report states *size gate passed, no new lint suppression, coverage not lower*.

The status block holds the handoffs since the last release, newest first. A release moves them to
`docs/archive/` in its commit, so the block stays short.

## Status (2026-12-18)

- **Handoff of 2026-12-18 (latest) — the date files draft, with its first screen.**
  [day-toml-draft.md](../../reviews/day-toml-draft.md) opens with the first screen
  [schema-rules](../schema-rules.md) asks for: 21 cases, 5 outcomes, none new; 6 files, 94 fields, 34 states
  (today 3, 88, 11); 9 decisions it goes against. The schema-reviewer walked it under the new rules; every fix
  removed or used what is there, none added. For the owner to review the first screen and answer **Q18** (one
  label a page) and **Q19** (five answer choices removed, states 34 → 29) in chat. Apply each answer to the
  draft, then the same everywhere in it, and have a fresh reviewer walk it (Review 3). Nothing is built until
  the owner says the draft is ready; then it goes into `software-design/data/` and `decisions/` with the
  decisions under *What it changes*, and is built in one alpha with its migration. The reminders wait for the
  owner's own design.
- **Handoff of 2026-12-18 — v0.11.0-alpha.3 for the owner's try.** On branch `v0.11`: every
  parse rule set from the app, at the owner's "q4 yes"
  ([D-UI-53](../../software-design/decisions/ui-screens.md)): **Move to** on a logo, an **Example ID** box under
  the patterns, *Read after* in **Add form** and **Change form** (**Save** checks it reads the ID on that
  label), both forms naming where **Save** writes, a
  button in the logo question for a courier with no profile, **Edit** on empty parse rules, the keywords'
  hint, and two warnings (no ship-by date read; a page kept with an order that is no label). The logo
  pictures are chosen ([D-APP-70](../../software-design/decisions/app.md)) and not built. Their first
  review is answered (one row per hash; a picture taken at the next read). The draft,
  [logo-pictures-draft.md](../../reviews/logo-pictures-draft.md), walked three times by the schema-reviewer,
  has the owner's answers to Q1 to Q3 (in D-APP-70 and D-UI-53); Q4 (a removed logo's picture file kept or
  deleted) was asked again in chat. With the answer and the owner's yes: write it into `software-design/` and
  `decisions/` (D-APP-52 gets Check's one write) and build it in an alpha. It needs no migration. What to try: `Packing-v0.11.0-alpha.3.7z` on a copy of the
  data folder: Parse rules › Label profiles › **Edit**, **Move to** on a logo and the example box; a read's
  **Add form** with *Read after*.
- **Handoff of 2026-12-18 — v0.11.0-alpha.2 for the owner's try.** On branch `v0.11`, besides
  alpha.1's read and Sort screen: the walk's Q1 and Q2 as the owner answered ("q1 both"; on Q2, "there
  should be a text where it says to permanently remember rules, change parse rules"): the logo question boxes
  its logo, two logos that disagree are both named, a batch-only answer points to Parse rules
  ([D-UI-51, D-UI-52](../../software-design/decisions/ui-screens.md)). Reprints are gone, at the owner's word
  ([D-APP-69](../../software-design/decisions/app-features.md#d-app-69--no-reprints)): a label is printed
  again by **Open** in Search and **Print** in the viewer; `day.toml` keeps an older version's reprints
  unread until the date files' migration drops them. What to try: `Packing-v0.11.0-alpha.2.7z` on a copy of
  the data folder: a batch with a logo question, then Search, **Open**, **Print**. Q-APP-32 and Q-APP-33
  are answered (D-APP-70, D-UI-53). `v0.11` goes into `main` once the owner has tried it.
- **v0.11 is built on branch `v0.11`, in this checkout** (the owner's words of 2026-12-18: "do it here";
  "v0.10 is done, now it will be on v0.11"). The owner's words of 2026-12-17: "start a new branch for v0.11
  dev", "schema change and major breaking stuffs should be v0.11". **Not started:** the date files wait for
  the owner's yes on the draft, the reminders' file name is open ("tbd").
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
- **Open from the owner's first look:** the warnings are not as expected, [R-UI-61](../../reviews/ui.md),
  drawn again by [UI rules › Few looks](../ui-rules.md#few-looks).
- **Question for the owner (open).** Drop `summary_pdf_path` from `day.toml`? It is now Q14 of the date
  files draft, with the input's size and times.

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
