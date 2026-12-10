# Plan

Only the unfinished work. A finished task is deleted from this folder in the commit that finishes it; a
finished phase moves to `archive/`. Phase and task numbers live only here. The code rules apply to every
task: a task report states *size gate passed, no new lint suppression, coverage not lower*.

The status block holds the handoffs since the last release, newest first. A release moves them to
`docs/archive/` in its commit, so the block stays short.

## Status (2026-12-10)

- **Handoff of 2026-12-10, last (latest) — v0.9.0-rc.1: the start's migration question, short and
  plain; the draft changelog of the 0.9.0 release.** The owner's words of 2026-12-10: the question was
  too verbose for the start and *Once migrated, that version opens them for viewing only* was not easily
  understood; details hidden by default but viewable, brief; a general warning; the details may hold a
  mini changelog in few, clear words (*Added input PDF's shop name*); then: make RC instead, and draft
  the changelog of v0.8 to v0.9 for the owner's review. The card now says *2 dates were saved by an
  older version. Migrate them to make them compatible with this version.*, then a muted note that older
  versions of Packing may not be able to open or change them; **Details**, closed at first, shows *What
  changes* (*Added the shop names of each input PDF*) and the dates, each *3.0 → 3.1*; a migration that
  left dates opens it with each reason ([D-APP-51](../../software-design/decisions/versions.md),
  start.md › *Older dates*). No stored data changed; no migration. The build is the first release
  candidate, `0.9.0-rc.1`; its changelog entry, under *Start*: `[Improved] The question about dates in
  an older format is short and plain`. **The draft of the release's entry** is in
  [release-0.9.0.md](release-0.9.0.md), not yet in `app/CHANGELOG.md`: its tests let no `0.9.0` entry
  stand beside the rc and beta entries it replaces. What to review: the start with a folder of 0.8
  dates (Details open and closed), and the draft entry line by line; the owner's changes go into the
  draft file, and a yes to the release follows its steps there. The owner's data is on 0.8.0's
  `day.toml` 3.0, so the release asks to migrate it once (its first line, `[New, To do]`).

- **Handoff of 2026-12-10, later — v0.9.0-beta.5: Version support names what each file
  migrates from.** The owner's words of 2026-12-10, after beta.4: migration should say 3.0 if the
  program can actually migrate that version; it is a field of what the program is capable of migrating
  from, and None means the app has no migration capability for that data. *Migration* in Settings ›
  Version support now comes from the program: `day.toml` says *3.0* (the dates **Migrate** at the start
  writes again as `3.1`); `orders.csv`, `order-contents.toml` and the three settings files say *None*, as
  none of them had another version in a data folder this copy reads
  ([D-UI-32](../../software-design/decisions/ui-screens.md)). No stored data changed; no migration. The
  changelog entry, under *Settings*: `[Fixed] Version support names the versions each file migrates
  from`. What to look at: Settings › Version support; the owner's answer goes into
  `docs/reviews/ui.md`.

- **Handoff of 2026-12-10 — v0.9.0-beta.4: the versions in Settings as a table, Version
  support.** The owner's words of 2026-12-10: see how the about version support is made in the
  olshop-manager repo, and adjust the about page to view versions like that too. Settings now ends with
  *Version support*, a table under its own heading as the manager's: a row a stored file, *File*,
  *Version* and *Migration* ([D-UI-32](../../software-design/decisions/ui-screens.md)). *Version* is the
  schema this copy writes and, muted, the oldest Packing whose saved file it reads, *3.1 (v0.8.0 or
  later)*, taken from the record in the note of `app/CHANGELOG.md`; *Migration* is *None* on every row,
  because this copy converts no file of an older major (the start's **Migrate** of a `3.0` date stays as
  it was). *About* keeps Version, Built and PDFium; the six rows *day.toml schema 3.1* and the like are
  gone. No stored data changed; no migration. The changelog entry, under *Settings*: `[Improved] The
  stored files' versions are a table, Version support`. What to look at: Settings, at the end, in both
  themes; the owner's answer (good, or what to change, such as names in place of the file names, or the
  Migration column left out while it says only None) goes into `docs/reviews/ui.md`. The user guide's
  picture `images/09-settings.png` still shows the old rows: it is taken again with the next screenshots.

