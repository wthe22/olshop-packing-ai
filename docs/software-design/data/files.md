# A date's files

`day.toml`, `orders.csv` and `order-contents.toml` are the truth of a date, for every account
([D-APP-39](../decisions/app.md)). Every decision (the already-saved guard, the next batch number, what may be
reverted or amended) reads them as they are on disk. They hold what is true now: a reverted batch is gone
from them, an amended one is replaced, and no history of either is kept. Every order traces to its source,
the pages of a stored input it was read from (`pdf_num`, `page_start`, `page_end`).

How they are written together is in [save](save.md). Each is written whole, to the change's working folder first; a key or a
column added by hand is not kept. `day.toml` holds the SHA-256 of `orders.csv` and `order-contents.toml`, and its
last line, a TOML comment `# sha256: <hex>`, the SHA-256 of the text before it. A `day.toml` whose seal does not
hold, or that has none (written by hand), is read as it is and named as changed outside the program
([D-APP-68](../decisions/date-files.md)); the next save seals it again.

## `day.toml`

```
Root {
  schema: String                // "3.2"
  date: Date                    // equals the folder's name
  orders_csv_sha256: Sha256     // of orders.csv as written
  order_contents_sha256: Sha256 // of order-contents.toml as written
  input_pdfs: Map<PdfID, LabelPdf>               // the inputs stored in the date folder; an undo takes out those no other live batch uses (D-APP-56)
  label_sort_rules: Map<RuleID, LabelSortRule>   // each rule a live batch used, as it was, its label orders included (rules-file/config.md); one saved before v0.10 has no label_order: the legacy order until Check data writes it in (D-RULES-10)
  label_batches: List<LabelBatch>                // the live batches
  reprints: List<Reprint>                        // an older version's reprints, where it made one: used by nothing, written back unchanged by every change of the date until the date files' migration drops them
}                               // then the line # sha256: <hex> of the text before it

LabelPdf {
  filename: String              // the name it had when it was chosen
  size: u64
  hash_sha256: String           // the file is {batch} Input {pdf} {first 12}.pdf; any other text than a
                                // SHA-256 is read, and its input warned about as changed (D-APP-68)
  create_time: Datetime         // of the chosen file
  modify_time: Datetime
  order_count: u16              // orders written from it
  page_count: u16
  earliest_ship_by_date: Option<Date>
  latest_ship_by_date: Option<Date>
  couriers: List<CourierCode>
  shops: List<String>           // the shops of the orders written from it, each once, sorted ([D-APP-50](../decisions/versions.md))
  warnings: List<String>        // the findings that name this input
  errors: List<String>
}

LabelBatch {
  id: BatchID
  create_time: Datetime         // its first save
  modify_time: Datetime         // its newest save (an amend)
  input_pdfs: List<PdfID>       // reading order
  sort_rule_id: RuleID
  result_groups: List<LabelGroup>
  picking_list: List<ItemPick>  // units per item over the batch, as the summary PDF prints them
  earliest_ship_by_date: Option<Date>
  latest_ship_by_date: Option<Date>
  couriers: List<CourierCode>
  warnings: List<String>
  errors: List<String>          // the verifier's, only on a batch saved anyway
  left_out: List<LeftOutCopy>
  left_out_pages: List<LeftOutPages>  // 3.2: pages in no copy (D-APP-59); none on a batch of 3.1 or older
  order_count: u16
  summary_pdf_path: Path        // empty for a new batch; an older batch keeps its name, ignored (D-APP-55)
}

LabelGroup {
  code: String                  // LabelGroupRule.code
  output_path: Path             // {batch}-{code} {name} x{count}.pdf, in the date folder
  press_print_time: Option<Datetime>  // when Print last opened its preview; none: not since the save, or taken back
  is_printed: bool              // the owner's tick
  order_contents: List<OrderContentSummary>   // each content once, in the order it is first printed
}

OrderContentSummary { content_id: OrderContentID, order_count: u16 }

LeftOutCopy {                   // a copy of an order not written
  order_id: String
  pdf: PdfID
  page_start: u16
  page_end: u16
  reason: LeftOutReason         // repeat | repeat_none_kept | saved_earlier
  kept: Option<Kept>            // repeat: { pdf, page_start } of the copy written; saved_earlier: { batch };
                                // none for repeat_none_kept: no copy of the order was written
}

LeftOutPages {                  // a run of pages of one input in no copy, for one reason
  pdf: PdfID
  page_start: u16
  page_end: u16
  reason: PageReason            // packing_list | not_a_label | no_order_id | other_order
}

Reprint {                       // an older version's, carried through as written and used by nothing (D-APP-69)
  number: u8                    // 1, 2, … within the date
  output_path: Path             // Reprint {n} x{count}.pdf
  order_ids: List<String>       // in printing order
}
```

`PdfID`, `RuleID` and `OrderContentID` are never given twice within a date: the next one is one more than
the highest held. A sort rule or a content no live batch names is left out at the next write.

## `orders.csv`

One row per order of a live batch, in printing order; an `order_id` stands once per batch, so twice on a date
only when a later batch saved it again with another label ([D-UI-37](../decisions/ui-screens.md)). The field
names are the CSV headers; an absent value is an empty cell. The last column's header is `schema:2.2` and its cells are
empty: a reader finds a column by its header and passes over that one; a new column goes before it
([D-APP-35](../decisions/versions.md)).

```
Order {
  pdf_num: PdfID                // the input its written copy is in
  page_start: u16
  page_end: u16
  order_id: String
  tracking_id: String           // an instant label's pickup code when it prints no tracking ID (D-LABEL-24)
  courier_code: CourierCode
  shop: String                  // the listed shop found, else the sender as read; empty: no sender
  province: String              // the receiver's area as printed (reading.md); empty: not printed or not read
  city: String
  district: String
  weight_grams: u32             // empty: not printed or not read
  content_id: OrderContentID
  total_quantity: u16           // the printed Qty Total; empty on the Shopee-style slip
  ship_by_date: Date
  batch_id: BatchID
  group_code: String            // LabelGroup.code
}
```

## `order-contents.toml`

```
Root {
  schema: String                // "1.1"
  auto_increment: OrderContentID          // the next free ID
  order_content: Map<OrderContentID, OrderContent>
}

OrderContent {                  // what an order is packed with (D-LABEL-15)
  items: List<ItemPick>         // sorted by name, variant, quantity
}

ItemPick {
  name: String
  variant: String               // empty for `Default` or none
  quantity: u16
  sku: Option<String>           // the item's Seller SKU on the slip; none: the slip prints none
}
```

Two orders with the same content share one ID. In a group PDF the orders of one content ID are
consecutive in the legacy label order, and may be in several runs in another ([groups](../labels/groups.md#a-group-pdf)). A batch saved again (an amend, or reading labels again) keeps
the ID its earlier save gave each same content; an ID is never given to another content. When `orders.csv` is
missing, its IDs are not known: the date's batches read again take new IDs from `order-contents.toml`'s
`auto_increment`.

## The summaries made on request

A summary is saved on request only where the owner chooses, never into the data folder: **Save to PDF** on
the [Summary](../ui/summary.md) screen ([D-UI-23](../decisions/ui-screens.md)) and on the
[Summary page](../ui/range-summary.md) of several dates ([D-UI-27](../decisions/ui-screens.md)). It says what the files said
when it was made ([day summary](../labels/day-summary.md)). A `{batch} Summary - {account}.pdf` in a date
folder is not an output of any batch: it is an *other* file, left alone by a cleanup, a revert and an amend
([D-APP-55](../decisions/date-files.md)).
