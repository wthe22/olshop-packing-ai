# A date's files in v0.11: the owner's review

## In short

```
A date folder in v0.10            in v0.11
day.toml                    ─▸    day.toml             what the owner did: the inputs, the sort rules as
                                                       used, the batches, Sent and Printed; nothing typed
orders.csv, a row an order  ─▸    pages.csv            a row a page: where it was printed, what it reads as
order-contents.toml         ─▸    order-contents.csv   the items, a row each
                                  problems.toml        what to take note of, page by page
                                  summary.toml         each batch's counts, for the panel and Stats
                                  checksum.toml        the fingerprints that name a file Excel changed
```

- All of it is built, in v0.11.0-alpha.4. A change the owner asks for goes into the next alpha, with its
  migration; from v0.11's first beta it cannot change.
- Once `parser.toml` is corrected, **Check data › Fix** puts a saved date's values right where its labels
  read as the same orders. No order moves, no PDF is made, Sent and Printed stay.
- **Day screen:** a date whose `pages.csv`, `order-contents.csv` or `problems.toml` is missing cannot be
  changed until the file is back (Q1). **Read labels again** is gone.
- **The first start of v0.11:** **Migrate** writes `config.toml` and every date once; every value saved or
  typed stays. The sort rules in `config.toml` take the names `day.toml` uses.
- Not picked: a row an order, as `orders.csv` today, with Fix making the orders again from the pages. A Fix
  could then move an order into another group PDF.

## Questions

**Q1 · Day screen: a date file deleted by hand.** `problems.toml` of Wed, 7 Oct is deleted. The Day screen
says *problems.toml is missing* and *Nothing of this date can be saved until the missing file is back.*,
with no button: no new batch, amend, undo, tick or Fix on that date; it can still be viewed. The owner's
answer of 2026-11-27 (D-APP-40) had **Read labels again** write the file again from the stored input PDFs.
That no longer fits these files: a read cannot make again what the owner chose at the save: where each page was printed,
which copy was kept, which page was skipped. No date of the owner's has a file missing. **Recommended: keep
as built:** the file is put back from a backup; with no backup, the date stays as it is.

## The files, filled in

One made-up date, every file of it below:

```
Wed, 7 Oct 2026
Batch 1   Alfa pagi.pdf     p1 order …0001     p2–3 order …0002, its slip on p3     p4 a packing list page
          Alfa pagi 2.pdf   p1 order …0004, its courier picked by the owner
Batch 2   Alfa siang.pdf    p1 order …0003, its tracking ID typed     p2 order …0004 again: saved in batch 1
          batch 2 amended, then saved anyway with one error the checker found
```

### `day.toml`

```toml
schema = "4.0"
date = "2026-10-07"

[input_pdfs.1]
file_name = "Alfa pagi.pdf"
sha256 = "61459e8a8203c5b1d0f2a7c94e3b6d8170a5c2e9f4b8d1036e7a9c5b2f8d4e61"
page_count = 4

[input_pdfs.2]
file_name = "Alfa pagi 2.pdf"
sha256 = "9c0d77e1b4a2f830c6e95d1a7b3f2084e6d1c9a5b7f3e2d8046a1c9b5e7d3f20"
page_count = 1

[input_pdfs.3]
file_name = "Alfa siang.pdf"
sha256 = "3e8b1f5a9d2c7e4086b1d5f9a3c7e2b4d8f1a6c0e5b9d3f7a2c6e0b4d8f2a6c1"
page_count = 2

[sort_rules.1]
name = "default"
order_by = ["content_orders desc", "order_content asc"]

[[sort_rules.1.groups]]
code = "A"
name = "Sepatu"
filter = 'name contains "sepatu"'

[[sort_rules.1.groups]]
code = "Z"
name = "Lainnya"

[print_batches.1]
create_time = "2026-10-07T08:05:40+07:00"
modify_time = "2026-10-07T08:05:40+07:00"
input_pdfs = [1, 2]
sort_rule_id = 1

[[print_batches.1.group_pdfs]]
code = "A"
file_name = "1-A Sepatu x2.pdf"
press_print_time = "2026-10-07T08:06:02+07:00"
is_printed = true

[[print_batches.1.group_pdfs]]
code = "Z"
file_name = "1-Z Lainnya x1.pdf"
press_print_time = "2026-10-07T08:06:30+07:00"
is_printed = false

[print_batches.2]
create_time = "2026-10-07T12:41:15+07:00"
modify_time = "2026-10-07T12:58:03+07:00"
input_pdfs = [3]
sort_rule_id = 1

[[print_batches.2.group_pdfs]]
code = "A"
file_name = "2-A Sepatu x1.pdf"
is_printed = false
# sha256: 0c6955b28c257dcb29a039c6c1645f2690c73afa6103770913c657cb04cea239
```

