# Changelog

What changed in each build, newest first. **View Changelog** in Settings › About shows the builds of the
running version's minor version (`0.9.0-alpha.1` to `0.9.x`), so after a release it shows only the
release's own entries.

How to write an entry (the tests check the form):

- Each build adds `## <version> — <date>` at the top. A release (`0.9.0`) replaces its version's alpha,
  beta and rc entries with one entry that sums up what changed since the previous release, written afresh.
- Under it, a `### <area>` heading for each page or output the build changed, in this order: Start, Day
  screen, Reading labels, Plan screen, Group PDFs, Batch and day summary, Summary page, Summary PDFs,
  Search, Accounts, Sort rules, Settings, PDF viewer, Changelog, Data files, Whole app.
- Under an area, one `- [Kind] Headline` line per change: what the owner sees, in plain words, short,
  without a full stop. The kind is one of New (added), Improved (works better), Fixed (a fault put right),
  Changed (works differently than before) or Removed (taken out); add `Breaking` (`[Changed, Breaking]`)
  when the owner must do something, or something relied on works differently.
- The indented lines under a change are its detail: how it works or why, in a sentence or two, naming the
  buttons as the screen names them.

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
  Improved, Fixed, Changed, Removed), a short headline and a line of detail. Breaking marks a change you
  must act on. Every earlier entry was rewritten this way.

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
- [Changed, Breaking] Labels follow only the fields of the label order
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
- [New, Breaking] Dates saved by an older version are migrated when you choose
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
