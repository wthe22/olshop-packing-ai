# A date's files, reworked: the owner's draft

The owner's draft of a date's files for v0.11 ([R-APP-21](app.md), [Q-APP-31](../software-design/questions/app.md)).
Not the design and not built; the design in force is [files.md](../software-design/data/files.md). The owner's
form (2026-12-17): "inputs (PDF) + config snapshots (rules) ---> + parser --> output PDF, parse result
snapshots, summary". The goal: "to be able to reparse/fix batch or dates in case i got my parser.toml wrong".

## The files

- `day.toml`: what went in and what the owner did: the inputs, the rules as used, the batches, the prints,
  the reprints. Only what a reparse does not change: a reparse reads it and writes nothing to it.
- `pages.csv`: the read, one row for every page of every input; a page is never skipped. A gap, or pages
  missing at an input's end, is invalid data. A reparse writes it again.
- `problems.toml`: what went wrong in the read, and the owner's answers to it (the owner's choice,
  2026-12-17). A reparse keeps an answer while the same problem comes up on the same page.
- `summary.toml`: the order contents the rows point to, and the totals a summary shows. Kept, never removed;
  it names shops, never accounts, and depends on no setting. It holds the SHA-256 of the other three.
- Stored twice, checked by the verifier: an input's batch (`day.toml`, every row); a problem's page (its row's
  `problem_id`, its `pdf_id` and `page`); a batch's group codes (its rule, its `groups`); the totals (`summary.toml`,
  counted again from `pages.csv`).
- A reparse writes `pages.csv`, `problems.toml`, `summary.toml` and the group PDFs again. `orders.csv` and
  `order-contents.toml` are gone. From 3.2, the migration reads the stored inputs again.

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
  modify_time: Datetime           // newest save (an amend); a reparse leaves it
  input_pdfs: List<PdfID>         // reading order
  sort_rule_id: RuleID
  groups: List<PrintGroup>        // one per group of the rule as used, in its order
}

PrintGroup {
  code: String                    // LabelGroupRule.code
  file_name: Option<String>       // given for this batch; none: {batch}-{code} {name} x{count}.pdf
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

- Every row says its input, page, batch, group, output page, order and part. The order's data (shop,
  courier, tracking ID, content, …) is on part 1 only, said once.
- A page in no copy has no order and no part; its problem says why (`packing_list`, `not_a_label`,
  `other_order`).
- A page is written when it has a group; the group PDF is its rows in `output_page` order. A copy not
  written says why in the problems of its part 1.

```
Page {
  pdf_id: PdfID
  page: u16                       // 1 to the input's page_count
  batch_id: BatchID
  group_code: String              // PrintGroup.code; empty: not written
  output_page: Option<u16>        // its page in the group PDF: 1, 2, …; none: not written
  shop: String                    // part 1: the shop found, else the sender as read; empty: no sender
  order_id: String                // the copy's order; empty: a page in no copy, or no Order ID read or typed
  part: Option<u8>                // the page's place in its copy: 1, 2, …; none: a page in no copy
  courier_code: Option<CourierCode>   // part 1; none: no clue named one
  tracking_id: String             // part 1; an instant label's pickup code when it prints none (D-LABEL-24)
  content_id: Option<OrderContentID>  // part 1; none: no packing slip
  total_quantity: Option<u16>     // part 1; the printed Qty Total, none on the Shopee-style slip
  ship_by_date: Option<Date>      // part 1
  weight_grams: Option<u32>       // part 1
  province: String                // part 1; empty: not printed or not read
  city: String                    // part 1
  district: String                // part 1
  problem_id: Option<ProblemID>   // its problems, [[read.N]] in problems.toml
}
```

## `problems.toml`

```
problems.toml {
  schema: String                                // "1.0"
  read: Map<ProblemID, PageProblems>            // [read.N]: the page whose problem_id is N
  verifier: Map<BatchID, List<VerifierError>>   // only on a batch saved anyway
}

PageProblems {                    // what the page's lines need, then its problems
  pdf_id: PdfID
  page: u16
  order_id: String                // the copy's order; empty: a page in no copy, or none read or typed
  shop: String                    // the order's shop; empty: no order, or no sender
  problems: List<Problem>
}

Problem {
  type: ProblemType
  answer: Option<String>          // the owner's, where the type takes one
  batch: Option<BatchID>          // saved_earlier: the batch that has the order
  printed: Option<u16>            // qty_total_differs: the Qty Total printed
  counted: Option<u16>            //   and the item lines' sum
}

VerifierError {                   // a finding of the verifier as data
  check: VerifierCheck
  pdf_id: Option<PdfID>
  page_start: Option<u16>
  page_end: Option<u16>
  order_id: Option<String>
  shop: Option<String>            // the order's shop, when it names an order
  group: Option<String>           // PrintGroup.code
}
```