- `sort_rules`: each rule a batch used, as it was then. `order_by`: the order of the labels in each group
  PDF; `["content_orders desc", "order_content asc"]` is the order of before v0.10.
- `modify_time`: the batch's newest save (an amend); a Fix leaves it. `press_print_time`: *Sent*, when
  **Print** last opened the preview. `is_printed`: the *Printed* tick.
- The last line is the seal: the SHA-256 of the text above it. `day.toml` carries its own, not
  `checksum.toml`, so a tick changes no other file.

| `day.toml` of v0.10 held | In v0.11 |
|---|---|
| the counts by input, batch and group PDF | `summary.toml` |
| the SHA-256 of `orders.csv` and `order-contents.toml` | `checksum.toml` |
| the copies and the pages left out | their rows in `pages.csv`, in no group; why in `problems.toml` |
| the warnings and errors, as sentences | `problems.toml`, by type |
| an input's size and times, the summary PDF's name, the reprints | gone |

### `pages.csv`

Today `orders.csv`, a row an order:

```
pdf_num,page_start,page_end,order_id,tracking_id,courier_code,shop,province,city,district,weight_grams,content_id,total_quantity,ship_by_date,batch_id,group_code,schema:2.2
1,1,1,580000000000000001,JY0000001234,jnt-express,Toko Alfa,JAWA BARAT,KAB. CONTOH,CONTOH TENGAH,500,1,,2026-10-08,1,A,
2,1,1,580000000000000004,JY0000002345,jnt-express,Toko Alfa,JAWA TIMUR,KOTA CONTOH,CONTOH SELATAN,500,1,,2026-10-08,1,A,
1,2,3,580000000000000002,SPXID00000000001A,spx,Toko Alfa,JAWA BARAT,KAB. CONTOH,CONTOH UTARA,1000,2,,2026-10-08,1,Z,
3,1,1,580000000000000003,JY0000005678,jnt-express,Toko Alfa,JAWA BARAT,KAB. CONTOH,CONTOH UTARA,500,1,,2026-10-09,2,A,
```

In v0.11 `pages.csv`, a row a page, every page of every input PDF:

```
pdf_id,page,batch_id,group_code,output_page,order_id,part,shop,courier_code,tracking_id,content_id,total_quantity,ship_by_date,weight_grams,province,city,district,schema:1.0
1,1,1,A,1,580000000000000001,1,Toko Alfa,jnt-express,JY0000001234,1,,2026-10-08,500,JAWA BARAT,KAB. CONTOH,CONTOH TENGAH,
1,2,1,Z,1,580000000000000002,1,Toko Alfa,spx,SPXID00000000001A,2,,2026-10-08,1000,JAWA BARAT,KAB. CONTOH,CONTOH UTARA,
1,3,1,Z,2,580000000000000002,2,,,,,,,,,,,
1,4,1,,,,,,,,,,,,,,,
2,1,1,A,2,580000000000000004,1,Toko Alfa,jnt-express,JY0000002345,1,,2026-10-08,500,JAWA TIMUR,KOTA CONTOH,CONTOH SELATAN,
3,1,2,A,1,580000000000000003,1,Toko Alfa,jnt-express,JY0000005678,1,,2026-10-09,500,JAWA BARAT,KAB. CONTOH,CONTOH UTARA,
3,2,2,,,580000000000000004,1,Toko Alfa,,JY0000002345,1,,2026-10-08,500,JAWA TIMUR,KOTA CONTOH,CONTOH SELATAN,
```

