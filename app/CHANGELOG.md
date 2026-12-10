# Changelog

What changed in each build, newest first. **View Changelog** in Settings › About shows the builds of the
running version's minor version (`0.9.0-alpha.1` to `0.9.x`), so after a release it shows only the
release's own entries.

How to write an entry (the tests check the form):

- Each build adds `## <version> — <date>` at the top. A release (`0.9.0`) replaces its version's alpha,
  beta and rc entries with one entry that sums up what changed since the previous release, written afresh.
- Right under the heading, before its first area, the version's marks, a line each:
  - `Migration` when the version before it cannot open what it saves (the data folder's files once this
    version wrote them, and every copy or backup of them): exactly when the build raises the X of a saved
    file's schema `X.Y`. A raise of Y is no migration: the version before still opens the date, for viewing
    only. A release is marked when any of its builds was.
  - `No longer opens <version> and older` when this version stops reading the data of an older one.
- Under it, a `### <area>` heading for each page or output the build changed, in this order: Start, Day
  screen, Reading labels, Plan screen, Group PDFs, Batch and day summary, Summary page, Summary PDFs,
  Search, Accounts, Sort rules, Settings, PDF viewer, Changelog, Data files, Whole app.
- Under an area, one `- [Kind] Headline` line per change: what the owner sees, in plain words, short,
  without a full stop. The kind is one of New (added), Improved (works better), Fixed (a fault put right),
  Changed (works differently than before) or Removed (taken out). Add `To do` (`[New, To do]`) when the
  change asks the owner for a step, once, without which something is missing or wrong; its headline names
  the step. Something that works differently or is gone is only its kind, Changed or Removed.
- The indented lines under a change are its detail: how it works or why, in a sentence or two, naming the
  buttons as the screen names them.

The X of each saved file's schema and the version that raised it last (0.8.0 for an X older than this
changelog). A build that raises an X changes its line here and is marked `Migration`; a release names
itself in place of its builds. The tests compare these lines with the code:

- `day.toml` 3 since 0.8.0
- `orders.csv` 2 since 0.8.0
- `order-contents.toml` 1 since 0.8.0
- `parser.toml` 1 since 0.8.0
- `config.toml` 1 since 0.8.0
- `packing-app.toml` 1 since 0.8.0

## 0.9.0-rc.1 — 2026-12-10

### Start
- [Improved] The question about dates in an older format is short and plain
  It says why to migrate them, with a short note that older versions may not open or change them
  afterwards. Details shows what changes and the dates.

## 0.9.0-beta.5 — 2026-12-10

### Settings
- [Fixed] Version support names the versions each file migrates from
  `day.toml` says 3.0, which Migrate writes again as 3.1. None means this copy cannot migrate that
  file.

## 0.9.0-beta.4 — 2026-12-10

### Settings
- [Improved] The stored files' versions are a table, Version support
  A row a file: the version this copy writes, then the oldest Packing whose saved file it reads, as
  `3.1 (v0.8.0 or later)`, and the older versions it migrates (none). About keeps Version, Built and
  PDFium.

## 0.9.0-beta.3 — 2026-12-09

### Batch and day summary
- [Improved] The pick summary names the item on every row
  In Variants, each variant is a row of its own with its item's name, so a row reads on its own when
  sorted by Units.
- [Improved] An opened item's variants stand under its name
  In Items, a click on an item's name shows its variants indented under the name, next to their units.
- [Improved] The sort rule's third column is named Label order
  It was named Labels.
- [Fixed] A long group code no longer runs into its name
  The sort rule, the facts and the order contents keep a group's code apart from its name, the names in
  line after the longest code.

### Summary page
- [Improved] The items name the item on every row
  In Variants, each variant is a row of its own with its item's name.
- [Improved] An opened item's variants stand under its name
  In Items, a click on an item's name shows its variants indented under the name, next to their units.

### Summary PDFs
- [Improved] The pick summary is one table as on the screen
  Units, Item and Variant in columns of their own under their heads, the item's name on every row and a
  rule under each row. Variants no longer break over three lines.
- [Improved] The day summary's inputs stand under a line per batch
  "Batch 14 · 1 file" in bold, then that batch's files and its ledger.
- [Fixed] A long group code no longer runs into its text
  The codes of every part stand in one column as wide as the longest, so the names of every batch stand
  in line.

## 0.9.0-beta.2 — 2026-12-09

### Start
- [Improved] Starts faster with many months of dates
  Only this month's dates and the open date's month are read at start. An older month is read the
  first time you unfold it in the dates list, and kept until its files change.
- [Improved] The migration question says what the older version can still do
  It ends with "Afterwards that version opens them for viewing only."

### Batch and day summary
- [New] The sort rule shows its label order
  Under the Sort rule heading: "Labels: Legacy order", or the rule's order in words.
