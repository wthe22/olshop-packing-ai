# `day.toml` rework: the owner's draft

The owner's draft of a date's files for v0.11 ([R-APP-21](app.md), [Q-APP-31](../software-design/questions/app.md)).
Not the design and not built; the design in force is [files.md](../software-design/data/files.md). The owner's
idea (2026-12-17): "day.toml holds truth. summary holds whatever that depends on parsing result and helps
reduce compute load when showing summary (like cache)".

## The two files

- `day.toml` holds the truth: only what cannot be made again from the other files.
- `summary.toml` is a cache, made from the date's files and its stored inputs, never read for a decision. It
  names the seal of the `day.toml` it was made from; with another seal, or when it does not read, it is made
  again. A save writes it in the same change as the others; read-only writes none and keeps it in memory.
- `orders.csv` (2.2) and `order-contents.toml` (1.1) stay as they are.
- From 3.2, the migration writes `day.toml` 4.0 and makes `summary.toml` by reading the stored inputs again:
  3.2 keeps its warnings as text, which is never parsed.
- An account's summary still counts from `orders.csv`: the cache holds the date's totals for all accounts.

## `day.toml`

```
day.toml {
  schema: String                                 // "4.0"
  date: Date                                     // equals the folder's name
  orders_csv_sha256: Sha256                      // of orders.csv as written
  order_contents_sha256: Sha256                  // of order-contents.toml as written
  input_pdfs: Map<PdfID, LabelPdf>
  label_sort_rules: Map<RuleID, LabelSortRule>   // each plan a live batch used, as it was
  print_batches: Map<BatchID, PrintBatch>        // the live batches
  reprints: List<Reprint>
}                                                // then: # sha256: <hex> of the text before it

LabelPdf {
  filename: String                // the name it had when it was chosen
  size: u64
  hash_sha256: Sha256             // stored as {batch} Input {pdf} {first 12}.pdf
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

## `summary.toml`

```
summary.toml {
  schema: String                  // "1.0"
  day_sha256: Sha256              // the seal of the day.toml it was made from
  pdf_summary: Map<PdfID, PdfSummary>
  batch_summary: Map<BatchID, BatchSummary>
}

PdfSummary {                      // an input; a batch's orders, ship-by dates and couriers are its inputs' summed
  page_count: u16
  order_count: u16                // orders written from it
  earliest_ship_by_date: Option<Date>
  latest_ship_by_date: Option<Date>
  couriers: List<CourierStats>    // most orders first
  shops: List<ShopStats>          // most orders first
  left_out: List<LeftOutPages>    // its pages in no copy
  warnings: List<ReadWarning>
}

CourierStats {
  courier: Option<CourierCode>    // none: no clue named one (Unknown)
  orders: u16
}

ShopStats {
  name: String                    // the shop as orders.csv holds it; empty: no sender
  orders: u16
  units: u16
}

LeftOutPages {
  page_start: u16
  page_end: u16
  reason: PageReason
}

ReadWarning {                     // a warning of the read as data; its line is made when shown
  kind: WarningKind
  order_id: Option<String>        // the written order it is about; its pages are in orders.csv
  other_pdf: Option<PdfID>        // same_orders: the input that holds them too
}

BatchSummary {
  picking_list: List<ItemPick>    // units per item over the batch
  groups: List<GroupSummary>      // in PrintBatch.groups' order
  left_out: List<LeftOutCopy>     // copies of its inputs not written
  errors: List<VerifierError>     // only on a batch saved anyway
}

GroupSummary {
  code: String                    // PrintGroup.code
  name: String
  order_count: u16
  order_contents: List<OrderContentSummary>   // each content once, in the order it is first printed
}

OrderContentSummary { content_id: OrderContentID, order_count: u16 }

LeftOutCopy {
  order_id: String
  pdf: PdfID
  page_start: u16
  page_end: u16
  reason: LeftOutReason
  kept: Option<Kept>              // none for repeat_none_kept
}

VerifierError {                   // a finding of the verifier as data; an input's summary shows those naming it
  check: VerifierCheck
  pdf: Option<PdfID>
  page_start: Option<u16>
  page_end: Option<u16>
  order_id: Option<String>
  group: Option<String>           // PrintGroup.code
}
```

## The types both use

```
ItemPick {
  name: String
  variant: String                 // empty for `Default` or none
  quantity: u16
  sku: Option<String>             // the Seller SKU on the slip
}

Kept = { pdf: PdfID, page_start: u16 }   // repeat: the copy written
     | { batch: BatchID }                // saved_earlier: the batch that has it

LeftOutReason = repeat | repeat_none_kept | saved_earlier
PageReason    = packing_list | not_a_label | no_order_id | other_order
WarningKind   = no_tracking_id | unknown_courier | courier_conflict | typed_order_id | typed_tracking_id
              | chosen_courier | no_packing_list | packing_list_next_page | qty_total_differs | no_area
              | same_orders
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
