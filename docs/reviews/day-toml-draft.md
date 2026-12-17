# A date's files, reworked: the owner's draft

The owner's draft of a date's files for v0.11 ([R-APP-21](app.md), [Q-APP-31](../software-design/questions/app.md)).
Not the design and not built; the design in force is [files.md](../software-design/data/files.md). The owner's
form (2026-12-17): "inputs (PDF) + config snapshots (rules) ---> + parser --> output PDF, parse result
snapshots, summary".

## The files

- `day.toml`: what went in and what the owner did: the inputs, the rules as used, the batches, the prints,
  the reprints. Not a journal: only the steps that make the result.
- `pages.csv`: the read, one row for every page of every input; a page is never skipped. A row holds its
  batch; a page of a written order holds the order and its group. A gap, or pages missing at an input's end,
  is invalid data.
- `summary.toml`: what the rows point to (the order contents) and the totals a summary shows, costly to count
  again; the verifier's errors. Kept, never removed; it names shops, never accounts, and depends on no setting.
  It holds the SHA-256 of the other two. `order-contents.toml` and `orders.csv` are gone.
- From 3.2, the migration makes `pages.csv` from `orders.csv` and the left-out lists, and reads the stored
  inputs again only for the warnings (3.2 keeps them as text) and for the pages of a batch older than 3.2.

## `day.toml`

```
day.toml {
  schema: String                                 // "4.0"
  date: Date                                     // equals the folder's name
  input_pdfs: Map<PdfID, LabelPdf>
  label_sort_rules: Map<RuleID, LabelSortRule>   // each plan a live batch used, as it was
  print_batches: Map<BatchID, PrintBatch>        // the live batches
  reprints: List<Reprint>
}                                                // then: # sha256: <hex> of the text before it

LabelPdf {
  filename: String                // the name it had when it was chosen
  size: u64
  hash_sha256: Sha256             // stored as {batch} Input {pdf} {first 12}.pdf
  page_count: u16                 // pages.csv has a row for each
  create_time: Datetime           // of the chosen file
  modify_time: Datetime
}

LabelSortRule {
  name: String                    // the rule's, or Custom - Batch n when changed for the batch (D-RULES-7)
  order_by: LabelOrder            // [] is the read order
  groups: List<LabelGroupRule>
}

LabelGroupRule {
  code: String                    // 1-3 letters or digits, unique in the rule
  name: String                    // unique in the rule
  filter: Option<String>          // none: takes every order left; only the last group
  order_by: Option<LabelOrder>    // none: the rule's
}

LabelOrder = List<String>         // "field asc" or "field desc"; each field once

PrintBatch {
  create_time: Datetime           // first save
  modify_time: Datetime           // newest save (an amend)
  input_pdfs: List<PdfID>         // reading order
  sort_rule_id: RuleID
  groups: List<PrintGroup>        // printing order; a skipped group or one with no order has none
}

PrintGroup {
  code: String                    // LabelGroupRule.code
  output_path: Path               // {batch}-{code} {name} x{count}.pdf, or the name given for the batch
  press_print_time: Option<Datetime>  // when Print last opened its preview
  is_printed: bool                // the owner's tick
}

Reprint {
  number: u8                      // 1, 2, … within the date
  output_path: Path               // Reprint {n} x{count}.pdf
  order_ids: List<String>         // printing order
}
```

## `pages.csv`

Rows sorted by input and page. The field names are the headers; an absent value is an empty cell. The last
column's header is `schema:1.0` and its cells are empty; a new column goes before it.

