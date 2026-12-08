# Changelog

What changed in each build, newest first, in the owner's words. **View Changelog** in Settings › About
shows the builds of the running version's minor version (`0.9.0-alpha.1` to `0.9.x`).

Every build adds its heading, `## <version> — <date>`, and one line per change: `- `, its tags in brackets,
then plain text (`- [Improved, UI] Accounts: …`). The tags, in this order: **Breaking** (the owner must do
something or works differently), **New**, **Improved** or **Bug fix** (at least one), and where it changed:
**UI** (a screen), **Backend** (the reading, sorting and PDFs behind the screens), **Data** (the stored
files). A release (`0.9.0`) replaces the alpha, beta and rc headings of its version with one heading of its
own that sums them up, its lines tagged afresh.

## 0.9.0-alpha.15 — 2026-12-08

- [Improved, UI] Search: Open shows the label PDF the order was read from, at the order's page, titled
  with the name the PDF had when it was chosen; the card still names the group PDF's page.
- [New, UI, Backend] Summary and the summary PDF: under each group, a line says how its labels are
  ordered: Labels: Legacy order, or the group's own order or the rule's in words (Labels: Total quantity
  High to low, then by Product name A to Z).

## 0.9.0-alpha.14 — 2026-12-08

- [Breaking, Improved, Backend] A label order is now the whole order: labels the chosen fields leave tied stay in the
  order they were read, and orders with the same items stay together only when Order content is in the
  order. A rule with no label order still sorts as before.
- [New, UI] Sort rules and Plan: Use legacy order puts back the order of before, Orders of the same content
  High to low, then by Order content A to Z; Order content (the items as text) is a new field to sort by.
- [Improved, UI] The label order is drawn as numbered rows, Sort by then Then by, each with its direction
  as a switch and ↑ ↓ to change which field comes first. Plan shows the batch's order in one line, Legacy
  order or the fields in words, with Change to open it.
- [Bug fix, UI] An icon or a plain button that cannot be pressed is greyed, as other buttons are; a group's
  order contents on Plan show their count on one line.

## 0.9.0-alpha.13 — 2026-12-08

- [New, UI] Sort rules: a rule has a label order, the order of the labels inside each group PDF: a field
  and its direction, then by the next, each one ordering only the labels the ones before left tied (Total
  quantity High to low, then by Different items High to low, then by Product name A to Z). A group may
  have its own order instead of the rule's.
- [New, UI] Plan: the batch's label order over the groups, and a group's own under its ▸, both changed for
  this batch only, which saves it as Custom.
- [Improved, Backend] Labels can be sorted by any field of a filter, Ship by or Courier included; orders
  with the same items that such a field puts apart show as rows of their own in the summary PDF. A rule
  with no label order sorts as before, most orders of the same items first.
- [Improved, Data] config.toml and a batch's sort rule in day.toml keep the label orders as
  `label_order = ["total_quantity desc", "name asc"]`; files without one read as before, so nothing is
  migrated.

## 0.9.0-alpha.12 — 2026-12-08

- [Improved, UI] Accounts shows an account's name and shops only: its dates and their order counts are
  gone, as the Summary page shows an account's orders with that account chosen.
- [Improved, Backend] Opening the data folder no longer counts every date's orders by shop, so less is
  read at start.

## 0.9.0-alpha.11 — 2026-12-07

- [Improved, UI] The items of a summary show the name and the variant in columns of their own; Items at
  their head totals each item over its variants, which open under it with a click. Order contents show
  each item as Search does: the quantity, the name, the variant.
- [Improved, UI] The Summary page no longer shows the days packed.
- [Improved, Backend] The pick pages of a summary PDF print the name and the variant in columns, the name
  once over its variants; the PDF of several dates no longer counts its days.

## 0.9.0-alpha.10 — 2026-12-07

- [New, UI] Summary in the title bar shows the totals of several dates: the last 7 or 30 days, this month,
  last month, all days or dates you pick, of all accounts or one. Figures on top, the orders per day as a
  chart or a table (a click opens that date), the accounts and couriers with their share, the units per
  item and the order contents; Save to PDF saves it where you choose. Cancel stops a long reading.
- [Improved, UI] The batch and day summary show their totals as figures on top, and the accounts and
  couriers side by side with their share of the orders; long tables are drawn as you scroll.

## 0.9.0-alpha.9 — 2026-12-04

- [Bug fix, UI] The PDF viewer of a label PDF is a little wider, so Print is on its toolbar again, not under
  the ⋯ menu.

## 0.9.0-alpha.8 — 2026-12-02

- [Improved, UI] The PDF viewer is as wide as the page and a little more, not the whole window, and its
  button reads Open with default app.

## 0.9.0-alpha.7 — 2026-12-02

- [New, UI] The summary names the shops of each input: a Shops column in the Inputs table, and the shops after
  the file name in the summary PDFs and the day summary.
- [New, Data] Each input in `day.toml` keeps its shops (`day.toml` 3.1).
- [Breaking, New, UI, Data] Dates saved by older versions are listed at start, file by file, and nothing is
  written until you choose Migrate or Open read-only; Migrate writes their `day.toml` again, with progress.

## 0.9.0-alpha.6 — 2026-12-02

- [New, UI] Open shows a group PDF, summary PDF or reprint inside the app, with zoom, pages and search; its
  own Open sends the file to the PC's PDF viewer. In Search, Open shows the order's group PDF at its label.

## 0.9.0-alpha.5 — 2026-12-02

- [Improved, UI] Nothing changes on the screens: the Day, Plan, Sort rules and Settings screens are now tested
  as drawn and pressed, so a broken button is caught before a build.

## 0.9.0-alpha.4 — 2026-12-02

- [New, UI] Changelog: each change has tags saying what it is (New, Improved, Bug fix, Breaking) and where
  (UI, Backend, Data), and each build's head shows its tags with how many changes carry each.

## 0.9.0-alpha.3 — 2026-12-02

- [Improved, Backend] Nothing changes on the screens: the program's code and its checks were tidied.

## 0.9.0-alpha.2 — 2026-12-01

- [Bug fix, UI] Accounts: a month of five-digit orders no longer runs into its word; the counts have room for six digits.
- [Improved, UI, Backend] Accounts: each date's orders per shop are counted once when the program starts, after the panel's
  dates, and kept; another account, or Accounts opened again, shows its dates at once.

## 0.9.0-alpha.1 — 2026-12-01

- [New, UI] Settings › About has View Changelog: the changes of every build since v0.8, newest first.
