# `day.toml` rework: the owner's draft

The owner's draft of a new `day.toml`, still being written ([R-APP-21](app.md)). It is not the design and
nothing of it is built; the design in force is [files.md](../software-design/data/files.md).

## The draft

```
# day.toml
# Meant to be the full info of a day, and also a cache for summary

Root {
  schema: String                  // "3.2"
  date: Date                      // equals the folder's name
  orders_csv_sha256: Sha256
  order_contents_sha256: Sha256
  input_pdfs: Map<PdfID, LabelPdf>
  pdf_summary: Map<PdfID, PDFSummary>
  label_sort_rules: Map<RuleID, LabelSortRule>   // each rule a live batch used, as it was
  label_batches: List<LabelBatch>                // the live batches
  reprints: List<Reprint>
}                                 // then: # sha256: <hex>

LabelPdf {
  filename: String
  size: u64
  hash_sha256: String             // stored as {batch} Input {pdf} {first 12}.pdf
  create_time: Datetime
  modify_time: Datetime
}

PDFSummary {
  order_count: u16
  page_count: u16
  earliest_ship_by_date: Option<Date>
  latest_ship_by_date: Option<Date>
  couriers: List<CourierStats>
  left_out_pages: List<LeftOutPages>
  shops: List<ShopStats>
  warnings: List<M>
  errors: List<String>
}

CourierStats {
	courier_id: u16
	orders: u16
}

LeftOutPages {
  page_start: u16
  page_end: u16
  reason: PageReason              // packing_list | not_a_label | no_order_id | other_order
}

LabelBatch {
  id: BatchID
  create_time: Datetime           // first save
  modify_time: Datetime           // newest save (an amend)
  input_pdfs: List<PdfID>         // reading order
  sort_rule_id: RuleID
  result_groups: List<LabelGroup>
  picking_list: List<ItemPick>
  earliest_ship_by_date: Option<Date>
  latest_ship_by_date: Option<Date>
  couriers: List<CourierCode>
  left_out: List<LeftOutCopy>
  order_count: u16
  summary_pdf_path: Path          // empty for a new batch
}

LabelGroup {
  code: String
  output_path: Path               // {batch}-{code} {name} x{count}.pdf
  press_print_time: Option<Datetime>
  is_printed: bool                // the owner's tick
  order_contents: List<OrderContentSummary>
}

OrderContentSummary { content_id: OrderContentID, order_count: u16 }

LeftOutCopy {
  order_id: String
  pdf: PdfID
  page_start: u16
  page_end: u16
  reason: LeftOutReason           // repeat | repeat_none_kept | saved_earlier
  kept: Option<Kept>
}

Reprint {
  number: u8
  output_path: Path               // Reprint {n} x{count}.pdf
  order_ids: List<String>         // printing order
}
```

## The types the draft names but does not define

Taken from the current design ([files.md](../software-design/data/files.md),
[config.md](../software-design/rules-file/config.md), [data](../software-design/data/README.md#types-versions-and-names)),
except `ShopStats` and `M`, which the current design does not have.

```
ShopStats {                       // not in the current design; shaped like CourierStats
  shop: String
  orders: u16
}

M                                 // not in the current design; today's warnings are List<String>

LabelSortRule {
  name: String                    // unique
  enabled: bool                   // false: kept, not offered on the Sort screen
  label_order: LabelOrder         // [] is the read order
  label_groups: List<LabelGroupRule>
}

LabelGroupRule {
  code: String                    // 1-3 letters or digits, unique in the rule
  name: String                    // unique in the rule
  filter: Option<String>          // none: takes every order left; only the last group
  label_order: Option<LabelOrder> // none: the rule's
}

LabelOrder = List<String>         // "field asc" or "field desc"; each field once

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

PdfID          = u8               // an input of the date
BatchID        = u8               // 1, 2, 3, … within the date
RuleID         = u8
OrderContentID = u16
CourierCode    = String           // Courier.code of parser.toml
Sha256         = String           // 64 hex digits, lower case
Path           = String           // a file name in the date folder
Date           = 2026-10-07
Datetime       = 2026-10-07T14:26:00+07:00
```