- `batch_id`: a copy of the input's batch in `day.toml`, so a row reads alone.
- `group_code`, `output_page`: the group PDF and the page in it. Empty: not printed; why is in
  `problems.toml`, except for a page Migrate could not read (Start, below).
- `part`: the page's place in its order, 1, 2; the order's values are on part 1 only. A copy left out keeps
  its Order ID and what it read as: the last row, whose courier no clue named.
- `content_id`: its items in `order-contents.csv`. `total_quantity`: the *Qty Total* the slip prints, empty
  on the Shopee-style slip.
- A value typed or picked is the row's value (`JY0000005678`). A page holds one label at most.

### `order-contents.csv`

```
content_id,name,variant,quantity,sku,schema:1.0
1,Sepatu Lari,42,1,SPT-LARI-42,
2,"Kaos Polos, Hitam",L,2,,
2,Kaus Kaki,,3,,
```

- Today `order-contents.toml`, the same values. Orders with the same items share a `content_id`; a new one
  takes the highest + 1. `variant` empty: *Default*, or none. `sku`: the Seller SKU, empty when the slip
  prints none.

### `problems.toml`

```toml
schema = "1.0"

[[pages]]
pdf_id = 1
page = 2

[[pages.problems]]
type = "slip_next_page"

[[pages]]
pdf_id = 1
page = 4

[[pages.problems]]
type = "packing_list"

[[pages]]
pdf_id = 2
page = 1

[[pages.problems]]
type = "unknown_courier"
answer = "jnt-express"

[[pages]]
pdf_id = 3
page = 1

[[pages.problems]]
type = "no_tracking_id"
answer = "JY0000005678"

[[pages]]
pdf_id = 3
page = 2

[[pages.problems]]
type = "saved_earlier"

[[batch.2]]
type = "doubled"
group_code = "A"
```

- A page with no problem is not listed; an order's problem is on its part 1.
- `answer`: the Order ID or tracking ID typed, or the courier picked, at the save. For reference only:
  nothing reads it, and a Fix drops it.
- `[[batch.2]]`: an error the checker found on batch 2, saved anyway, with the input (`pdf_id`) or group PDF
  (`group_code`) it is about. Here a page written twice in `2-A Sepatu x1.pdf`.
- `type`, each beside what the owner sees of it:

| `type` | Found | A saved date's Day screen |
|---|---|---|
| `unknown_logo` | at the read, a problem | *Unknown logo on the label of JY0000001234.* |
| `no_order_id` | at the read, a problem | *No Order ID read for JY0000001234.*; ignored: the page left out, *No Order ID read* |
| `unknown_courier` | at the read, a problem | *Courier unknown for JY0000002345.* |
| `courier_conflict` | at the read, a problem | *The courier clues of JY0000002345 name different couriers.* |
| `no_tracking_id` | at the read, a problem | *No tracking ID read for order 580000000000000003.* |
| `changed_copies` | at the read, a problem | ignored: the copies left out, none kept |
| `saved_earlier` | at the read, left out | left out, *Saved in batch 1* |
| `repeat` | at the read, left out | left out, beside the copy kept |
| `packing_list` | at the read, left out | the page left out, *Packing list, not a label* |
| `not_a_label` | at the read, left out | the page left out, *Not a label or part of one* |
| `other_order` | at the read, left out | the page left out, *Names another order than its label* |
| `unknown_page` | at the read, a warning | *Page 4 shows no label and no items; it is kept with JY0000001234.* |
| `no_packing_slip` | at the read, a warning | *No packing slip for JY0000001234: its items are not known.* |
| `slip_next_page` | at the read, a warning | *The slip of JY0000001234 is on the page after its label.* |
| `no_area` | at the read, a warning | *No area read for JY0000001234.* |
| `no_ship_by` | at the read, a warning | *No ship-by date read for JY0000001234: see Parse rules, Ship by.* |
| `qty_total_differs` | at the read, a warning | *Slip total differs for JY0000001234: printed 3, lines add up to 2.* |
| `other_order_of_pages` | by the checker at the save, a warning | *Group PDF A: every page is there, but not in the printing order.* |
| `missing` | by the checker at the save, an error | *Group PDF A: a page the record writes is not there.* |
| `doubled` | by the checker at the save, an error | *Group PDF A: a page is there more than once.*; also when **Accounts** lists Toko Alfa under two accounts |
| `order_id_twice` | by the checker at the save, an error | *Group PDF A: an Order ID is saved twice.* |
| `no_input` | by the checker at the save, an error | *Alfa pagi.pdf: the input is missing or not as saved.* |
| `split_over_files` | by the checker at the save, an error | *Group PDF A: a page is in another group PDF than the record puts it.* |

