# Summary PDF (A4)

The summary of a batch, of all its accounts, always made from the records when the Summary screen opens
([D-APP-55](../decisions/date-files.md)); no summary PDF is written at save and none is kept in the date
folder: one found there is an *other* file. **Save to PDF** saves it where the owner chooses, checked by the
verifier (V6). One account's summary is made the same way ([below](#one-account)). There is no other packing list and no layout or scope to choose.
Three parts, each starting on a new page, in this order ([D-LABEL-16](../decisions/summaries.md)): the **facts
pages**, the **group pages**, the **pick pages**. Every page has the same header and every part the same
rows ([D-LABEL-19](../decisions/summaries.md)). The [day summary](day-summary.md) is drawn in the same layout.

```
Summary · All accounts · 2026-10-07 · batch 2                                           page 1/3
129 orders · 141 units · 2 groups · printed 09:12
▓ Accounts                                                                                    ▓
  Toko Alfa                                                   88 orders    96 units
  ─────────────────────────────────────────────────────────────────────────────────────────────
  Toko Beta                                                   41 orders    45 units
  ─────────────────────────────────────────────────────────────────────────────────────────────
▓ Couriers                                                                                    ▓
  J&T Express                                                 86 labels
  ─────────────────────────────────────────────────────────────────────────────────────────────
  SPX                                                         41 labels
  ─────────────────────────────────────────────────────────────────────────────────────────────
  Unknown                                                      1 label
  ─────────────────────────────────────────────────────────────────────────────────────────────
▓ Inputs                                                                                      ▓
  labels_1.pdf · Toko Alfa                                   130 pages            3f1c0a9be2d4
      129 orders · 1 combined · 2 pages left out · 1 warning
      Warning: Courier unknown for JY0000001234. It is sorted as usual, but a filter on …
  ─────────────────────────────────────────────────────────────────────────────────────────────
  130 pages read = 128 written + 2 left out (2 repeats)
```

## The layout

- The header takes the top 23 mm: `Summary · <All accounts | account> · <date> · batch <b>` (13 pt bold) and
  `page x/y` in the first 7 mm, `<orders> orders · <units> units · <groups> groups · printed hh:mm`
  (9.5 pt; one of each in the singular, *1 order · 1 unit · 1 group*) in the next 5 mm, then a 1 mm gap. The body starts at 23 mm on every page.
- A section is a grey bar with its heading (11 pt bold) and, at its right, the section's own counts
  (9.5 pt); then its rows. A bar's heading, a row's text and everything at the right sit 2 mm in from the
  bar's ends, so they line up down the page.
