# Day summary (A4)

One file for the whole open date, of all accounts or of one, made on request: **Save to PDF** on the date's
[Summary](../ui/summary.md) screen saves it from the date's files where the owner chooses, never into the
data folder ([D-UI-23](../decisions/ui-screens.md)); its picks and order contents print in the order the
screen shows, the order below to begin with. It says what the files said ([files](../data/files.md#the-summaries-made-on-request)): written again
on every request, never read for a decision, not checked by the verifier. It holds the
batches as their Day cards show them, the couriers, the inputs, the day's picks and the day's order
contents, and is drawn in the [summary PDF](summary-pdf.md#the-layout)'s layout
([D-LABEL-20](../decisions/summaries.md), [D-LABEL-23](../decisions/summaries.md)).

```
Day summary · All accounts · 2026-10-07                                                 page 1/2
729 orders · 801 units · 2 batches · 5 groups · printed 17:05
▓ Batch 2 · saved 09:12 · 1 file                            129 orders · 1 combined · 141 units ▓
  2-A     Sepatu                                               87 labels     3 contents
  ─────────────────────────────────────────────────────────────────────────────────────────────
  2-Z     Lainnya                                              41 labels    12 contents
  ─────────────────────────────────────────────────────────────────────────────────────────────
▓ Batch 1 · saved 07:40 · 3 files                           600 orders · 0 combined · 660 units ▓
  …
▓ Couriers                                                                                    ▓
  J&T Express                                                 412 labels
  ─────────────────────────────────────────────────────────────────────────────────────────────
  Unknown                                                       3 labels
  ─────────────────────────────────────────────────────────────────────────────────────────────
▓ Inputs                                                                                      ▓
  Batch 2 · 1 file
  ─────────────────────────────────────────────────────────────────────────────────────────────
    labels_3.pdf · Toko Alfa                                 129 pages            3f1c0a9be2d4
        129 orders · 1 combined · 1 page left out
  ─────────────────────────────────────────────────────────────────────────────────────────────
    129 pages read = 128 written + 1 left out (1 repeat)
  ─────────────────────────────────────────────────────────────────────────────────────────────
  Batch 1 · 3 files
  …

  (from a new page: the pick pages; then from another new page:)
▓ Order contents                                                    212 contents · 728 labels ▓
  1       Sepatu Standar Samping Motor — honda ×1                    SELL-SEP-01         301
  ─────────────────────────────────────────────────────────────────────────────────────────────
  2       Sepatu Standar Samping Motor — honda ×2                    SELL-SEP-01          42
  ─────────────────────────────────────────────────────────────────────────────────────────────
  …
  212     Kaca Spion ×1                                              SELL-SPI-L            1
          Spion Beat ×1                                              SELL-SPI-B
```

- Header `Day summary · <All accounts | account> · <date>`, then `<orders> orders · <units> units · <batches> batches ·
  <groups> groups · printed hh:mm`, and `page x/y`. Only live batches count, and on an account's day summary only its orders: a batch or a group PDF
  without one of them is left out. An order two batches of the date saved, its label changed, counts once, from
  the newer batch: here, and in the accounts, the couriers, the pick pages and the order contents. A batch's bar
  and its rows keep what the batch printed. A count of one reads singular (*1 order*): nothing reads this file back.
- **Each batch** is a bar, newest first, as on the Day screen: its number, the time of its newest save,
  its files; at the bar's right its orders, how many of them are combined into another's label, 0 when none is
  ([D-APP-76](../decisions/date-files.md)), and its units. Under it each group PDF as a
  row: `<batch>-<code>` as the key, the group's name, its labels and its different order contents (*3 contents*, as on the [Day screen](../ui/day.md)): one that the label order
  splits counts once.
- **Accounts**, on the day summary of all accounts only: the day's orders and units per account, most
  orders first.
- **Couriers**: the day's labels per courier, by name, most first; the labels no clue named are
  *Unknown*, last. The count the owner hands over to each courier's pickup.
- **Inputs**: each live batch's inputs, newest batch first, under a line in bold that names the batch and
  its files (*Batch 2 · 3 files*): the name each file had with its shops after it (*labels_3.pdf · Toko
  Alfa*), its pages and its short hash in Consolas, under it its orders, those combined and its pages left out, and each warning
  and error that names it, as on the batch's summary ([D-LABEL-36](../decisions/summaries.md)), then the batch's ledger, plain, both 4 mm in from the
  line, as the Summary screen shows them; a batch's line, files and ledger stay on one page when they take a third of a page or
  less, else they break between files under the bar *Inputs · Batch 1 · 24 files (continued)*, so a page
  is never left more than a third empty, and the bar *Inputs* is never left alone at a foot ([D-LABEL-36](../decisions/summaries.md), [D-LABEL-32](../decisions/summaries.md#d-label-32--the-pick-pages-are-one-table-the-day-summarys-inputs-stand-under-each-batch)).
  The paper alone names the day's files.
- Then, from a new page, the **pick pages** of the whole day: the units per item over every live batch, as
  the summary PDF's pick pages, under the bar *Pick summary (units to take from stock)*.
- Last, from a new page, the day's **order contents** under the bar *Order contents*,
  with `<n> contents · <labels> labels` at its right: each order content of every live batch and group
  once, numbered from 1 as its key, its items as `display name ×quantity`, one per line with its Seller SKU
  beside it, and its labels at the right in bold, as the summary PDF's group pages draw a content. Most labels first, as a group PDF
  orders its contents; among contents with as many labels, the ones of one line come first, by display
  name and then quantity, then the mixed ones (two lines or more), by their lines. It shows how many
  labels are one of an item, two of it, or a mix; it is the longest part, so it comes last.
- A date with no live batch has no day summary: the button is off. An account's day summary is offered for
  the accounts the date's live batches hold.
- The file is written to `{name}.partial` beside it and renamed over the old one. A file open in a PDF
  viewer that locks it stops the write with the file named; the old file stays.
