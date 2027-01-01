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
│  │              │ │ 1.1 units per order  │ │              │                            │
│  └──────────────┘ └──────────────────────┘ └──────────────┘                            │
├────────────────────────────────────────────────────────────────────────────────────────┤
│  ▓ Inputs                                                                            ▓ │
│    FILE                    SHOPS        ORDERS  COMBINED  PAGES  LEFT OUT  HASH        │
│    labels_3.pdf            Toko Alfa       120         1    129         2  3f1c0a9be2d4│
│    1 warning ˅                                                                         │
│    labels_4.pdf            Toko Alfa         9         0      9         0  9b0e51c2aa17│
│    Total                                   129         1    138         2              │
│  ▓ 2-A  Sepatu                                                 88 labels · 96 units  ▓ │
│    Labels: Read order                                                                  │
│    NO. ▲         ITEM                                VARIANT  SKU            LABELS    │
│    A-1       ×1  Sepatu Standar Samping Motor        honda    SELL-SEP-01        80    │
│  ▓ Pick summary (units to take from stock)                         [Variants│Items]  ▓ │
│    ITEM ▲                                            VARIANT  SKU             UNITS    │
│    Sepatu Standar Samping Motor                      honda    SELL-SEP-01        88    │
│    Sepatu Standar Samping Motor                      yamaha   SELL-SEP-02         8    │
└────────────────────────────────────────────────────────────────────────────────────────┘
```

- **Opened** by **Summary** on a batch card (that batch) and **Day summary** on the
  [Day screen](day.md) (the open date). It reads the date's files and
  writes nothing into the data folder, so it also works in read-only mode and on a date whose PDFs are gone.
- **The account list** shows *All accounts*, then each account of the batch or date; choosing one shows that
  account's orders only, as its summary PDF does ([summary PDF › One account](../labels/summary-pdf.md#one-account)).
  It is not shown when there is one account.
- **The figures** stand on top as tiles, as on the [Stats page](range-summary.md) ([D-UI-27](../decisions/ui-screens.md)):
  the orders (on a date's, in how many batches), the units and the units per order, the group PDFs.
- **Orders and labels.** A label can hold two orders ([D-LABEL-37](../decisions/label.md)). What was sold is counted in
  *orders*: the figures, **Accounts**, **Inputs** and the head of each batch on the day summary. What is printed, packed and
  handed over is counted in *labels*: **Couriers**, the groups, **Order contents**. **Inputs** and a batch's head also say how many
  orders are *combined* into another's label, 1 for a label of two, 0 when none is (*129 orders · 1 combined · 156 units*), so
  the orders less the combined are the labels ([D-APP-76](../decisions/date-files.md)).
- **The parts** are those of the PDF, one under the other, each a card under its shaded head: the facts,
  each group with its order contents, the picks; for a date, the batches as their Day cards show them, the
  couriers, the inputs, the day's picks and order contents. **Accounts** and **Couriers** stand side by side
  (stacked when the parts are narrower than 60rem, as at 1093 px with the panel shown; a name wraps
  between its words only), each name with its part of the orders, or of the labels, as a bar and a percentage. The page
  scrolls; nothing is cut into pages, and a long table is drawn 100 rows at a time as it is scrolled.
- **Rows of facts** (the warnings, the versions, a day summary's batches) are as the PDF's: a row without a
  key starts at the card's left, and one without counts runs to its right. The keys take the room of the
  card's widest, so a long group code stands apart from its text and the texts stand in line. A day
  summary's groups draw their labels and contents as their Day card does, the digits under each other. A content's
  number stays whole on its line, its column as wide as the longest.
- **The sort rule** of a batch says under its head, muted as a group's line, how the labels of a group
  without an order of its own are ordered: *Labels: Read order*, or the rule's order in words. Then a table
  under *Group*, *Filter*, *Label order*: each group's code and name, each in a cell of its own so the names
  stand in line apart from the longest code, its filter (*Every order left*, faint, for the group without
  one) and its own label order (*As the rule*, faint, when it has none)
  ([D-LABEL-31](../decisions/summaries.md#d-label-31--each-group-says-the-order-of-its-labels-under-its-bar)).
- **Inputs** is a table under the heads *File*, *Shops*, *Orders*, *Combined*, *Pages*, *Left out*, *Hash*: each input
  PDF with the shops of its orders ([D-APP-50](../decisions/versions.md); several only for a PDF this app
  wrote from several shops, empty when no order names a sender), the orders written from it and how many of them are combined, its pages,
  those in no written copy, and its short hash; under the name of a file that has any, how many errors and
  warnings name it (*1 error · 29 warnings*, each number in its colour, red and amber), rare enough to get
  no column of its own (the room of a window goes to what every file has); not its
  pages written, nor why pages were left out: the summary PDF's line of pages read says those. A 0 combined or left out
  is faint and plain; a 0 of orders is not, as the gap looked for. Shops take a set share, a name never
  broken, its comma with it; the whole file name shows. On a narrow card the shops stand under the name and
  their column folds away. A file's errors and warnings are closed at first; that count, with a chevron, in the link colour of the
  Day screen's links that open a list (its numbers keep red and amber), opens them under its row (a list of
  more than four has **Hide**, alike, under its last line too, to close it where it ends), with no rule between, on the name's own left edge: each error and then each warning,
  the word *Error* (red) or *Warning* (amber), on the first of its kind only, in a column of its own, so
  every message starts on one edge ([D-LABEL-36](../decisions/summaries.md)). The last row, *Total*, in bold, adds up the columns; how many errors and warnings stand under Inputs is
  said in the Warnings part. On the day summary each batch's files stand under its line
  *Batch 2 · 1 file*, newest batch first, which carries the batch's totals the same way and, after its
  name, how many errors and warnings its files have, only when any (*Batch 2 · 1 file · 1 warning*); the day's *Total*
  comes last when it has two batches or more. The column heads, and a batch's line under them, stay in
  view while its files scroll, as the courier rows of [Parse rules](parse-rules.md).
- **Warnings** of a batch lists the errors and then the warnings that name no input, then how many stand
  under Inputs, a line for each, errors first (*1 error under Inputs*, *3 warnings under Inputs*); *none*
  when there is neither.
- **Order contents** (a group's, or the day's) are a table under the heads *No.*, *Item*, *Variant*, *SKU*,
  *Labels*: each item a line as on [Search](search.md), its quantity (*×2*), its name, its variant and its
  Seller SKU apart, no SKU left empty. A content with no item reads *No packing list*. A batch's
  group has, between its head and the table, one muted line of how its labels are ordered, as its PDF says
  it: *Labels: Read order*, or the group's own order or the rule's in words
  ([D-LABEL-31](../decisions/summaries.md#d-label-31--each-group-says-the-order-of-its-labels-under-its-bar));
  the day's order contents have none.
- **The picks** are a table under *Item*, *Variant*, *SKU*, *Units*, the units at the right end as the order
  contents' labels are: the item's short name ([item names](../rules-file/config.md#item-names)), its
  variant in a column of its own, muted as on Search, empty for none, and its Seller SKU as Search's chip;
  beside the item's other variants no variant reads *No variant* ([D-UI-28](../decisions/ui-screens.md)). The name has nearly half
  the card, so most long names stay on one line. **Variants|Items**
  at the card's head shows them one row a variant, the first view, or one row an item. One row a
  variant: every row shows its item's name, so a row reads on its own in any sort
  ([D-UI-31](../decisions/ui-screens.md#d-ui-31--one-row-a-variation-names-its-item-on-every-row)).
  One row an item: its units over every variant and *3 variants* beside it; a click on its name (a
  chevron before it) opens its variants under it, each with its units and its SKU, its variant in the *Item*
  column indented under the name as a sub item, with no lines; a second click closes them.
  An item of one variant shows that variant and its SKU in its row and opens nothing. The view chosen stays while
  the app runs, on every summary.
- A click on a head sorts its table by that column; a second click
  on it turns the order around; the arrow shows on the head in use. The first click on a count starts with
  the most, on a name or a number from A or 1. A content keeps its number in any order, and rows that are
  the same in that column stay in printing order. Picks by item sort by name, then variant; one row an
  item, the items follow the sort, by name or by their units, and their variants the picks' order. A sort
  applies to every group of the summary at once and stays while the screen is open; it starts as the PDF's
  own order (picks by item, contents by number).
- **Save to PDF** asks where to save, offering `{date} Day Summary.pdf`, `{date} Day Summary - {account}.pdf`,
  `{date} Batch {n} Summary.pdf` or `{date} Batch {n} Summary - {account}.pdf`, and saves the summary shown
  there, its picks and order contents in the order shown; nothing opens, and the line *Saved {file}* shows
  beside the button until the summary shown changes. Nothing is written into the data folder. A batch's
  summary is checked before it is kept (V6, [summary PDF](../labels/summary-pdf.md#what-the-verifier-reads));
  a finding keeps nothing and is shown. Like Search's export it writes only the file chosen, so it works in
  read-only mode, on a date made read only and on a date with all PDFs deleted. Closing the dialog saves nothing.
  Grey while the labels of a batch are read: *Wait until the labels are read*.
- **Back** returns to the Day screen as it was.
