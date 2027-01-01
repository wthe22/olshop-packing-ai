# Stats: several dates

**Stats** in the title bar opens the figures of several dates over the current screen
([D-UI-27](../decisions/ui-screens.md)): how much was packed over a week, a month or every date, of every
account or of one. It is read from each date's `day.toml`, `summary.toml` and `order-contents.csv`
([files](../data/files.md#summarytoml)) and writes nothing into the data folder, so it also works in read-only
mode and on dates with all PDFs deleted. **Save to PDF** saves it as shown where the owner chooses
([range summary PDF](../labels/range-summary.md)).

```
┌─ Stats ─────────────────────────────────────────────────────────────────────────────────────────────── × ┐
│ ┌────────────────────────────────────────────────────────────────────────────────────────────────────┐ │
│ │ [Last 7 days│Last 30 days│This month│Last month│All dates│Custom]  [All accounts ▾]  [Save to PDF] │ │
│ └────────────────────────────────────────────────────────────────────────────────────────────────────┘ │
│ Tue, 1 Dec – Mon, 7 Dec 2026                                                                           │
│ ┌ ORDERS ───────────────────────┐ ┌ UNITS ────────────────────────┐ ┌ AVERAGE ORDERS PER PACKING DAY ┐ │
│ │ 1,284                         │ │ 2,071                         │ │ 214                            │ │
│ │ in 9 batches                  │ │ 1.6 units per order           │ │ Highest: 301 on Mon, 7 Dec     │ │
│ └───────────────────────────────┘ └───────────────────────────────┘ └────────────────────────────────┘ │
│ ▓ Orders per day                                                                       [Chart│Table] ▓ │
│    300 ┤                                                    301                                        │
│    200 ┤        ▆▆        ▆▆                  ▆▆            ██                                         │
│    100 ┤  ▆▆    ██        ██        ▆▆        ██            ██                                         │
│      0 ┴──██────██────────██────────██────────██────────────██──                                       │
│          1 Dec   2 Dec   3 Dec   4 Dec   5 Dec   6 Dec   7 Dec                                         │
│ ▓ Accounts                                   ▓ ▓ Couriers                                   ▓          │
│   Toko Alfa  ███████░░░  67%  860 orders  1,390 units   J&T Express  ███████░░░  71%  912 labels       │
│   Toko Beta  ███░░░░░░░  33%  424 orders    681 units   SPX          ███░░░░░░░  29%  372 labels       │
│ ▓ Items                                                                             [Variants│Items] ▓ │
│   ITEM                                      VARIANT              SKU                    UNITS ▼        │
│   Sepatu Standar Samping Motor              honda                SELL-SEP-01     39.6%      820        │
│   Sepatu Standar Samping Motor              yamaha               SELL-SEP-02     19.8%      410        │
│   Spion Beat                                                                      0.1%        3        │
│ ▓ Order contents                                                      212 contents · 1,284 labels    ▓ │
│   NO. ▲   ITEM                              VARIANT              SKU                     LABELS        │
│   1       ×1 Sepatu Standar Samping Motor   honda                SELL-SEP-01     47.7%      612        │
└────────────────────────────────────────────────────────────────────────────────────────────────────────┘
```

- **The dates** are a row of choices: *Last 7 days* (the default), *Last 30 days* (both ending today), *This
  month*, *Last month*, *All dates* and *Custom*, which shows the first and the last date in two boxes, filled
  with the dates shown. A date picked in a box's calendar reads the summary again at once, one typed on Enter or
  on leaving the box. *All dates* covers the data folder's first date
  to its last.
- **The account list** shows *All accounts*, then each account with an order on those dates; choosing one
  shows that account's orders only, as an account's summary PDF does. It is not shown with one account.
- **Reading**: the dates are read one at a time on their own, with a line and a bar (*Reading the dates: date
  12 of 31*) and **Cancel**; only their counts are kept, so a year of dates holds no order in memory
  ([D-APP-48](../decisions/app.md)). While a new choice is read the summary shown stays, faded; **Cancel**
  keeps it and brings back its choice and its sort. The summary read last is kept while the page is open, so a sort or a
  save reads no date again; closing the page drops it.
- **The title** is the span read: *Tue, 1 Dec – Mon, 7 Dec 2026*. A span without a saved order says *No
  saved orders on these dates.*
- **The figures**: the orders and the batches that hold them, the units and the units per order, and the
  average orders per packing day, a date with an order, with the busiest date. The dates packed are not a
  figure: the owner knows them without a summary ([D-UI-28](../decisions/ui-screens.md)).
- **Orders per day** is a chart, or a table under **Table**. The chart has a column for every date of the
  span, on one axis in round steps, the busiest column's number above it and the dates under every few
  columns; when the dates are too many for the width a column holds a week, from its Monday, or a month, and
  the card's head says so (*each column is a week's total*). Hovering a column names its dates and counts; a click on a
  date's column opens that date on the Day screen. The table lists the dates with an order, oldest first,
  under *Date*, *Batches*, *Orders*, *Units*; a date opens it. A long table is drawn 100 rows at a time as
  it is scrolled.
- **Accounts** (all accounts only) and **Couriers** stand side by side, stacked on a narrow window: each
  account with its part of the orders as a bar and a percentage, then its orders and units, each courier the same
  with its labels, as a label can hold two orders ([Summary](summary.md)). The labels no clue names a courier for are *Unknown*, last.
- **Items**: the units per item, the most packed first, in the columns and the two views of
  the [Summary](summary.md) screen's picks; **Order contents**: each content with its number (1 is on the most
  labels), its items as Search's, with their SKUs, and its labels. The units and the labels both end their
  rows, one under the other, and the two tables' SKUs stand in line. Their heads sort them as on the Summary screen.
- **Each share** stands right by its number, on the side of the name and muted, as the Accounts'
  percentages: a row's units as a share of all units in Items (a variant, an item, and the variants
  opened under an item, each of all units), a content's labels as a share of all labels in Order contents.
  Most rows of a month are a small part, so the share has one decimal: *12.4%*, *0.3%*, and *<0.1%* for a
  share that rounds to nothing. The Summary screen of one date or batch shows no shares.
- **Save to PDF** asks where to save, offering `{first} to {last} Stats.pdf` or
  `{first} to {last} Stats - {account}.pdf`, and saves the figures shown there, sorted as shown; the line
  *Saved {file}* shows beside the button until the summary shown changes. Closing the dialog saves nothing.
  Greyed, its tooltip says why: *Wait until the dates are read*, *The dates have not been read. Choose them
  again* (the reading was cancelled or failed), *No saved orders on these dates*, or, while the labels of a batch
  are read, *Wait until the labels are read*.