```toml
[read.3]
pdf_id = 1
page = 7
order_id = "580000000000000001"
shop = "Toko Alfa"
problems = [
  { type = "slip_next_page" },
  { type = "no_tracking_id", answer = "JY0000001234" },
]
```

| `type` | The `answer` |
|---|---|
| `no_order_id` | the Order ID typed; none: skipped, the copy left out |
| `no_tracking_id` | the tracking ID typed; none: saved without one |
| `courier_conflict` | the courier chosen (`CourierCode`) |
| `changed_copies` | `keep` or `leave_out`, for each copy of an order whose copies differ |
| `saved_earlier` | `keep_earlier` (left out) or `save_again` |
| `repeat` | none: the same label as a copy written in the batch, left out |
| `packing_list`, `not_a_label`, `other_order` | none: a page in no copy, left out |
| `unknown_courier`, `no_packing_slip`, `slip_next_page`, `qty_total_differs`, `no_area` | none: a warning |

## `summary.toml`

Every summary is made from `day.toml`, `summary.toml` and `problems.toml`, never from `pages.csv`: of a batch,
of a date and of many dates, of all accounts or of one. It counts by shop; a summary of all accounts adds
the shops up, one account's adds its shops, found in `config.toml` when shown. Units are the picks summed.
The panel and Stats check `summary.toml`'s own seal only; the SHA-256 of the others are checked when a date
opens.

```
summary.toml {
  schema: String                  // "1.0"
  day_sha256: Sha256              // the seal of day.toml as written
  pages_csv_sha256: Sha256        // of pages.csv as written
  problems_sha256: Sha256         // of problems.toml as written
  auto_increment: OrderContentID  // the next free content ID
  order_content: Map<OrderContentID, OrderContent>
  pdf_summary: Map<PdfID, PdfSummary>
  batch_summary: Map<BatchID, BatchSummary>
}                                 // then: # sha256: <hex> of the text before it

OrderContent { items: List<ItemPick> }   // sorted by name, variant, quantity

PdfSummary {                      // an input, shared by the shops of its orders
  order_count: u16                // its copies written
  shops: List<String>             // the shops of its orders, each once, sorted
  left_out: List<LeftOutCount>    // its pages not written, by why: the ledger's brackets
  problems: List<ProblemCount>    // its read problems, by type, every type; a screen counts the warnings
  verifier_errors: u16            // the verifier's errors naming it
}

LeftOutCount { type: ProblemType, pages: u16 }
ProblemCount { type: ProblemType, count: u16 }

BatchSummary {
  group_files: List<GroupFile>    // the groups with a file, in PrintBatch.groups' order
  shops: List<ShopSummary>        // the batch's orders, by shop
}

GroupFile { code: String, output_path: Path }    // the group PDF's name

ShopSummary {
  shop: String                    // as pages.csv holds it; empty: no sender
  order_count: u16
  earliest_ship_by_date: Option<Date>
  latest_ship_by_date: Option<Date>
  couriers: List<CourierStats>    // most orders first
  picking_list: List<ItemPick>    // its units per item
  groups: List<GroupSummary>      // its orders in each group that has any
}

CourierStats { courier: Option<CourierCode>, orders: u16 }   // none: Unknown

GroupSummary {
  code: String                    // PrintGroup.code
  order_count: u16
  order_contents: List<OrderContentSummary>   // each content once, by first_output_page
}

OrderContentSummary {
  content_id: OrderContentID
  order_count: u16
  first_output_page: u16         // where it first prints in the group PDF: every shop's contents sort by it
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

VerifierCheck = input_file (V2) | ledger (V3) | order_ids (V4) | group_pdf (V5)

PdfID          = u8               // an input of the date
BatchID        = u8               // 1, 2, 3, … within the date
RuleID         = u8
ProblemID      = u16              // 1, 2, … in each write of pages.csv
OrderContentID = u16
CourierCode    = String           // the courier's ID, Courier.code of parser.toml (D-UI-48)
Sha256         = String           // 64 hex digits, lower case
Path           = String           // a file name in the date folder
Date           = 2026-10-07       // YYYY-MM-DD
Datetime       = 2026-10-07T14:26:00+07:00
```

## Open

- The name of `summary.toml`, now that it holds the order contents too.
- A group PDF a reparse changes keeps its tick in `day.toml`, though the pages printed were the old ones.