- [Improved] The sort rule as a table
  Each group under Group, Filter and Labels: its filter or "Every order left", and its own label order
  or "As the rule". The lines of Warnings and Versions use the card's whole width.
- [Fixed] Account names no longer break into single letters on a small screen
  Accounts and Couriers stand one above the other when the window is too narrow for both side by side.
- [Fixed] A group with one order says "1 order · 1 unit"
  It said "1 orders · 1 units".

### Summary PDFs
- [New] The sort rule shows its label order
  The Sort rule section prints "Labels: …" under its bar; a group with its own label order says it after
  its filter.
- [Fixed] One order, unit or group is counted in the singular
  In the heading's counts and each group's bar: "1 order · 1 unit".

### Search
- [Changed] Reprint marks count only reprints from the order's date on
  An order saved again on a later date no longer shows the reprints made before that date.

### Changelog
- [Changed] Migration and To do replace Breaking
  A version whose dates the version before cannot open is marked Migration, in red, with a line naming
  that version and what to do before you update. To do after a headline marks a step you must take once.

## 0.9.0-beta.1 — 2026-12-08

### Whole app
- [Changed] The first beta of 0.9.0
  The program is the same as 0.9.0-alpha.16; only its version changed, to v0.9.0-beta.1. The next builds
  of 0.9.0 are betas.

## 0.9.0-alpha.16 — 2026-12-08

### Search
- [Changed] Open shows the group PDF again
  Open on a search result shows the order's group PDF at the order's page, as it did before
  0.9.0-alpha.15.

### Changelog
- [Improved] Easier to read, sorted by page
  Each build lists its changes under the page or output they touch, each with a tag for its kind (New,
  Improved, Fixed, Changed, Removed), a short headline and a line of detail. Breaking marked a change you
  must act on; 0.9.0-beta.2 replaced it with Migration and To do. Every earlier entry was rewritten this
  way.

## 0.9.0-alpha.15 — 2026-12-08

### Batch and day summary
- [New] Each group shows how its labels are sorted
  A line under the group's heading: "Labels: Legacy order", or the group's own label order or the
  rule's in words, such as "Labels: Total quantity High to low, then by Product name A to Z".

### Summary PDFs
- [New] Each group shows how its labels are sorted
  The batch's summary PDF prints the same "Labels: …" line under each group's bar.

### Search
- [Changed] Open shows the label PDF the order was read from
  Open on a search result shows the input label PDF at the order's page, titled with the file's
  original name. Undone in 0.9.0-alpha.16.

## 0.9.0-alpha.14 — 2026-12-08

### Plan screen
- [Improved] The batch's label order in one line
  It reads "Legacy order", or the fields in words; Change opens the editor under it and Done closes it.
- [Fixed] A group's order counts no longer wrap
  Under a group's ▸, each order content's count ("30 orders") stays on one line.

### Group PDFs
- [Changed] Labels follow only the fields of the label order
  Labels the chosen fields leave tied now keep the order they were read in. Orders with the same items
  stay together only when Order content is in the order. A rule without a label order still sorts as
  before.

### Sort rules
- [Improved] The label order is edited as rows
  One numbered row per field, "Sort by" then "Then by": the field, its direction as a two-way switch,
  ↑ ↓ to move it and × to remove it. The button Then by adds a row.
- [New] Use legacy order, and the Order content field
  Use legacy order fills in the order of before: Orders of the same content High to low, then Order
  content A to Z. Order content, an order's items as text, is a new field to sort by. Both are on the
  Plan screen too.

### Whole app
- [Fixed] Buttons that cannot be pressed look greyed out
  Icon buttons and plain buttons now show when they are disabled, as the other buttons do.

## 0.9.0-alpha.13 — 2026-12-08

### Plan screen
- [New] Change the label order for one batch
  The batch's label order stands above the groups, and a group's own order under its ▸. A change applies
  to this batch only, which is then saved with the rule "Custom - Batch n".

### Group PDFs
- [New] Labels are sorted by the label order
  The labels inside each group PDF follow the label order of the group, or of its sort rule. A rule
  without a label order sorts as before: the contents with the most orders first.

### Summary PDFs
- [Improved] A content split by the label order gets a row for each part
  When the label order puts orders with the same items apart, for example by Ship by, each part is a row
  of its own, numbered A-1, A-2 and so on.

### Sort rules
- [New] Label order: the order of the labels inside each group PDF
  A rule sorts its labels by a field and its direction (Total quantity High to low), then by more fields,
  each ordering only the labels the ones before left tied. Any filter field can be used, Ship by and
  Courier included. A group can have its own order instead of the rule's.

### Data files
- [New] Label orders are kept in `config.toml` and `day.toml`
  As `label_order = ["total_quantity desc", "name asc"]` in a rule or a group, and in each batch's copy
  of its rule. Files without one read as before, so nothing needs migrating.

