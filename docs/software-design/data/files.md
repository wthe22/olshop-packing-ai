# A date's files

A date folder holds six files, the truth of a date for every account ([D-APP-39](../decisions/app.md),
[D-APP-71](../decisions/date-files.md#d-app-71--a-date-is-six-files-fix-puts-values-right-and-never-what-was-printed)).
Every decision (the already-saved guard, the next batch number, what may be reverted or amended) reads them
as they are on disk. They hold what is true now: a reverted batch is gone from them, an amended one is
replaced, and no history of either is kept. Every page of every stored input has its row, so every order
traces to the pages it was read from.

| File | Holds |
|---|---|
| `day.toml` 4.1 | What the owner did: the inputs, the sort rules as used, the batches and their group PDFs, the printed ticks and *Sent*. No value typed |
| `label-pages.csv` 1.1 | A row for every page of every input: where it was printed, and what it reads as, a value typed or picked included |
| `order-contents.csv` 1.0 | The items of each order content; orders packed alike share one ([D-LABEL-15](../decisions/label.md)) |
| `problems.toml` 1.0 | What to take note of, by page: problems, warnings, why a page was left out; the verifier's findings on a batch saved anyway; the owner's answers, for reference only |
| `summary.toml` 1.1 | Every count of each batch, kept for speed: counted from the files above |
| `checksum.toml` 1.0 | The SHA-256 of `label-pages.csv`, `order-contents.csv` and `problems.toml` as last written |

- **Written** by a change, through its working folder ([save](save.md#a-change)): each file that differs
  from the date's, a missing one included, and `day.toml` always, last; its rename is the switch. A mark
  writes `day.toml` alone. A file is written whole: a key or a column added by hand is not kept.
- **Checked when the date opens** ([save](save.md#when-a-date-opens)): the last line of `day.toml`,
  `# sha256: <hex>`, is the SHA-256 of the text before it; `checksum.toml` holds the other three's. One that
  does not hold, or a `day.toml` with no seal (written by hand), is read as it is and named as changed
  outside the program ([D-APP-68](../decisions/date-files.md)); the next change writes it again.
  `summary.toml` has no hash: every change counts it again.
- **Missing**: `label-pages.csv`, `order-contents.csv` or `problems.toml` missing is named on the Day screen, and
  every change of the date is refused until it is back, Check data's **Fix** included: nothing can make
  again where a page was printed. `summary.toml` or `checksum.toml` missing is a warning; the next change
  writes it again.
- **CSV**: the field names are the headers; an absent value is an empty cell; a text with a comma or a quote
  is quoted. The last column's header is `schema:1.0` and its cells are empty: a reader finds a column by its
  header and passes over that one; a new column goes before it ([D-APP-35](../decisions/versions.md)). `label-pages.csv`
  says `schema:1.1`: a file of 1.0 has no `other_order_ids`, and reads as one with none.
- **TOML**: a list with nothing in it is left out. The types are those of
  [data](README.md#types-versions-and-names).

The examples below are one made-up date, 2026-10-07: batch 1 read one input of 3 pages (two orders and a
packing list) and both its groups are printed; batch 2 read one input of 2 pages (one order whose packing
slip is on the next page, its tracking ID typed by the owner).

## `day.toml`

What the owner did, as it is now: not a journal. A batch amended holds its newest save; a batch undone is
gone.

```toml
schema = "4.1"
sort_rule_syntax = 2
date = "2026-10-07"

[input_pdfs.1]
file_name = "Shopee pagi.pdf"
sha256 = "61459e8a8203c5b1…"        # 64 hex digits
page_count = 3

[input_pdfs.2]
file_name = "Shopee siang.pdf"
sha256 = "9c0d77e1b4a2f830…"
page_count = 2

[sort_rules.1]
name = "default"
order_by = ["ship_by asc", "name asc"]

[[sort_rules.1.groups]]
code = "A"
name = "Sepatu"
filter = 'items.all(name.contains("sepatu"))'

[[sort_rules.1.groups]]
code = "Z"
name = "Lainnya"

[print_batches.1]
create_time = "2026-10-07T08:05:40+07:00"
modify_time = "2026-10-07T08:05:40+07:00"
input_pdfs = [1]
sort_rule_id = 1

[[print_batches.1.group_pdfs]]
code = "A"
file_name = "1-A Sepatu x1.pdf"
press_print_time = "2026-10-07T08:06:02+07:00"
is_printed = true

[[print_batches.1.group_pdfs]]
code = "Z"
file_name = "1-Z Lainnya x1.pdf"
is_printed = true

[print_batches.2]
create_time = "2026-10-07T12:41:15+07:00"
modify_time = "2026-10-07T12:41:15+07:00"
input_pdfs = [2]
sort_rule_id = 1

[[print_batches.2.group_pdfs]]
code = "A"
file_name = "2-A Sepatu x1.pdf"
is_printed = false
# sha256: 0a1b2c…
```

```
Root {
  schema: String                          // "4.1"
  sort_rule_syntax: u32                   // 2: how each filter and order_by below is written (rules-file/conditions.md)
  date: Date                              // equals the folder's name
  input_pdfs: Map<PdfID, InputPdf>        // the inputs stored in the date folder; an undo takes out its own (D-APP-56)
  sort_rules: Map<RuleID, SortRule>       // each rule a live batch used, as it was (rules-file/config.md)
  print_batches: Map<BatchID, PrintBatch> // the live batches
}                                         // then the line # sha256: <hex> of the text before it

InputPdf {
  file_name: String               // the name it had when it was chosen
  sha256: Sha256                  // the file is {batch} Input {pdf} {first 12}.pdf; any other text than a
                                  // SHA-256 is read, and its input warned about as changed (D-APP-68)
  page_count: u16                 // label-pages.csv has a row for each
}

SortRule {
  name: String                    // the rule's, or Custom - Batch n when changed for the batch (D-RULES-7)
  order_by: LabelOrder            // [] is the read order
  groups: List<GroupRule>
}

GroupRule {
  code: String                    // 1-3 letters or digits, unique in the rule
  name: String                    // unique in the rule
  filter: Option<String>          // none: takes every order left; only the last group
  order_by: Option<LabelOrder>    // none: the rule's
}

LabelOrder = List<String>         // "field asc" or "field desc"; each field once

PrintBatch {
  create_time: Datetime           // its first save
  modify_time: Datetime           // its newest save (an amend); a Fix leaves it
  input_pdfs: List<PdfID>         // reading order; an input is of one batch
  sort_rule_id: RuleID
  group_pdfs: List<GroupPdf>      // one per group with a page printed, in the rule's order
}

GroupPdf {                        // its pages are the rows of label-pages.csv with its batch and code
  code: String                    // GroupRule.code, or ? for the rest (groups.md)
  file_name: Path                 // {batch}-{code} {name} x{count}.pdf, or a name given for this batch
  press_print_time: Option<Datetime>  // when Print last opened its preview (Sent); none: not since, or taken back
  is_printed: bool                // the owner's tick
}
```

`PdfID` and `RuleID` take the next number above the highest held. A sort rule no live batch names is left
out at the next write.

- **`sort_rule_syntax`** stands on the second line, so the start reads it with the schema. Without it the date is damaged;
  above 2 the date was saved by a newer version of the app and opens for viewing only
  ([filter language](../rules-file/conditions.md#versions-of-the-language)).
- **A date of 4.0** (v0.11.0-alpha.4 to v0.13.0-alpha.13) has no such line, its sort rules are written in syntax 1, and its
  pages are in `pages.csv`. It is read in the words of today wherever it is read, and the start's **Migrate**, or the next
  change of the date, writes it as 4.1, with `label-pages.csv` in place of `pages.csv`
  ([start](../ui/start.md#older-dates)).

## `label-pages.csv`

A row for every page of every input, sorted by input and page; a page is never skipped, and a gap is
damage. A page holds one label at most: the owner's exports are A6, one label a page. A label is of one order; a rare
one, of two orders sent in one package ([D-LABEL-37](../decisions/label.md)).

```
pdf_id,page,batch_id,group_code,output_page,order_id,part,shop,courier_code,tracking_id,content_id,total_quantity,ship_by_date,weight_grams,province,city,district,other_order_ids,schema:1.1
1,1,1,A,1,580000000000000001,1,Toko Alfa,jnt-express,JY0000001234,1,,2026-10-08,500,JAWA BARAT,KAB. CONTOH,CONTOH TENGAH,,
1,2,1,Z,1,580000000000000002,1,Toko Alfa,spx,SPXID00000000001,2,,2026-10-08,1000,JAWA BARAT,KAB. CONTOH,CONTOH UTARA,580000000000000004,
1,3,1,,,,,,,,,,,,,,,,
2,1,2,A,1,580000000000000003,1,Toko Beta,jnt-express,JY0000005678,1,,2026-10-09,500,JAWA TIMUR,KOTA CONTOH,CONTOH SELATAN,,
2,2,2,A,2,580000000000000003,2,,,,,,,,,,,,
```

- **Where it was printed**: `batch_id`, `group_code`, `output_page`. A group's rows run from `output_page` 1
  with no gap; each `GroupPdf` of `day.toml` has rows, and each row with a group has its `GroupPdf`. A
  two-page order takes two output pages in a row, part 1 first. A page is printed once at most: the app
  makes no reprints ([D-APP-69](../decisions/app-features.md#d-app-69--no-reprints)).
- **A page not printed** has no group: a copy left out, or a page in no copy. Why is in `problems.toml`. A
  copy left out keeps its Order ID and part, and its part 1 what it read as. The already-saved guard and
  Search match printed rows only.
- **What it reads as**: the order's values are on its part 1 only; a part 2 row has its Order ID and part. A
  value the owner typed or picked is the row's value.
- **A label of two orders**: `order_id` is its main order, the one printed at the bottom of the page; `other_order_ids`
  on its part 1 holds its others, with a `+` between them when there are more than one. A later part has the Order ID
  printed on that page, which may be another one than the main. Its items are the label's: nothing says whose they are.
- **Written**: a save or an amend writes its batch's rows whole; an undo takes them out; a Fix writes only
  the values, from `order_id` on, never `part` ([21](../workflow/05-after-save.md#21-check-and-fix)).

```
Page {
  pdf_id: PdfID
  page: u16                       // 1 to the input's page_count
  batch_id: BatchID               // kept for speed: the input's batch in day.toml, so the row reads alone
  group_code: Option<String>      // the group PDF it is printed in; none: not printed
  output_page: Option<u16>        // its page in that group PDF, from 1
  order_id: String                // part 1: its copy's main order; a later part: the one it prints; empty: a page in no copy
  part: Option<u8>                // its place in its copy, 1, 2, …; none: a page in no copy
  shop: String                    // part 1: the listed shop found, else the sender as read; empty: no sender
  courier_code: Option<CourierCode>   // part 1; none: no clue named one
  tracking_id: String             // part 1; an instant label's pickup code when it prints none (D-LABEL-24)
  content_id: Option<OrderContentID>  // part 1; none: no item lines read
  total_quantity: Option<u16>     // part 1; the printed Qty Total, none on the Shopee-style slip
  ship_by_date: Option<Date>      // part 1
  weight_grams: Option<u32>       // part 1; none: not printed or not read
  province: String                // part 1; the receiver's area as printed (reading.md); empty: not printed or not read
  city: String                    // part 1
  district: String                // part 1
  other_order_ids: List<String>   // part 1; the label's other orders, joined with "+"; empty: none
}
```

## `order-contents.csv`

A row for each item of each order content, a content's rows together, sorted by `content_id`, then name,
variant and quantity.

```
content_id,name,variant,quantity,sku,schema:1.0
1,Sepatu Lari,42,1,,
2,"Kaos Polos, Hitam",L,2,KP-HT-L,
2,Kaus Kaki,,3,,
```

```
OrderContentItem {
  content_id: OrderContentID
  name: String
  variant: String                 // empty for `Default` or none
  quantity: u16
  sku: Option<String>             // the item's Seller SKU on the slip; empty: the slip prints none
}
```

Two orders with the same items share one content. Every content a `label-pages.csv` row names has rows here, and
every content here is named by one: an undo takes out the contents only its batch named. A batch saved
again (an amend, or a Fix) keeps the ID its earlier save gave each same content; a new content takes the
highest `content_id` in the file + 1, so an ID an undo freed may be given again, and nothing still names it.
In a group PDF the orders of one content are consecutive in the legacy label order, and may be in several
runs in another ([groups](../labels/groups.md#a-group-pdf)).

## `problems.toml`

What the last read of each batch noted: a save's or an amend's, with the owner's answers; after a Fix, the
printed pages' are the Fix's, without answers, and a page not printed keeps its own. The answers are for
reference only: nothing reads them to decide. On a saved date each stored problem shows as a **warning**, a
page in no group as **left out**, and a verifier type as an error (*errors, saved anyway*).

```toml
schema = "1.0"

[[pages]]
pdf_id = 1
page = 3

[[pages.problems]]
type = "packing_list"

[[pages]]
pdf_id = 2
page = 1

[[pages.problems]]
type = "slip_next_page"

[[pages.problems]]
type = "no_tracking_id"
answer = "JY0000005678"
```

```
Root {
  schema: String                  // "1.0"
  pages: List<PageProblems>       // [[pages]], sorted by input and page; a page with no problem is not in it
  batch: Map<BatchID, List<Problem>>  // what is on no page: the verifier's findings on a batch saved anyway
}

PageProblems {
  pdf_id: PdfID
  page: u16                       // a copy's problem is on its part 1; a page's own on that page
  problems: List<Problem>
}

Problem {
  type: ProblemType
  answer: Option<String>          // the Order ID or tracking ID typed, or the CourierCode picked, at the save
                                  // or amend; a copy kept or left out is no answer: its row's group says it
  pdf_id: Option<PdfID>           // on a batch: the input it is about
  group_code: Option<String>      //   or the group PDF
}
```

| `type` | What it is | Its `answer` |
|---|---|---|
| `unknown_logo` | a problem: a logo `parser.toml` does not know | none |
| `no_order_id` | a problem | the Order ID typed; none: the copy left out, its row in no group |
| `unknown_courier` | a problem: no clue names a courier, or one courier alone that does not decide it | the courier picked |
| `courier_conflict` | a problem: the clues name two or more different couriers; the clues are not stored, the page is the trace ([D-LABEL-29](../decisions/label.md)) | the courier picked |
| `no_tracking_id` | a problem; after a Fix, only where the cell is still empty | the tracking ID typed; none: saved without one |
| `changed_copies` | a problem: an order whose copies differ, on each copy left out when none was printed | none |
| `saved_earlier` | left out: saved in another batch of this date, the printed row with the same Order ID (the 7 dates before are checked, never stored) | none |
| `repeat` | left out: the same label as the printed row of the batch with the same Order ID | none |
| `packing_list`, `not_a_label`, `other_order` | a page in no copy, or a printed page that reads so now | none |
| `unknown_page`, `no_packing_slip`, `slip_next_page`, `no_area`, `no_ship_by` | a warning | none |
| `qty_total_differs` | a warning: the row's `total_quantity` against the sum of its content's items | none |
| `missing`, `doubled`, `order_id_twice`, `no_input`, `split_over_files`, `other_order_of_pages` | the verifier's, on a batch saved anyway or noted by a Fix ([verification](../app/verification.md#the-findings-as-stored)) | none |

Worked out when shown, not stored: *files hold the same orders* (from `label-pages.csv`), *from a shop with no
account* (the shop against `config.toml`'s accounts) and *changed outside the program* (from
`checksum.toml`, and an input against its SHA-256). *Values entered by hand* is shown before the save only.

## `summary.toml`

Every count of each batch, counted from `label-pages.csv`, `problems.toml` and `order-contents.csv`, with a
group's name from `day.toml`: kept for speed, written again by every change that changes it, and counted
again by the verifier. The panel's count of a date's labels and the Stats page's figures are read from
it, Stats with each order content's items from `order-contents.csv` by its `content_id`; without it,
they are counted from the other files in memory, and nothing is written. Units are the picks summed.
A file written by 0.11.0-alpha.4 to alpha.6 still holds each content's items: they are passed over, and
the next change of the date writes the file without them.

**Orders and labels** ([D-APP-76](../decisions/date-files.md)). An input and a shop have both: `order_count`, the orders, and
`label_count`, the labels printed for them, fewer when one label is for two orders. The *combined* a screen shows is the one
less the other, and is not stored. A courier, a group and an order content are shown in labels alone, so they have no
`order_count`. A file of 1.0 has `order_count` alone, which counted labels: it reads as the number of both. A file of another X
is not read, and its date is counted from the other files.

Batch 2 of the example:

```toml
schema = "1.1"

[batches.2.inputs.2]
order_count = 1
label_count = 1
shops = ["Toko Beta"]

[[batches.2.inputs.2.problems]]
type = "slip_next_page"
page_count = 1

[[batches.2.inputs.2.problems]]
type = "no_tracking_id"
page_count = 1

[[batches.2.shops]]
shop = "Toko Beta"
order_count = 1
label_count = 1
earliest_ship_by_date = "2026-10-09"
latest_ship_by_date = "2026-10-09"

[[batches.2.shops.couriers]]
courier_code = "jnt-express"
label_count = 1

[[batches.2.shops.picking_list]]
name = "Sepatu Lari"
variant = "42"
quantity = 1

[[batches.2.shops.groups]]
code = "A"
name = "Sepatu"
label_count = 1

[[batches.2.shops.groups.order_contents]]
content_id = 1
label_count = 1
first_output_page = 1
```

```
Root {
  schema: String                  // "1.1"
  batches: Map<BatchID, BatchSummary>
}

BatchSummary {
  inputs: Map<PdfID, InputSummary>
  shops: List<ShopSummary>
}

InputSummary {                    // the ledger's brackets on the Day screen
  order_count: u16                // the orders on its copies printed, each label's others with them
  label_count: u16                // its copies printed
  shops: List<String>             // the shops of its orders, each once, sorted (D-APP-50)
  left_out: List<PageCount>       // every page not printed, by why
  problems: List<PageCount>       // the pages that carry each other problem or warning
}

PageCount { type: ProblemType, page_count: u16 }

ShopSummary {
  shop: String                    // as label-pages.csv holds it; empty: no sender
  order_count: u16
  label_count: u16
  earliest_ship_by_date: Option<Date>
  latest_ship_by_date: Option<Date>
  couriers: List<CourierCount>    // most labels first
  picking_list: List<ItemPick>    // its units per item
  groups: List<GroupSummary>      // its labels in each group that has any
  left_out: List<PageCount>       // its copies' pages not printed, by why
}

CourierCount { courier_code: Option<CourierCode>, label_count: u16 }   // none: Unknown

GroupSummary {
  code: String                    // GroupPdf.code
  name: String                    // kept for speed: the group's name in day.toml's sort rule
  label_count: u16
  order_contents: List<ContentSummary>   // each run in printing order; a sort may split a content into
                                         // runs (D-LABEL-15), so a content may be here twice
}

ContentSummary {
  content_id: Option<OrderContentID>     // none: no item lines read; its items: order-contents.csv
  label_count: u16
  first_output_page: u16          // where the run starts in the group PDF
}

ItemPick { name: String, variant: String, quantity: u16, sku: Option<String> }
```

## `checksum.toml`

The SHA-256 of `label-pages.csv`, `order-contents.csv` and `problems.toml`, as the app last wrote them.
`summary.toml` is counted from them, so it has none; `day.toml` keeps its own seal.

```toml
schema = "1.0"

[sha256]
"order-contents.csv" = "e019…"
"label-pages.csv" = "c4e1…"
"problems.toml" = "77ab…"
```

```
Root {
  schema: String                  // "1.0"
  sha256: Map<Path, Sha256>       // by file name: label-pages.csv, order-contents.csv, problems.toml
}
```

## The summaries made on request

A summary is saved on request only where the owner chooses, never into the data folder: **Save to PDF** on
the [Summary](../ui/summary.md) screen ([D-UI-23](../decisions/ui-screens.md)) and on the
[Summary page](../ui/range-summary.md) of several dates ([D-UI-27](../decisions/ui-screens.md)). It says what the files said
when it was made ([day summary](../labels/day-summary.md)). A `{batch} Summary - {account}.pdf` in a date
folder is not an output of any batch: it is an *other* file, left alone by a cleanup, a revert and an amend
([D-APP-55](../decisions/date-files.md)).