- **A row** is the same in every part: 10.5 pt, 5.5 mm a line, wrapped at spaces, under a thin rule
  0.6 mm below its last line, the next row 0.6 mm below the rule. A **key** (bold: `A-1`, `2-S1`, a sort
  rule's group code) sits at the left and the text 15 mm right of it, or 3 mm right of the file's widest
  key when that one is longer: one key column over the whole file, so a long group code never runs into its
  text and the texts of every part stand in line
  ([D-LABEL-32](../decisions/summaries.md#d-label-32--the-pick-pages-are-one-table-the-day-summarys-inputs-stand-under-each-batch)); a row without a key starts its text at the left. At the right, up to two **counts**, each a number ending at 152 or 178 mm with its word
  after it (*86 labels*, *1 label*), so the numbers of a page stand under each other; an input's short
  hash ends at the right edge, in Consolas.
- 1 mm above and below a bar, 3 mm after a section's last row. A section that breaks to a new page repeats
  its bar there as *<heading> (continued)*.

## The facts pages

The first pages say what the batch is, so the paper alone can be traced:

| Section | Rows |
|---|---|
| Accounts | The batch's orders and units per account, most orders first. Only on the summary of all accounts |
| Couriers | The batch's labels per courier, by the courier's **name** in `parser.toml` (its code when the file no longer names it), most first, *Unknown* last: *86 labels*. The count the owner hands over at the pickup |
| Warnings | The errors (*Error: …*) and then the warnings that name no input, then how many stand under Inputs, a line for each, errors first (*1 error under Inputs*, *3 warnings under Inputs*); *none* when there is neither ([D-LABEL-36](../decisions/summaries.md)) |
| Inputs | Each input: the name it had, then ` · ` and the shops of its orders when it has any (*labels_3.pdf · Toko Alfa*, several separated by `, `, a shop's name never broken over two lines: [D-APP-50](../decisions/versions.md)), its pages, its short hash — the first 12 characters of its SHA-256, in Consolas, as its stored name ends (R-LABEL-15). Under it, in the same ruled row and 4 mm in, a line of its orders and how many of them are combined into another's label, 0 too ([D-APP-76](../decisions/date-files.md)), then its pages in no written copy and how many errors and warnings name it, each only when there are any, as the screen counts them (*129 orders · 1 combined · 2 pages left out · 1 warning*, *9 orders · 0 combined*), then each error and each warning that names it (*Error: …*, *Warning: …*; an error is the verifier's, on a batch saved anyway), each wrapped across the row; a file of more than six lines does not move whole to a new page but breaks between them, its name again under *Inputs (continued)*, marked *(continued)* too ([D-LABEL-36](../decisions/summaries.md)). Then the ledger in bold: *1000 pages read = 986 written + 14 left out (14 repeats)*, why in brackets, each kind there is |
| Sort rule · `<name>` | Under the bar, in 9.5 pt as under a group's bar, how the labels of a group without an order of its own are ordered: *Labels: Read order*, or the rule's order in words ([D-LABEL-31](../decisions/summaries.md#d-label-31--each-group-says-the-order-of-its-labels-under-its-bar)). Then each group: its code as the key, then *Sepatu · name contains "sepatu"*, *Lainnya · every order left* for the group without a filter, and after it *· Labels: Ship by Earliest first* when the group has an order of its own |
| Versions | `schema 1.0 · Packing v0.2 · PDFium <version>` |

A section with nothing to list says *none*. The group PDFs are on the group pages; an instant order's
pickup code is on its own label and is its tracking ID.

## The group pages

Each group PDF in group order, as the v0.1 packing list printed it: a bar with the group's code and name
(`A  Sepatu`) and, at its right, `<labels> labels · <units> units` (*1 label · 1 unit*); under the bar, one line in 9.5 pt that
says how its labels are ordered, the group's own label order or the rule's as the batch saved it, in the
Sort screen's words: *Labels: Total quantity High to low, then by Product name A to Z*, or *Labels: Read
order* ([D-LABEL-31](../decisions/summaries.md#d-label-31--each-group-says-the-order-of-its-labels-under-its-bar));
it wraps when long and has no rule under it. Then each of its order contents in the
order the group PDF prints them, as rows: its **number** in the group as the key (`A-1`, `A-2`, … — the
group's code and the place, so a number names one content of the batch), its items as
`display name ×quantity`, one per line, each with its Seller SKU beside it in a column of its own (9 pt
Consolas, from 138 mm, a SKU over 22 characters going on under itself), and its number of labels at the right
in bold. A content with no item reads *No packing list*. A content that does
not fit at the foot of a page starts on the next one under the bar again, *A  Sepatu (continued)*, without
the label order line. No tracking ID.

## The pick pages

What to take from stock for the whole batch, under the bar *Pick summary (units to take from stock)*: one
table across the page, as the [Summary](../ui/summary.md) screen shows the picks
([D-LABEL-32](../decisions/summaries.md#d-label-32--the-pick-pages-are-one-table-the-day-summarys-inputs-stand-under-each-batch)).
Under the bar the heads *Item*, *Variant*, *SKU* and *Units* (9 pt bold) over their columns; then one row per item
(product name and variant): the short name from the row's left, wrapped at spaces, the variant from
91 mm, empty for none ([D-UI-28](../decisions/ui-screens.md)), in the row's 10.5 pt and 5.5 mm a line, the
Seller SKU from 138 mm in 9 pt Consolas, as an order content's, and its units in bold at the right edge, where
an order content has its labels. The rows are sorted by name, then variant (on request, in the
Summary screen's order: [Saved on request](#saved-on-request)). Every row prints its item's name, as the
screen does ([D-UI-31](../decisions/ui-screens.md#d-ui-31--one-row-a-variation-names-its-item-on-every-row)), with a rule under each row; an item's pick of no variant beside its
others reads *No variant*. A row that does not fit at the foot of a page starts on the next one under the
bar again, *(continued)*, and the heads; a row is never broken over two pages.

```
▓ Pick summary (units to take from stock)                                                     ▓
  Item                                     Variant          SKU                           Units
  ─────────────────────────────────────────────────────────────────────────────────────────────
  Sepatu Standar Samping Motor             No variant       SELL-SEP-00                       1
  ─────────────────────────────────────────────────────────────────────────────────────────────
  Sepatu Standar Samping Motor             honda            SELL-SEP-01                      96
  ─────────────────────────────────────────────────────────────────────────────────────────────
  Sepatu Standar Samping Motor             yamaha           SELL-SEP-02                      10
  ─────────────────────────────────────────────────────────────────────────────────────────────
  Spion Beat                                                                                 12
  ─────────────────────────────────────────────────────────────────────────────────────────────
```

## One account

The summary of one account's orders in the batch, saved on request from a batch's
[Summary](../ui/summary.md) screen with that account chosen ([D-APP-29](../decisions/accounts.md)); never
read for a decision.

- The same layout and parts, of the orders whose `account` is that account: the header names the account
  and counts its orders, units and groups; the Couriers, the Warnings that name one of its orders, the group
  pages (a group with none of its orders is left out) and the pick pages are its own.
- **Inputs** lists the batch's inputs and the batch's ledger, as the summary of all accounts does: the
  inputs are the batch's, shared by its accounts. There is no Accounts section.

## Saved on request

**Save to PDF** on a batch's [Summary](../ui/summary.md) screen saves its summary of all accounts or of one
where the owner chooses, never into the data folder ([D-UI-23](../decisions/ui-screens.md)): the group pages'
order contents and the pick pages in the order the screen shows. It is checked before it is kept (V6, on the
account's orders when it is one account's); a finding keeps nothing. It is written to `.partial` beside it
and renamed over the old one; one open in a viewer that locks it stops the write with the file named.

## What the verifier reads

V6 of [verification](../app/verification.md) reads three things back as text and compares them with the
files: the first page header's `<orders> orders · <units> units · <groups> groups`, the ledger's
`<read> pages read = <written> written + <left> left out`, and each group bar's `<labels> labels · <units>
units`, in group order, looked for after the ledger. Their words and order are fixed for that reason; a word
is read with or without its *s* (*1 order*), and the
numbers have no thousands separator. A group bar is told from the header by the header's
`<groups> groups` after its units. The group's name before its counts is not read: `lopdf` reads no text of
a character drawn with the CID font (an `é` in a name). An account's row on the facts pages reads like a
group bar, which is why the bars are looked for only after the ledger. The label order line under a bar holds
no digit, so it is never read as counts.

## Fonts

Arial 9.5–13 and Consolas 10.5 (the short hashes) from `C:\Windows\Fonts`, embedded whole (about 1.4 MB a file, accepted:
[D-APP-1](../decisions/app.md)). PDFium's non-CID font path writes `× ÷ é ® ™ ° ± ñ Ä ½ €` as `ÿ`, so those
characters are drawn with a **CID copy of the same font**; the CID font's text layer turns a space into
U+00A0 and `-` into U+00AD, so it carries those characters only and the rest keeps a clean text layer — the
verifier reads the counts from that layer. The non-CID path also writes too small an advance for
`— – … ’ “ ”`, so each of them is drawn as a piece of its own at its true place; in one piece with the
text, `—` would cover the space after it. Each piece's place is measured on a scratch page from which the
measured text is taken away again: PDFium's text layer merges a character with an identical one at the
same place, and a text measured a second time would put its `×` over the space before it.