- **Handoff of 2026-12-09, last — v0.9.0-beta.3: the picks name the item on every row, on the
  screen and in the PDFs; an opened item's variants indented.** The owner's words of 2026-12-09: the
  PDF is much better now, but the pick summary still needs rework; the pick summary table in the app also
  looks ugly; improve the layout, in the app first, the PDF later when the app's is good. A first try
  drew each item as a line with its variations in boxes side by side; the owner found it harder to see
  than the table, and it broke the Variants view, where each
  variation is a row of its own. The owner chose the previous table with the names repeated instead of
  blank: one row a variation, every row of the Summary screen and the Summary page now shows its item's
  name ([D-UI-31](../../software-design/decisions/ui-screens.md)). Then: the items view still needs
  improvement, the variant too far from the units; a tree-like layout, the variant in the same column,
  indented as a sub item, without the tree's lines. One row an item, an opened item's variations now
  stand indented under its name. A card list of the variations, the name on top and the variation under
  it, was tried on the owner's asking and shown in chat; the owner found it uglier than expected and kept
  the table, so nothing of it is in the app. Then: rework the PDF to match. The summary PDFs' pick pages
  now print the item's name on every row too, a rule under each row, a row that does not fit starting the
  next page. No stored data changed; no migration. Built as `0.9.0-beta.3` with the previous handoff's
  work; its changelog entry has, under *Batch and day summary* and *Summary page*: `[Improved] The pick
  summary names the item on every row` and `[Improved] An opened item's variants stand under its
  name`; the pick pages of the PDFs are under *Summary PDFs*. What to look at: the pick summary of a
  busy date, sorted by item and by units, and in Items with an item opened, and the pick pages of a
  saved summary PDF; the owner's answer (good, or what to change) goes into `docs/reviews/ui.md`.

- **Handoff of 2026-12-09, later — in v0.9.0-beta.3: the Sort rule table's column *Label order*;
  a long group code apart from its name; the summary PDFs' pick pages and the day summary's inputs
  reworked.** The owner's words of 2026-12-09: strange that the column isn't named Label Order; fix it.
  Then: the sort rule's group code and name have no space between them, as if a code were only one or two
  characters; fix it. Both: don't build yet, the owner reviews other parts first. Then: the day summary
  PDF's layout breaks so badly, obviously the pick summary, and it is way too ugly; improve the layout too.
  The summary's Sort rule table now heads its third column *Label order* (was *Labels*), and holds a
  group's code and name in cells of their own, the names in line right of the longest code. The same fault
  was in the facts rows (a day summary's `1-PAGI-SEKALI`), in a content's number (`PAGI-SEKALI-12`, broken
  over lines) and in the summary PDFs, whose key column was a fixed 15 mm: a PDF now has one key column as
  wide as its longest key, so every part's texts stand in line. The pick pages of every summary PDF are one
  table as on the screen, *Units*, *Item*, *Variant*, a rule under each row (the latest handoff: the name
  on every row); the day summary's inputs stand under a line per batch, *Batch 14 · 1 file*
  ([D-LABEL-32](../../software-design/decisions/summaries.md)). No stored data changed; no migration. The
  `0.9.0-beta.3` entry of `app/CHANGELOG.md` has, under *Batch and day summary*:
  `[Improved] The sort rule's third column is named Label order` and `[Fixed] A long group code no longer
  runs into its name`, and under *Summary PDFs*: `[Fixed] A long group code no longer runs into its text`,
  `[Improved] The pick summary is one table as on the screen` (detail: units, item and variant in columns
  of their own under their heads, the item's name on every row, a rule under each row; no more variants
  broken over three lines) and `[Improved] The day summary's inputs stand under a line per batch`. What
  to try once built: **Save to PDF** of a day's summary with many batches: the pick pages, the inputs,
  and the names of every batch in line. The owner's findings on beta.2 go into `docs/reviews/ui.md`.

- **Handoff of 2026-12-09 — v0.9.0-beta.2: Migration and To do in the changelog; dates read when
  needed; the sort rule's label order on the summary.** The owner's words of 2026-12-09: Breaking is not
  what the owner has in mind, the owner wants a mark that a migration is required, for a version whose data
  the previous one cannot read ([D-APP-49](../../software-design/decisions/versions.md)); to start faster,
  read only the current month's label data at start and the rest on demand, remembered so nothing is parsed
  twice ([D-APP-15](../../software-design/decisions/app-features.md)); the summary view did not show the
  sort rule's label order, and looked a bit ugly
  ([D-LABEL-31](../../software-design/decisions/summaries.md)). No stored data changed; no migration. What
  to try: (1) **Start** on a data folder with many months: the dates list opens at once with this month's
  counts; unfold an older month and its counts come, at once the second time. Search's *Reprinted* mark,
  the Archive page and a reprint work as before, except that a reprint marks an order only when it was made
  on or after the order's date. (2) Settings › About › **View Changelog**: the legend reads *Migration*,
  *To do* and the kinds; no version is marked *Migration* yet. (3) A batch's **Summary**: the Sort rule card
  says *Labels: …* under its head, then each group under *Group*, *Filter*, *Labels*; at the laptop's size
  Accounts and Couriers stand one above the other with their names whole; a group with one order says
  *1 order · 1 unit*. (4) **Save to PDF** of that summary: the Sort rule section's *Labels:* line under its
  bar; it saves without a finding (V6 reads *1 order* and the older *1 orders*). Built in `var/` by
  `bash tools/make-portable.sh`, and sent in chat as a 7z. Findings go into `docs/reviews/ui.md`.

- **Handoff of 2026-12-08 — v0.9.0-beta.1: the first beta.** The owner's words of 2026-12-08:
  bump the version to beta. The program is the same as v0.9.0-alpha.16; only the version changed, and the
  next builds of 0.9.0 are `0.9.0-beta.N`. No stored data changed; no migration. What to try: Start and
  Settings › About show *v0.9.0-beta.1*; **View Changelog** shows the beta.1 entry on top; the tries of
  alpha.16 below still apply. Built in `var/` by `bash tools/make-portable.sh`, and sent in chat as a 7z.
  Findings go into `docs/reviews/ui.md`.

- **Handoff of 2026-12-08 — v0.9.0-alpha.16: Search's Open on the group PDF again; the changelog
  rewritten.** The owner's words of 2026-12-08: Open should be the output again (D-UI-30, now the
  reversal); the changelog was a mess, hard to understand, its scope unclear; it must be proper, useful,
  correct and easy to understand, the layout and tags improved (D-APP-49). The owner left the layout and the
  tags to the agent: each build lists its changes under the page or output they touch (a fixed list), each
  with one kind (New, Improved, Fixed, Changed, Removed), *Breaking* when the owner must act, a headline and
  a line of detail; UI, Backend and Data are gone. Every entry since alpha.1 was rewritten and checked
  against its build's commit. No stored data changed; no migration. What to try: (1) **Search**: **Open**
  shows the group PDF at the order's page. (2) Settings › About › **View Changelog**: the legend, *This
  version* on the newest card, the page headings in each card; tell whether any entry is unclear or wrong.
  **Not built in `var/`**: a 7z built in the cloud with MinGW was sent in chat (it needs
  `WebView2Loader.dll` beside `Packing.exe`); `bash tools/make-portable.sh` builds the usual one. Findings
  go into `docs/reviews/ui.md`.

