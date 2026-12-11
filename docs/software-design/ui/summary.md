# Summary

The summary of a batch or of the open date, shown in the app from the date's records, so it can be read
without writing or opening a PDF ([D-UI-19](../decisions/ui-screens.md)). It is always made from the records:
no summary PDF is kept in the date folder ([D-APP-55](../decisions/date-files.md)). It shows what the PDF shows, in the
same order: the [summary PDF](../labels/summary-pdf.md) of a batch, the [day summary](../labels/day-summary.md)
of a date. Its tables sort, and **Save to PDF** saves it as shown where the owner chooses
([D-UI-23](../decisions/ui-screens.md)).

```
┌────────────────────────────────────────────────────────────────────────────────────────┐
│  Wed, 7 Oct 2026 (today)                                                               │
│  Summary · Batch 2   [All accounts ▾]     Saved 2026-10-07 …pdf   [Save to PDF] [Back] │
│  ┌ ORDERS ──────┐ ┌ UNITS ───────────────┐ ┌ GROUP PDFS ──┐                            │
│  │ 129          │ │ 141                  │ │ 2            │                            │
│  │              │ │ 1.1 units an order   │ │              │                            │
│  └──────────────┘ └──────────────────────┘ └──────────────┘                            │
├────────────────────────────────────────────────────────────────────────────────────────┤
│  ▓ Inputs                                                                            ▓ │
│    FILE                         SHOPS                  PAGES   HASH                    │
│    labels_3.pdf                 Toko Alfa                130   3f1c0a9be2d4            │
│    130 pages read · 129 written · 1 left out (1 repeat, 0 saved earlier)               │
│  ▓ 2-A  Sepatu                                                 88 orders · 96 units  ▓ │
│    Labels: Read order                                                                  │
│    NO. ▲   ITEMS                                                         ORDERS        │
│    A-1       ×1  Sepatu Standar Samping Motor        honda                   80        │
│  ▓ Pick summary (units to take from stock)                         [Variants│Items]  ▓ │
│    UNITS   ITEM ▲                                    VARIANT                           │
│       88   Sepatu Standar Samping Motor              honda                             │
│        8   Sepatu Standar Samping Motor              yamaha                            │
└────────────────────────────────────────────────────────────────────────────────────────┘
```

- **Opened** by **Summary** on a batch card (that batch) and **Day summary** on the
  [Day screen](day.md) (the open date). It reads `day.toml`, `orders.csv` and `order-contents.toml` and
  writes nothing into the data folder, so it also works in read-only mode and on a date whose PDFs are gone.
- **The account list** shows *All accounts*, then each account of the batch or date; choosing one shows that
  account's orders only, as its summary PDF does ([summary PDF › One account](../labels/summary-pdf.md#one-account)).
  It is not shown when there is one account.
- **The figures** stand on top as tiles, as on the [Summary page](range-summary.md) ([D-UI-27](../decisions/ui-screens.md)):
  the orders (on a date's, in how many batches), the units and the units an order, the group PDFs.
- **The parts** are those of the PDF, one under the other, each a card under its shaded head: the facts,
  each group with its order contents, the picks; for a date, the batches as their Day cards show them, the
  couriers, the inputs, the day's picks and order contents. **Accounts** and **Couriers** stand side by side
  (stacked when the parts are narrower than 60rem, as at 1093 px with the panel shown; a name wraps
  between its words only), each name with its part of the orders as a bar and a percentage. The page
  scrolls; nothing is cut into pages, and a long table is drawn 100 rows at a time as it is scrolled.
- **Rows of facts** (the warnings, the versions, a day summary's batches) are as the PDF's: a row without a
  key starts at the card's left, and one without counts runs to its right. The keys take the room of the
  card's widest, so a long group code stands apart from its text and the texts stand in line; a content's
  number stays whole on its line, its column as wide as the longest.
- **The sort rule** of a batch says under its head, muted as a group's line, how the labels of a group
  without an order of its own are ordered: *Labels: Read order*, or the rule's order in words. Then a table
  under *Group*, *Filter*, *Label order*: each group's code and name, each in a cell of its own so the names
  stand in line apart from the longest code, its filter (*Every order left*, faint, for the group without
  one) and its own label order (*As the rule*, faint, when it has none)
  ([D-LABEL-31](../decisions/summaries.md#d-label-31--each-group-says-the-order-of-its-labels-under-its-bar)).
- **Inputs** is a table under the heads *File*, *Shops*, *Pages*, *Hash*: each input PDF with the shops of its
  orders ([D-APP-50](../decisions/versions.md); several only for a PDF this app wrote from several shops, empty
  when no order names a sender), its pages and short hash, then a line of where the batch's pages went (*130 pages read · 129 written · 1 left out (1 repeat,
  0 saved earlier)*). On the day summary each batch's files stand under the line *Batch 2 · 1 file*, newest
  batch first.
- **Order contents** (a group's, or the day's) are a table under the heads *No.*, *Items*, *Orders*: each
  item a line as on [Search](search.md), its quantity (*×2*), its name and its variation apart. A batch's
  group has, between its head and the table, one muted line of how its labels are ordered, as its PDF says
  it: *Labels: Read order*, or the group's own order or the rule's in words
  ([D-LABEL-31](../decisions/summaries.md#d-label-31--each-group-says-the-order-of-its-labels-under-its-bar));
  the day's order contents have none.
- **The picks** are a table under *Units*, *Item*, *Variant*: the item's name up to its first `|`, and its
  variation in a column of its own, muted as on Search, empty for none; beside the item's other variations
  it reads *No variant* ([D-UI-28](../decisions/ui-screens.md)). The name's column is as wide as a long
  name, so the variation follows it on a wide window; the order contents' lines do the same. **Variants|Items**
  at the card's head shows them one row a variation, the first view, or one row an item. One row a
  variation: every row shows its item's name, so a row reads on its own in any sort
  ([D-UI-31](../decisions/ui-screens.md#d-ui-31--one-row-a-variation-names-its-item-on-every-row)).
  One row an item: its units over every variation and *3 variants* beside it; a click on its name (a
  chevron before it) opens its variations under it, each with its units, its variation in the *Item*
  column indented under the name as a sub item, with no lines; a second click closes them.
  An item of one variation shows that variation in its row and opens nothing. The view chosen stays while
  the app runs, on every summary.
- A click on a head sorts its table by that column; a second click
  on it turns the order around; the arrow shows on the head in use. The first click on a count starts with
  the most, on a name or a number from A or 1. A content keeps its number in any order, and rows that are
  the same in that column stay in printing order. Picks by item sort by name, then variation; one row an
  item, the items follow the sort, by name or by their units, and their variations the picks' order. A sort
  applies to every group of the summary at once and stays while the screen is open; it starts as the PDF's
  own order (picks by item, contents by number).
- **Save to PDF** asks where to save, offering `{date} Day Summary.pdf`, `{date} Day Summary - {account}.pdf`,
  `{date} Batch {n} Summary.pdf` or `{date} Batch {n} Summary - {account}.pdf`, and saves the summary shown
  there, its picks and order contents in the order shown; nothing opens, and the line *Saved {file}* shows
  beside the button until the summary shown changes. Nothing is written into the data folder. A batch's
  summary is checked before it is kept (V6, [summary PDF](../labels/summary-pdf.md#what-the-verifier-reads));
  a finding keeps nothing and is shown. Like Search's export it writes only the file chosen, so it works in
  read-only mode, on a date made read only and on a date with all PDFs deleted. Closing the dialog saves nothing.
- **Back** returns to the Day screen as it was.
