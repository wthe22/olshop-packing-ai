# Plan

Only the unfinished work. A finished task is deleted from this folder in the commit that finishes it; a
finished phase moves to `archive/`. Phase and task numbers live only here. The code rules apply to every
task: a task report states *size gate passed, no new lint suppression, coverage not lower*.

The status block holds the handoffs since the last release, newest first. A release moves them to
`docs/archive/` in its commit, so the block stays short.

## Status (2026-12-24)

- **Handoff of 2026-12-24 (latest) — v0.11.0-beta.3: the pages of each PDF on the Day screen.** At the
  owner's *"at the day page, also show the number of pages for each pdf"*, drawn and answered *"yes"*
  ([UI log](../ui-log.md#day-the-pages-of-each-pdf)): each group PDF's row shows its pages after its
  orders, under them in a small window ([Day](../../software-design/ui/day.md)). No stored data changes.
  What to try: `Packing-v0.11.0-beta.3.7z` (or `var/Packing.exe`), a date's Day screen. A fault found is
  a fix in the next beta.
- **Handoff of 2026-12-22 — v0.11.0-beta.2: a shop typed in the shop prompt, the phone, and
  Accounts as View / Edit.** At the owner's label with no shop name (*"the parsed shop name is "an Kilat",
  which is wrong"*, *"we need a way to manually enter this"*, *"shop detection from phone number"*, *"like
  parse rules courier page. with view/edit mode"*), drawn and answered *"sure"*
  ([UI log](../ui-log.md#the-shop-typed-and-accounts-as-view--edit),
  [D-APP-75](../../software-design/decisions/accounts.md)). The caption is found as a word, so a receiver's
  *Pengiriman …* is no longer the shop; a label that prints no name is read by its phone, and a listed phone
  finds only such labels; the shop prompt shows the label and takes a shop as the label prints it; Shops ›
  Accounts has **View** and **Edit**. The label is in `samples/` and `samples/cases`. What to try:
  `Packing-v0.11.0-beta.2.7z` (or `var/Packing.exe`) on a copy of the data folder: read the new label,
  **Fix**, choose its account; read it again (no question); on Shops › Accounts, **Edit** an account.
- **Handoff of 2026-12-21 — v0.11.0-beta.1: the first beta.** The owner's words, on the pictures of
  the units at the right of Stats and Summary: *"Build the beta"* ([UI log](../ui-log.md#stats-the-shares),
  look 2). From it on no saved file changes its shape
  ([D-APP-67](../../software-design/decisions/versions.md)); a needed change waits for the next version's
  alpha, and the next builds are `0.11.0-beta.N`. It is the build v0.10's data migrates with. Tried on a
  copy of four of the owner's v0.10 dates: **Migrate** kept every order in its batch and group; **Check
  all** matches three dates to their labels, and one has a courier logo to name and one value to look at.
  What to try: `Packing-v0.11.0-beta.1.7z` (or `var/Packing.exe`) on a copy of the data folder first:
  **Migrate**, a date's Day screen, **Stats** over All days, a batch read, sorted and saved. A fault found
  is a fix in the next beta.
- **Handoff of 2026-12-21 — v0.11.0-alpha.14: Shops, and the Reminders list.** Both accepted on
  pictures. The Accounts page is **Shops** with the tabs *Accounts* (one table, one **Save**) and *Item names* (the
  separators, `" | "` to begin with, in `config.toml`)
  ([Shops](../../software-design/ui/shops.md), [D-UI-55](../../software-design/decisions/ui-screens.md)); the
  reminders are a list of two rows each with their notes typed in place
  ([Reminders](../../software-design/ui/reminders.md)). What to try: `Packing-v0.11.0-alpha.14.7z` (or
  `var/Packing.exe`); add `" / "` on *Item names* and look at a batch's **Summary**; rename an account; type a note.
  A fault found is a fix in the next alpha, logged in the [UI log](../ui-log.md).
- **Handoff of 2026-12-21 — v0.11.0-alpha.13: a group's contents as Summary's table, and SKUs.** At the
  owner's *"the old one looks better. why do you have to force align the contents with the batch's alignment?"*
  and *"i want to see sku too"*: on the Sort and Day screens a group's order contents open as Summary's own
  table, set in a small step under the group, the rows' columns as in alpha.11; the Seller SKU stands in the
  order contents and the picks of Summary, Day summary and Stats, and in their PDFs
  ([Sort](../../software-design/ui/sort.md), [summary PDF](../../software-design/labels/summary-pdf.md)). What to
  try: `Packing-v0.11.0-alpha.13.7z` (or `var/Packing.exe`); open a group's contents on Sort and on a Day card,
  then **Summary** and its **Save to PDF**. Waits for the owner's look
  ([UI log](../ui-log.md#the-sort-screen-simplified), look 5).
- **Handoff of 2026-12-21 — v0.11.0-alpha.12: a group's contents on the table's columns.** At the
  owner's *"the order contents are not properly aligned in sort page. looks like the list itself is glitching to
  the right"* and, of the grey under it, *"is the color the same as the header? it looks ugly"*: the item names
  stand under the group names, the quantities under the codes, the orders under *Orders*, on the Sort screen
  at every window size and on the Day cards; no grey, the group's row in bold; at *"at sort view, it looks like
  the full width isnt utilized"* and *"how about at day view?"*: *Orders* last on Sort, *contents* before
  *orders* on Day, so the lists have the cards' width
  ([Sort](../../software-design/ui/sort.md)). What to try: `Packing-v0.11.0-alpha.12.7z` (or
  `var/Packing.exe`); read a few files and open a group's contents, then the same on a Day card. Waits for the
  owner's look ([UI log](../ui-log.md#the-sort-screen-simplified), look 3).
- **Handoff of 2026-12-21 — v0.11.0-alpha.11: the Reminders page on Search's parts, *Created*, 7
  days.** At the owner's look at alpha.10 ([UI log](../ui-log.md#reminders), look 2): a card for each reminder
  as Search's, *Created* (`create_time`), the place under *Label* without *Found* and with its page when the PDF
  was deleted, **Open**, and the three heads sort. At *"add 7 day limit from creation date"*: a reminder is for
  the date it was added on and the 7 after it, on Sort and Day too, and the page says so
  ([Reminders](../../software-design/ui/reminders.md),
  [D-APP-73](../../software-design/decisions/reminders.md)). `app.toml` keeps schema 1.0. What to try:
  `Packing-v0.11.0-alpha.11.7z` (or `var/Packing.exe`); add an order, read and save a batch that holds it,
  **Open** it from the list, sort by each head. Waits for the owner's look. If the 7 days should count back
  from the day it was added, or both ways, `Reminder::is_for` and the page's line are the places. The owner's
  word is also needed for v0.11's first beta: from it on no stored file changes its shape
  ([D-APP-67](../../software-design/decisions/versions.md)).
- **Handoff of 2026-12-21 — v0.11.0-alpha.10: reminders, and `app.toml`.** At the owner's *"build it
  after a9 is done"*, from the drawn proposal
  ([D-APP-73, D-APP-74](../../software-design/decisions/reminders.md)): **Reminders** in the title bar keeps an
  Order ID with its notes and says *Not found*, or *Found* with the date, group and page; after a read they
  stand on top of the Sort screen, after the save under their group PDF on the Day screen; only the owner
  deletes one ([Reminders](../../software-design/ui/reminders.md)). They are in the data folder's new
  `app.toml` ([data](../../software-design/data/README.md#apptoml)), and the Delete output PDFs number moved
  there. **To do once**: a data folder an earlier 0.11 alpha opened, with Delete output PDFs on, has it off
  now; turn it on again in Settings. What to try: `Packing-v0.11.0-alpha.10.7z` (or `var/Packing.exe`); add an
  order that is saved already, one that is not, and one twice; read a batch that holds one, save it, open its
  page from the Day screen; **Revert** and look at the list. Looked at; the page reworked in alpha.11
  ([UI log](../ui-log.md#reminders)).
- **Handoff of 2026-12-21 — v0.11.0-alpha.9: the dates before name their file and hold the read;
  a group's contents a table; 31 days.** At the owner's *"it shows the list, but doesnt tell which file its
  from. i need this info."*: each order found on the 7 dates before has its file and pages, on New batch,
  Sort and Day ([Check](../../software-design/ui/duplicates.md#check-the-dates-before)). At *"if there is any
  orders saved on 7 dates before, stay at read page first, then only move to next view after i press
  continue"*: such a read waits for **Continue**. At *"the list of order contents is ugly. improve it. see
  other views for reference"*: the Sort screen and the Day cards list a group's contents as Stats does
  ([Sort](../../software-design/ui/sort.md)). At *"make the default delete output pdf to 31 days, still off by
  default."*: the number starts at 31; a saved one stays. What to try: `Packing-v0.11.0-alpha.9.7z` (or
  `var/Packing.exe`); a read with *Check the 7 dates before* ticked, of files that hold an order saved on a
  date before: the line and its table, a page link, × on that file, **Continue**; then a group's contents on
  the Sort screen and on a Day card. Waits for the owner's look
  ([The dates before](../ui-log.md#the-dates-before),
  [The Sort screen](../ui-log.md#the-sort-screen-simplified)).
- **Handoff of 2026-12-21 — v0.11.0-alpha.8: an input PDF in the app's viewer on New batch.**
  At the owner's *"can you also add the ability to view pdf at the read labels page for easier preview
  without leaving the app"*: **Open** before × on each file shows it in the app's viewer at page 1, and
  in a finding's table the pages open the file at that page
  ([New batch](../../software-design/ui/new-batch.md)). At *"the 3 pdf case just move it to
  experiments"*: the `in-three-files` and `three-way` sets are in `samples/experiments`;
  `samples/cases` holds the 35 cases. What to try: `Packing-v0.11.0-alpha.8.7z` (or `var/Packing.exe`);
  a read of the `samples/cases` files, **Open** on a few rows (also while the labels are read), a
  finding's pages, then **Open with default app**. Waits for the owner's look
  ([UI log](../ui-log.md#new-batch-the-pdf-preview)).
- **Handoff of 2026-12-21 — v0.11.0-alpha.7: a warning on one line for all its files; × takes the
  file out of the batch; shares on Stats; a smaller summary file.** At the owner's *"i think its better if
  they are grouped (for compatible ones only, like no ship-by date, no packing list, etc.)"*: a warning is
  one line per kind naming every file that has it
  ([New batch, After the read](../../software-design/ui/new-batch.md#after-the-read)); problems stay one
  line per file. At *"it should be fixable, as long as the problem is independent of the pdf removed"* and
  *"after adding a file, the fix button should still works"*: × takes the file out of the batch, each line
  saying what is left of it; **Fix** and **Check** work at any time, and only a file added and not read
  holds going on; a solved mark is plainer in the dark look. At *"at stats i think it would be nice if
  items can also show % of total, order contents too"*: Items and Order contents show each row's share, on
  the page and in its PDF ([Stats](../../software-design/ui/range-summary.md)). At *"probably just remove
  order contents for now for cheap fix"*: `summary.toml` no longer copies each content's items; Stats reads
  them from `order-contents.csv`, still schema 1.0. What to try: `Packing-v0.11.0-alpha.7.7z` (or
  `var/Packing.exe`); a read of the `samples/cases` files, × on a file with a warning, a file added, and
  **Fix** on a problem left; the three `in-three-files` files of `samples/experiments` with × on each in
  turn; **Stats** over All
  days, Items in both views and Order contents, then **Save to PDF**. Waits for the owner's look
  ([UI log](../ui-log.md#the-reads-problems-and-warnings), [Stats, the shares](../ui-log.md#stats-the-shares)).
- **Handoff of 2026-12-20 — v0.11.0-alpha.6: each finding marked beside its files.** At the
  owner's "i think strikethrough looks more natural. the design is already good. we can start building
  it" ([New batch, After the read](../../software-design/ui/new-batch.md#after-the-read)): the list keeps
  the order the files were added; problems P1 …, warnings W1 … beside their files; the Problems and
  Warnings cards name each line's files; repeated orders one line per set of files; **Fix** asks about its
  own line only; × or an added file takes nothing away (solved lines struck, *Not read*, **Read labels**
  to go on). The Sort screen shows the same lines without **Fix**. Waits for the owner's look:
  `Packing-v0.11.0-alpha.6.7z`, a batch with a problem, a repeated order and a file printed again; then
  × on a file, **Fix**, a file added, **Read labels**.
- **Handoff of 2026-12-19 — v0.11.0-alpha.5: a read's warnings under their file.** At the owner's
  "for warnings, better put in below each pdf. problem stays below"
  ([D-UI-54](../../software-design/decisions/ui-screens.md)): on New batch each file's warnings stand under
  it, a line a kind with ⚠ and ▸; the Problems card stays under the list; the Sort screen keeps its Warnings
  card. Checks pass; the build is made. What to try:
  `Packing-v0.11.0-alpha.5.7z` on a copy of the data folder, a batch whose files have
  warnings and a problem. Waits for the owner's look ([UI log](../ui-log.md#the-reads-problems-and-warnings)).
- **Handoff of 2026-12-19 — v0.11.0-alpha.4 for the owner's try: the date files, built.** On
  branch `v0.11`, at the owner's "for now just build it first": a date is six files
  ([D-APP-71](../../software-design/decisions/date-files.md), [files](../../software-design/data/files.md));
  Check data's **Fix** puts values right and never moves what was printed; **Read labels again** and Check
  data's sort-rules section are gone; `config.toml` 2.0 takes the dates' names. **Migrate** at start writes
  the dates (reading their stored inputs once) and `config.toml` (the old file kept as `config 1.0.toml`).
  Stats reads each date's `summary.toml` alone; `problems.toml` keeps an unknown logo, couriers that
  disagree and an unknown courier apart. Tried on a copy of three of the owner's dates: every printed order
  kept, the December dates match their labels; one October date shows a courier read otherwise today and
  six saved courier codes today's rules do not name, as its 3.2 save already held. What to try:
  `Packing-v0.11.0-alpha.4.7z` on a copy of the data folder, on the dev PC (the owner: "i can migrate it
  with dev pc"): **Migrate**, then a date's Day screen, then Settings › Check data › **Check all**. To
  ask the owner: removing **Read labels again**, and a change writing only the files that differ, came
  with the draft the owner said to build, with no words of the owner's of their own.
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
  dev", "schema change and major breaking stuffs should be v0.11".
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