- **Handoff of 2026-12-08 — v0.9.0-alpha.15: Search opens the input PDF; each group says its
  label order on the summary.** The owner's words of 2026-12-08: Search's **Open** shows the input PDF,
  not the output (D-UI-30); the label order rule is added to the summary page and PDF, where the owner chose
  a line under each group (D-LABEL-31). No stored data changed; no migration. What to try: (1) **Search**:
  **Open** on a card shows the label PDF it was read from at the order's page, its title the name the file
  had when chosen (*labels_1.pdf*); **Open with default app** opens the stored copy in the date folder.
  (2) **Summary** of a batch: under each group's head, *Labels: Legacy order*, or a group's own order or the
  rule's in words; the day summary's order contents have none. (3) The summary PDF's group pages: the same
  line under each bar, wrapped when long; V6 still passes. **Not built in `var/`**: a 7z built in the cloud
  with MinGW was sent in chat (it needs `WebView2Loader.dll` beside `Packing.exe`); `bash
  tools/make-portable.sh` builds the usual one. Findings go into `docs/reviews/ui.md`.

- **Handoff of 2026-12-08 — v0.9.0-alpha.14: the label order as rows, and the legacy order.**
  The owner's words of 2026-12-08, after alpha.13 (D-RULES-9): the editor was ugly; the order of before is
  the *legacy order*, and it could not be built from the other fields. The owner chose a **Use legacy order**
  button, a rule with no label order using it until v0.10, labels still tied keeping only the order read,
  and the editor as rows. The new field *Order content* builds the legacy order exactly: *Orders of the
  same content High to low, then by Order content A to Z*. From now on the work goes straight to `main`
  (the owner's words). No migration. What to try: (1) **Sort rules**: the rows, ↑ ↓ to change which field
  comes first, × greyed on the last row, **Use legacy order** greyed when the order is that already; a
  group's **Own label order** opens its rows under the tick. (2) **Plan**: *Label order* reads *Legacy
  order* in one line; **Change** opens the rows, **Done** closes them; a group's ▸ shows its order
  contents with *30 orders* on one line. (3) A chain such as *Ship by Earliest first* alone: orders of one
  date stay in the order read. **Not built in `var/`**: a 7z built in the cloud with MinGW was sent in chat
  (it needs `WebView2Loader.dll` beside `Packing.exe`); `bash tools/make-portable.sh` builds the usual one.
  Findings go into `docs/reviews/ui.md`.

- **Handoff of 2026-12-08 — v0.9.0-alpha.13: the order of the labels in a group PDF.** The
  owner's words of 2026-12-08 (D-RULES-9): a sort rule also sets the order of the labels, a chain of
  fields each high to low or low to high, the first the main sort and each next one a sub-sort; any field
  of a filter, order fields too. The owner chose a rule's label order for all its groups with a group's
  own instead, both changed for one batch on **Plan** (making it *Custom - Batch n*), and the batch keeping
  it in its rule snapshot in `day.toml`. A new rule sorts as before (orders of the same content, most
  first). No migration: a file without a label order reads as before, and the default is written as no
  key. **Not built in `var/`**: built in a cloud session; the owner runs `bash tools/make-portable.sh`.
  What to try: (1) **Sort rules**: *Label order* under the switch, **Then by** for a sub-sort, the ×
  to take one away; **Own label order** under a group's filter; **Save** writes `label_order` into
  `config.toml` and keeps its comments. (2) **Plan**: the bar *Label order* over the rows, and **▸** on a
  group for its own order and its order contents in printing order; a change names the plan *Custom -
  Batch n*, and the next batch starts from the rule again. (3) A saved batch: the group PDFs in that order;
  a field such as *Ship by* putting the same items apart gives a row each in the summary PDF. Findings go
  into `docs/reviews/ui.md`.

- **Handoff of 2026-12-08 — v0.9.0-alpha.12: no dates on Accounts.** The owner's words of
  2026-12-08 (D-UI-29): the order counts need not show on Accounts, as the Summary page shows them; the
  owner chose to take the whole Dates part off. The per-date shop counts read when the data folder opens
  went with it. **Not built in `var/`**, like alpha.11: the next session with room runs `bash
  tools/make-portable.sh` first. No migration. What to try once built: (1) **Accounts**: the name and the
  shops only, opening at once; (2) **Summary** with an account chosen gives its orders; (3) the alpha.11
  steps below. The user guide's picture `images/11-accounts.png` still shows the dates: it is taken again
  with the next screenshots. Findings go into `docs/reviews/ui.md`.

- **Handoff of 2026-12-07 — v0.9.0-alpha.11: items in columns, by variant or by item.** The
  owner's words of 2026-12-07 (D-UI-28): the days packed are not worth a figure; the items should also show
  one row an item with its variants opened and closed, and a name and its variants apart in a proper
  table, Search taken as the reference. The owner chose the PDF's pick pages in columns one row a variant,
  and variants as the first view. **Not built in `var/`**: the release build ran out of memory (the WSL
  virtual machine held most of it), and the owner chose to commit without it; the next session with room
  runs `bash tools/make-portable.sh` first. No migration. What to try once built: (1) **Day summary**: the
  picks under *Units*, *Item*, *Variant*, an item's name over its variants; **Items** at the card's head
  totals each item, a click on its name opens its variants; the choice stays on the next summary. (2) The
  order contents: each item as *×2*, the name, the variant. (3) **Save to PDF**: the pick pages in the same
  columns. (4) **Summary** in the title bar: three figures, no days packed. Findings go into
  `docs/reviews/ui.md`.

- **Handoff of 2026-12-07 — v0.9.0-alpha.10: a summary of several dates.** The owner's words of
  2026-12-07 (D-UI-27): a **Summary** in the title bar that sums up several dates, designed with care and
  consistent with the other screens; the day and batch summary adapt to the new design where their contents
  differ. Built in `var/`; no migration. What to try: (1) **Summary** in the title bar: *Last 7 days* opens
  with the figures, the orders per day as a chart (point at a column for its counts, click it to open that
  date), the accounts and couriers side by side with their share, the items most packed first and the order
  contents; **Table** lists the dates. (2) *All days* on the whole data folder: the bar *Reading the dates*
  with **Cancel**, which keeps what was shown; over many months a column holds a week or a month. (3)
  **Custom** dates and an account from the list; **Save to PDF** saves the summary as shown. (4) **Day
  summary** and a batch's **Summary**: the figures on top and the accounts and couriers side by side.
  Findings go into `docs/reviews/ui.md`. Not decided for you: the chart counts orders (not units) per day,
  and the table lists the dates oldest first, as the PDF does.

- **Handoff of 2026-12-04 — v0.9.0-alpha.9: Print back on the viewer's toolbar.** The owner's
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

## By v0.10, in the owner's words

- **The legacy order goes** (D-RULES-9, 2026-12-08): from v0.10 a rule or group with no label order does
  not sort its labels; until then it uses the legacy order. It changes what a stored file means, so ask the
  owner then whether rules without a label order get the legacy order written in by that version's
  migration.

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