```
Page {
  batch_id: BatchID
  pdf_num: PdfID
  page: u16                       // 1 to the input's page_count
  part: PagePart
  order_id: String                // label, continued: the copy's order; else empty
  left_out: Option<LeftOutReason> // label, continued: none when the copy is written
                                  // the rest only on a written copy's label row:
  group_code: String              // PrintGroup.code
  print_index: u16                // its place in the group PDF: 1, 2, …
  tracking_id: String             // an instant label's pickup code when it prints none (D-LABEL-24)
  courier_code: Option<CourierCode>   // none: no clue named one
  shop: String                    // the shop found, else the sender as read; empty: no sender
  province: String                // empty: not printed or not read
  city: String
  district: String
  weight_grams: Option<u32>
  content_id: OrderContentID
  total_quantity: Option<u16>     // the printed Qty Total; none on the Shopee-style slip
  ship_by_date: Option<Date>
  warnings: List<WarningKind>     // `;` between them
}
```

## `summary.toml`

```
summary.toml {
  schema: String                  // "1.0"
  day_sha256: Sha256              // the seal of day.toml as written
  pages_csv_sha256: Sha256        // of pages.csv as written
  auto_increment: OrderContentID  // the next free content ID
  order_content: Map<OrderContentID, OrderContent>
  pdf_summary: Map<PdfID, PdfSummary>
  batch_summary: Map<BatchID, BatchSummary>
}                                 // then: # sha256: <hex> of the text before it

OrderContent { items: List<ItemPick> }   // sorted by name, variant, quantity

PdfSummary {                      // a batch's orders, ship-by dates and couriers are its inputs' summed
  order_count: u16                // its copies written
  left_out_pages: u16             // its pages in no copy or in a copy not written
  earliest_ship_by_date: Option<Date>
  latest_ship_by_date: Option<Date>
  couriers: List<CourierStats>    // most orders first
  shops: List<ShopStats>          // most orders first
  warnings: List<WarningCount>
}

CourierStats { courier: Option<CourierCode>, orders: u16 }   // none: Unknown
ShopStats { name: String, orders: u16, units: u16 }          // name as pages.csv holds it
WarningCount { kind: WarningKind, orders: u16 }

BatchSummary {
  picking_list: List<ItemPick>    // units per item over the batch
  groups: List<GroupSummary>      // in PrintBatch.groups' order
  errors: List<VerifierError>     // only on a batch saved anyway
}

GroupSummary {
  code: String                    // PrintGroup.code
  name: String
  order_count: u16
  order_contents: List<OrderContentSummary>   // each content once, in the order it is first printed
}

OrderContentSummary { content_id: OrderContentID, order_count: u16 }

VerifierError {                   // a finding of the verifier as data; an input's summary shows those naming it
  check: VerifierCheck
  pdf: Option<PdfID>
  page_start: Option<u16>
  page_end: Option<u16>
  order_id: Option<String>
  group: Option<String>           // PrintGroup.code
}
```

## The types the files share

```
ItemPick {
  name: String
  variant: String                 // empty for `Default` or none
  quantity: u16
  sku: Option<String>             // the Seller SKU on the slip
}

PagePart      = label | continued                                    // a page of a copy
              | packing_list | not_a_label | no_order_id | other_order   // a page in no copy
LeftOutReason = repeat | repeat_none_kept | saved_earlier            // the written copy: by its order_id
WarningKind   = no_tracking_id | unknown_courier | courier_conflict | typed_order_id | typed_tracking_id
              | chosen_courier | no_packing_list | packing_list_next_page | qty_total_differs | no_area
VerifierCheck = input_file (V2) | ledger (V3) | order_ids (V4) | group_pdf (V5)

PdfID          = u8               // an input of the date
BatchID        = u8               // 1, 2, 3, … within the date
RuleID         = u8
OrderContentID = u16
CourierCode    = String           // the courier's ID, Courier.code of parser.toml (D-UI-48)
Sha256         = String           // 64 hex digits, lower case
Path           = String           // a file name in the date folder
Date           = 2026-10-07       // YYYY-MM-DD
Datetime       = 2026-10-07T14:26:00+07:00
```

## Open

- The name of `summary.toml`, now that it holds the order contents too.
- The read's answers (an Order ID or tracking ID typed, a courier chosen, the copy picked) are in `pages.csv`,
  marked by their warning; `day.toml` does not keep them, so the inputs and `day.toml` alone do not make the
  same result again.