## 0.9.0-alpha.12 — 2026-12-08

### Start
- [Improved] The data folder opens with less reading
  Opening a data folder no longer counts every date's orders by shop; only Accounts used those counts.

### Accounts
- [Removed] The dates and their order counts
  Accounts shows each account's name and shops only. To see an account's orders, open Summary in the title
  bar and choose that account.

## 0.9.0-alpha.11 — 2026-12-07

### Batch and day summary
- [Improved] Items show their name and variant in separate columns
  The switch Variants | Items at the head of the items shows one row per variant, or one row per item
  with its total; click an item to show its variants. Order contents list each item as Search does:
  quantity, name, variant.

### Summary page
- [Improved] Items show their name and variant in separate columns
  The same columns and Variants | Items switch as on the batch and day summary.
- [Removed] Days packed
  The figures no longer count the days packed.

### Summary PDFs
- [Improved] The pick pages print Item and Variant columns
  An item's name is printed once over its variants. The PDF of the Summary page no longer counts its days.

## 0.9.0-alpha.10 — 2026-12-07

### Batch and day summary
- [Improved] Totals as figures, accounts and couriers side by side
  The orders, units and group PDFs stand as figures at the top; the accounts and couriers stand side by
  side, each with its share of the orders. Long tables load as you scroll.

### Summary page
- [New] Summary in the title bar: totals over a range of dates
  Choose the last 7 or 30 days, this month, last month, all dates or your own dates, for all accounts or
  one. It shows the totals as figures, the orders per day as a chart or a table (click a date to open
  it), the accounts and couriers with their shares, the units per item and the order contents. Save to
  PDF saves it where you choose; Cancel stops a long read.

## 0.9.0-alpha.9 — 2026-12-04

### PDF viewer
- [Fixed] Print is back on the toolbar for label PDFs
  A label PDF made the viewer so narrow that Print moved under the ⋯ menu; the viewer is now wide enough
  to keep it on the toolbar.

## 0.9.0-alpha.8 — 2026-12-02

### PDF viewer
- [Improved] The viewer is as wide as the page
  It is as wide as the PDF's page plus a margin, not the whole window. Its button is renamed Open with
  default app.

## 0.9.0-alpha.7 — 2026-12-02

### Start
- [New] Dates saved by an older version are migrated when you choose
  At start, the dates saved by an older version are listed, file by file, and nothing is written until
  you choose Migrate or Open read-only. Migrate writes their `day.toml` again, showing its progress.

### Batch and day summary
- [New] The shops of each label file
  The Inputs table has a Shops column: the shops whose orders are in each label PDF.

### Summary PDFs
- [New] The shops of each label file
  The batch's summary PDF and the day summary print the shops after each label file's name.

### Data files
- [New] `day.toml` keeps the shops of each label file
  Each input in `day.toml` lists its shops (`day.toml` schema 3.1); older dates get them when migrated.
  0.9.0-alpha.6 still opens a migrated date, for viewing only.

## 0.9.0-alpha.6 — 2026-12-02

### Day screen
- [New] Open shows a PDF inside the app
  Open on a group PDF, summary PDF or reprint shows it in the app's PDF viewer instead of the PC's.

### Search
- [Improved] Open shows the order's label
  Open on a search result shows the order's group PDF in the app's viewer, at the page of that order.

### PDF viewer
- [New] A PDF viewer inside the app
  It has zoom, pages and search. Its own Open button sends the file to the PC's PDF viewer; Escape or ✕
  closes it.

## 0.9.0-alpha.5 — 2026-12-02

### Whole app
- [Improved] More automatic tests; nothing you see changes
  The Day, Plan, Sort rules and Settings screens are now tested as drawn and clicked, so a broken button
  is caught before a build is made.

## 0.9.0-alpha.4 — 2026-12-02

### Changelog
- [New] Tags on each change
  Each change was tagged with its kind (New, Improved, Bug fix, Breaking) and where it changed (UI,
  Backend, Data). 0.9.0-alpha.16 replaced them with a kind per change and a heading per page.

## 0.9.0-alpha.3 — 2026-12-02

### Whole app
- [Improved] Code tidied; nothing you see changes
  The program's code and its automatic checks were tidied.

## 0.9.0-alpha.2 — 2026-12-01

### Accounts
- [Improved] The dates show at once
  The orders per shop of each date are counted once when the program starts and kept, so another
  account, or Accounts opened again, shows its dates without waiting.
- [Fixed] Large monthly counts no longer run into their word
  A month with 10,000 orders or more overlapped the word after it; the counts now have room for six
  digits.

## 0.9.0-alpha.1 — 2026-12-01

### Settings
- [New] View Changelog
  Settings › About has a View Changelog button: what changed in each build since v0.8, newest first.