A problem fixed at the read shows as a warning on the saved date; one ignored, as left out. The checker's
errors show under *1 error, saved anyway*, and after a Fix under the same line.

### `summary.toml`

Every count of each batch, a summary that reads alone: a copy kept for speed, counted again from
`pages.csv`, `problems.toml` and `order-contents.csv` by every change. The panel reads its count of orders;
Stats reads each shop's orders, couriers and contents. The rest is there for the owner opening the file. Batch 2's lines (the file starts
with `schema = "1.0"`, then batch 1's lines, of the same form):

```toml
[batches.2.inputs.3]
order_count = 1
shops = ["Toko Alfa"]

[[batches.2.inputs.3.left_out]]
type = "saved_earlier"
page_count = 1

[[batches.2.inputs.3.problems]]
type = "no_tracking_id"
page_count = 1

[[batches.2.shops]]
shop = "Toko Alfa"
order_count = 1
earliest_ship_by_date = "2026-10-09"
latest_ship_by_date = "2026-10-09"

[[batches.2.shops.couriers]]
courier_code = "jnt-express"
order_count = 1

[[batches.2.shops.picking_list]]
name = "Sepatu Lari"
variant = "42"
quantity = 1
sku = "SPT-LARI-42"

[[batches.2.shops.groups]]
code = "A"
name = "Sepatu"
order_count = 1

[[batches.2.shops.groups.order_contents]]
content_id = 1
order_count = 1
first_output_page = 1

[[batches.2.shops.groups.order_contents.items]]
name = "Sepatu Lari"
variant = "42"
quantity = 1
sku = "SPT-LARI-42"

[[batches.2.shops.left_out]]
type = "saved_earlier"
page_count = 1
```

- `inputs.3`: input 3's counts; `shops`: each shop's, as Stats reads them for one account. `left_out`, `problems`: the pages, by type. `first_output_page`: where the run of that content
  starts in its group PDF.

### `checksum.toml`

```toml
schema = "1.0"

[sha256]
"order-contents.csv" = "7d2e9a41c6b8f0e3a5d1c7b9e2f4a6083b5d7c1e9a2f4b6d8c0e1a3b5d7f9c2e"
"pages.csv" = "b41f8e2a6c0d9b3e7f1a5c8d2e6b0f4a9c3d7e1b5f8a2c6d0e4b9f3a7c1d5e8b"
"problems.toml" = "e5a9c3d7b1f4e8a2c6d0b5f9e3a7c1d4b8f2e6a0c5d9b3f7e1a4c8d2b6f0e5a9"
```

- The SHA-256 of three files as Packing last wrote them; one that differs is named on the Day screen as
  changed outside the program. `summary.toml` has none, as every change counts it again; `day.toml` has its
  seal.

### `config.toml`

Its sort rules, today and after **Migrate**; its accounts and comments stay as they were:

```
config 1.0.toml (the old file, kept)            config.toml
schema = "1.0"                                  schema = "2.0"

[[label_sort_rules]]                            [[sort_rules]]
name = "default"                                name = "default"
                                                order_by = ["content_orders desc", "order_content asc"]

[[label_sort_rules.label_groups]]               [[sort_rules.groups]]
code = "A"                                      code = "A"
name = "Sepatu"                                 name = "Sepatu"
filter = 'name contains "sepatu"'               filter = 'name contains "sepatu"'

[[label_sort_rules.label_groups]]               [[sort_rules.groups]]
code = "Z"                                      code = "Z"
name = "Lainnya"                                name = "Lainnya"

[[label_sort_rules]]                            [[sort_rules]]
name = "harian"                                 name = "harian"
label_order = ["name asc"]                      order_by = ["name asc"]

[[label_sort_rules.label_groups]]               [[sort_rules.groups]]
code = "Z"                                      code = "Z"
name = "Lainnya"                                name = "Lainnya"
```

- Every rule has its `order_by`. `default` here has none, as a rule written before v0.10 may: it gets the
  order it printed in, the one of before v0.10. Every rule of the owner's has one already.

## Cases

One drawing a screen, in the order of the owner's day. What the owner does goes down the left; each case
leaves to the right and ends in its outcome. **◆** marks a case new or changed, with today, an example, what
it costs and the owner's words under it.

**Start: the first start of v0.11.** The card it shows:

```
┌ ◈ Packing v0.11.0-alpha.4 ──────────────────────────────────────────────────────────┐
│ Some files are in an older format                                                   │
│ The sort rules and 42 dates were saved by an older version. Migrate them to make    │
│ them compatible with this version.                                                  │
│ Note: after migrating, older versions of Packing may not be able to open or change  │
│ them.                                                                               │
│ Details ⌄                                                                           │
│ ┌─────────────────────────────────────────────────────────────────────────────────┐ │
│ │ WHAT CHANGES                                                                    │ │
│ │ • The sort rules are written in the new format: what they do stays the same     │ │
│ │ • The old file is kept as config 1.0.toml                                       │ │
│ │ • Each date is written as six files; every value saved or typed stays           │ │
│ │ • The stored input PDFs are read once, for what older versions did not keep     │ │
│ │ RULES FILES                                                                     │ │
│ │ config.toml                                                           1.0 → 2.0 │ │
│ │ DATES                                                                           │ │
│ │ Wed, 7 Oct 2026                                                       3.2 → 4.0 │ │
│ │ …                                                                               │ │
│ └─────────────────────────────────────────────────────────────────────────────────┘ │
│                                                      [ Open read-only ] [ Migrate ] │
└─────────────────────────────────────────────────────────────────────────────────────┘
```

```
Packing v0.11 starts on the data folder of v0.10
│
├─ a change that did not finish ───────────────▸ asked first, as today: Resume or Discard
│
▼ the card above
├─ Open read-only ─────────────────────────────▸ as today: nothing written; a date of 3.2 is listed,
│                                                 its card names its format, and its orders show
│                                                 only after Migrate
│
▼ Migrate
├◆ config.toml of 1.0 ─────────────────────────▸ [saved] written as 2.0; the old file kept as
│                                                 config 1.0.toml
│     today   label_sort_rules, label_groups, label_order
│     e.g.    "default", with no order, gets the order it printed in; Check data no
│             longer names such a rule
│     costs   an older Packing cannot read the new file
│     words   the owner's choice (2026-12-17): "config takes the snapshot's names"
├◆ each date of 3.2 ───────────────────────────▸ [saved] written as six files; every value saved or
│                                                 typed stays; its stored input PDFs are read once,
│                                                 for what 3.2 never held
│     today   a date of 3.0 or 3.1 written as 3.2, the same three files
│     e.g.    a batch saved before v0.10: its packing list pages are named, and a value
│             saved empty that its label prints is filled in
│     costs   every stored input PDF is read once
│     words   "keep" (to: keep the saved and typed values, take only what is missing
│             from the inputs); "i can migrate it with dev pc"
├◆ a batch whose input PDF was deleted from ───▸ [saved] from its files alone, nothing read: a page
│  the date folder                                3.2 does not name gets its row, in no group, with
│                                                 no problem
│     today   —
│     e.g.    none in the owner's data: every date has its input PDFs
│     costs   such a page gets no problem; a value saved empty stays empty
│     words   "schema migration is fine. re-read is not", of a date whose input PDFs
│             were deleted
├◆ parser.toml that does not load (a broken ───▸ [saved] every date from its files alone, as above
│  hand edit), or pdfium.dll not beside
│  Packing.exe
│     today   —
│     e.g.    none in the owner's data
│     costs   as above, for every date
│     words   none of its own
├─ a date that cannot be migrated ─────────────▸ [refused] as today: it stays as it was, its reason in
│  (damaged, an input of another page count)     red under Details; Migrate tries again
└─ config.toml whose 2.0 form fails a check ───▸ [refused] it stays as it is, its reason under Details;
                                                  an edit of it says "config.toml is of format 1.0:
                                                  Packing migrates it when it starts."
```

**New batch.**

```
+ New batch › choose the input PDFs › Read labels
│
├─ a label whose courier the clues do not ─────▸ [a problem] as today: its Fix asks "Which courier
│  name                                           are these orders?", or shows the logo prompt
├◆ that problem, kept at the save as one of three:
│  ├─ a header logo parser.toml does not know ─▸ unknown_logo; no other courier type on that page
│  ├─ clues that name two or more couriers ────▸ courier_conflict, the courier picked as its answer
│  └─ no clue, or one courier's clue alone ────▸ unknown_courier, the courier picked as its answer
│     today   one warning for all three: "Courier unknown for …"
│     e.g.    Alfa pagi 2.pdf p1, JY0000002345 with only the TikTok Shop strip:
│             unknown_courier, answer jnt-express
│     costs   none
│     words   "problems.csv/toml: anything to take note of"
│
▼ the Sort screen › Save batch
├◆ the batch is saved ─────────────────────────▸ [saved] the date's six files written. A value typed
│                                                 or picked is the row's value; problems.toml keeps
│                                                 it as the answer, for reference only
│     today   three files; nothing typed kept apart
│     e.g.    JY0000005678 typed: pages.csv holds it; problems.toml holds
│             no_tracking_id, answer "JY0000005678"
│     costs   none
│     words   "putting it as reference only at problems.toml would be better. no other use"
├─ pages or copies left out ───────────────────▸ [left out] as today: listed on the Day card; their
│                                                 rows in pages.csv, in no group
└─ the checker finds an error ─────────────────▸ as today: Save anyway or Cancel
   └◆ Save anyway ─────────────────────────────▸ [saved] each error kept in problems.toml as its type,
                                                  with the input or group PDF it is about
        today   sentences in day.toml
        e.g.    a page written twice in 2-A Sepatu x1.pdf: doubled, group_code A
        costs   none
        words   "anything to take note of"
```

**Day screen.**

```
the owner opens a date
│
├─ a file changed outside Packing (Excel ──────▸ [a warning] as today: "pages.csv was changed outside
│  saved pages.csv)                               the program: it is used as it is"; Read only
├◆ summary.toml or checksum.toml missing ──────▸ [a warning] "summary.toml is missing"; the date is
│                                                 used as it is; the next change, a tick too,
│                                                 writes it again. Read only, as for a changed file,
│                                                 leaves the date unwritten
│     today   no such files
│     e.g.    checksum.toml deleted by hand: named until the next tick or save
│     costs   none: both are made again from the other files
│     words   none of their own
├◆ pages.csv, order-contents.csv or ───────────▸ [refused] every change of the date until the file is
│  problems.toml missing · Q1                     back: "Nothing of this date can be saved until the
│                                                 missing file is back." No button
│     today   Read labels again writes it again from the stored input PDFs
│     e.g.    problems.toml deleted by hand
│     costs   no new batch, amend, undo, tick or Fix on that date until it is back
│     words   none for every change; of a Fix: "if the files are complete of course,
│             for missing ones, jsut stop"
├─ a file that does not read, or does not ─────▸ [refused] as today: named with its line; nothing
│  agree with the others                          written
│
▼ Print (Sent), or the Printed tick
├◆ the mark ───────────────────────────────────▸ [saved] day.toml alone; summary.toml or checksum.toml
│                                                 too, when it was missing
│     today   the three files written
│     e.g.    ticking 1-A Sepatu x2.pdf writes day.toml only
│     costs   none
│     words   the schema rules: "a tick writes one small file"
│
▼ a batch's "1 warning ▸"
└─ a problem kept at the save ─────────────────▸ shown: its words, made from its type
```

**Check data.**

```
Settings › Check data › View
│
├─ Check, or Check all ────────────────────────▸ shown, as today: what differs from the labels read
│                                                 again; nothing written
│
▼ Fix on a date (asked: "Fix Wed, 7 Oct?"), or Fix all
├─ an input PDF missing ───────────────────────▸ [refused] as today: "Input PDF missing: Alfa siang.pdf";
│                                                 nothing written: a Fix needs the labels to read,
│                                                 where Migrate keeps what was saved
├─ an input PDF of another page count ─────────▸ [refused] as today: "Alfa siang.pdf has 3 pages, and 2
│                                                 were saved: its labels cannot be read."
├─ pages.csv, order-contents.csv or ───────────▸ [refused] nothing written, as on the Day screen
│  problems.toml missing · Q1
├─ a date still of 3.2 (Migrate left it) ──────▸ [saved] as today: written as Migrate writes it
│
▼ each page, read with parser.toml as it is now, nothing typed or picked
├─ a printed page read as the same order ──────▸ [saved] as today: each value found is written, over a
│                                                 typed one too
├◆ a value the read does not find ─────────────▸ [saved] the saved one stays, a typed one too
│     today   emptied, but for a courier or a shop the rules do not know
│     e.g.    Alfa siang.pdf p1: JY0000005678 typed, read now as none: it stays
│     costs   Check lists it again at every check
│     words   "keep" (to: a value the new read does not find keeps the saved one)
├─ a printed page that reads as another order, ▸ [a warning] as today: it stays as saved, listed
│  or as no label, now
├◆ it now reads an Order ID that another ──────▸ [a warning] that row stays as saved, listed; the rest
│  order of the date has                          of the date is fixed
│     today   the whole Fix refused, nothing written
│     e.g.    Alfa pagi.pdf p2, …0002, now reads …0003, batch 2's order: …0002 stays
│     costs   one more line to look at; that row is not put right
│     words   "i think re-read should never stop, just that the problems should be
│             recorded as always"
├◆ a copy left out whose pages read as the ────▸ [left out] its values are written; it keeps its
│  same Order ID                                  Order ID, stays in no group, its problem as saved
│     today   left as saved
│     e.g.    Alfa siang.pdf p2, …0004 saved in batch 1: its courier, now read as
│             jnt-express, is written; still left out
│     costs   none: it is still not printed
│     words   "i clearly want every data to be consistent" (2026-12-10)
├─ a page of no order (a packing list page) ───▸ [left out] as today: it stays as saved, with its
│                                                 problem
│
▼ the date's files written
├◆ the answers kept at the save ───────────────▸ [saved] gone: the rows keep the values typed or
│                                                 picked; problems.toml keeps no answer
│     today   no answer is kept anywhere
│     e.g.    Alfa siang.pdf p1: JY0000005678 stays in its row, its answer goes;
│             no_tracking_id goes too, as its cell is filled. Alfa pagi 2.pdf p1:
│             jnt-express stays in its row; unknown_courier stays, with no answer, as
│             the label's clues still name no courier
│     costs   which values were typed is no longer known
│     words   "re-read can wipe them"
├◆ the checker finds an error ─────────────────▸ [saved] it is noted on its batch in problems.toml;
│                                                 the Fix goes on; the Day screen shows it under
│                                                 "1 error, saved anyway"
│     today   the whole Fix refused, nothing written
│     e.g.    the page written twice in 2-A Sepatu x1.pdf, still there: doubled on batch 2
│     costs   the error stays on the Day screen to look at
│     words   "i think re-read should never stop", as above
└─ every Fix ──────────────────────────────────▸ as today: every row keeps its batch, group PDF,
                                                  output page and part; Sent and Printed stay; no PDF
                                                  is made. Stopped halfway: Resume or Discard
```

**Stats.**

```
Stats in the title bar › a month
│
├◆ each date ──────────────────────────────────▸ shown: read from its day.toml and summary.toml alone
│     today   read from its three files, every order's row
│     e.g.    October: two small files a date, never an order's row
│     costs   none: the same figures
│     words   "summary.toml: a self contained summary"
└◆ a date without summary.toml ────────────────▸ shown: counted from its other files in memory;
                                                  nothing written
      today   —
      e.g.    summary.toml deleted by hand: the same figures, that date read slower
      costs   none
      words   none of its own; Stats writes nothing, as today
```

**Settings.**

```
Settings › Version support
│
└◆ the stored files ───────────────────────────▸ shown: nine rows, each with its version and what it
                                                  migrates: day.toml 4.0 (3.0, 3.1, 3.2), pages.csv,
                                                  order-contents.csv, problems.toml, summary.toml,
                                                  checksum.toml 1.0, parser.toml 2.0 (1.0),
                                                  config.toml 2.0 (1.0), packing-app.toml
      today   six rows: day.toml 3.2, orders.csv, order-contents.toml and the three
              rules and settings files
      e.g.    pages.csv 1.0 (v0.11.0-alpha.4 or later), migrating none
      costs   none
      words   none of its own: it lists the stored files
```

## To remember

- **Six files a date**, where D-APP-39 had three. New: `problems.toml` ("problems.csv/toml:
  anything to take note of"), `summary.toml` ("summary.toml: a self contained summary"), `checksum.toml`
  ("checksum.csv/toml: since you always say accidental excel editing is dangerous"). `pages.csv` stands for
  `orders.csv` ("pages.csv: like orders.csv, like input-pages + output-pages"), `order-contents.csv` for
  `order-contents.toml` ("order data, for deduplication and schema simplification").
- **A value typed or picked** is in its row; `problems.toml` keeps it as the answer until a Fix ("putting it
  as reference only at problems.toml would be better. no other use. re-read can wipe them").
- **`config.toml`** names its sort rules `sort_rules`, `groups` and `order_by`, and `config 1.0.toml` lies
  beside it after **Migrate** (the owner's choice: "config takes the snapshot's names").
- **A date with `pages.csv`, `order-contents.csv` or `problems.toml` missing** cannot be changed until the
  file is back; D-APP-40 (2026-11-27: Read labels again writes a missing file again) no longer fits (Q1). **Read
  labels again** is gone. No new outcome: a missing file ends in *refused*, a missing summary in *a warning*.
- D-APP-61 (an Order ID put right that another order holds refused the whole Fix) no longer fits: that row
  stays as saved, the rest is fixed ("i think re-read should never stop").
- Against D-APP-68 (the files' hashes were kept in `day.toml`): in `checksum.toml` ("if kept then put it in
  another file. checksum.toml or similar").
- Against D-APP-55 (`day.toml` kept the summary PDF's name): gone.
- Against D-RULES-10 (Check data names a sort rule with no order, and its Fix writes one): **Migrate**
  writes it.
