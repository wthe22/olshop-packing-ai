# A date's files, reworked: the owner's draft

The owner's draft of a date's files for v0.11 ([R-APP-21](app.md), [Q-APP-31](../software-design/questions/app.md)).
Not the design and not built; the design in force is [files.md](../software-design/data/files.md). The owner's
form (2026-12-17): "inputs (PDF) + config snapshots (rules) ---> + parser --> output PDF, parse result
snapshots, summary". The goal: "to be able to reparse/fix batch or dates in case i got my parser.toml wrong";
and "each file has clear scope and no messy reads everywhere".

Review 2 (2026-12-18) fixed four faults: a reread could move a printed order, drop an answer, leave a reprint
pointing at nothing, and stop halfway with old and new files mixed. The owner answered Q1 to Q5 on
2026-12-18 ([the owner's answers](#the-owners-answers)): with its inputs all there, a reread never stops; Q6
[waits](#waits-for-the-owner), and can wait until the build. The owner then removed reprints ([D-APP-69](../software-design/decisions/app-features.md#d-app-69--no-reprints)):
the draft holds none, and the migration drops the ones older versions wrote.

Review 3, the owner's corrections (2026-12-18), still going: each group's printed pages move out of `day.toml`
into `output-pages.csv` ("i want day.toml to be a readable file, not a bloated file"), and `pages.csv` becomes
`input-pages.csv`. That settles Q8. The files' SHA-256 move out of `summary.toml` into `checksum.toml` (Q10).
`order-contents.toml` becomes `order-contents.csv`, with the owner's columns `id,name,variant,quantity,sku`
(`id` named `content_id`, as in `input-pages.csv`), and no counter of the next free ID (Q11).

The walk after review 3 (2026-12-18) fixed: the owner's answers stored as the app holds them (`given` by
field, `chosen` by problem), so a disabled profile's courier and tracking ID survive a reread; the read's
problems as the app reports them, one name each; each finding in one place (no `verifier` copy of V3 and
V4, no stored changed-input warning, no order and shop copied into `problems.toml`); `summary.toml`'s seal
gone, `checksum.toml` holding its SHA-256; the reads of the panel, a summary and Search. Q12 and Q13 are new.
The second walk fixed: a disabled profile kept as the choice, not its values; a 3.2 copy left out by the
already-saved guard written with no answer; a content with no item lines; empty lists left out of the files;
the `verifier`'s copies; and [what the draft changes in the design in force](#what-it-changes-in-the-design-in-force).
Q14 is new. The third and last walk fixed: one rule for a given value and a choice the read no longer needs;
`saved_earlier` stored for this date only; a repeat naming the copy kept, as 3.2 does; the decisions the draft
changes, all named. It raised Q15 and Q16, and widened Q14.

## The files

Split by who writes them: what came in and what the owner did in `day.toml` and `output-pages.csv`; what a
read worked out in the other four. A reread rewrites only those four, and `checksum.toml`, which every change
but a mark writes last.

- `day.toml`: what went in and what the owner did: the inputs, the rules as used, the batches and their
  group PDFs, the prints, the findings a batch was saved anyway with, the owner's answers. A reread reads it
  and writes nothing to it.
- `output-pages.csv`: where each page was printed, one row for every page of every group PDF, written by a
  save or an amend. A reread reads it and writes nothing to it. An order's page in its group PDF is its
  part 1's `output_page` there; Search and the reminders' lines read it there, never counting rows. It holds
  no Order ID: a reread may correct a printed page's Order ID in `input-pages.csv`, and a copy here would
  keep the old one.
- `input-pages.csv`: the read, one row for every page of every input; a page is never skipped. A gap, or pages
  missing at an input's end, is invalid data. Where a page was printed is not in it: that is
  `output-pages.csv`'s.
- `problems.toml`: what went wrong in the read, by input and page. The owner's answers are in `day.toml`, by
  page.
- `order-contents.csv`: what the orders are packed with, a row for each item of each order content; the
  values of today's `order-contents.toml` 1.1 ([files](../software-design/data/files.md)), as CSV.
- `summary.toml`: the counts every summary shows, by shop, never by account; small, so many dates read fast.
  Nothing in it is not worked out from the other files: a copy kept for speed.
- `checksum.toml`: the SHA-256 of each file but `day.toml`, as the app last wrote it, so a file changed
  outside the app is named when the date opens ([D-APP-68](../software-design/decisions/date-files.md)). It
  is the switch of every change but a mark ([Who writes what](#who-writes-what)).
- One word for an input PDF in every file: `pdf_id` (the owner's column name, 2026-12-17), so `PdfID` and
  `pdf_summaries`; `input_pdfs` where the whole input is meant.
- `day.toml` ends with its seal, `# sha256: <hex>` of the text before it, so a mark writes it alone;
  `checksum.toml` holds every other file's.
- A list with nothing in it is left out of the file, and an absent key reads as empty: no `given = []` on
  every input.
- Stored twice, checked by the verifier: the counts (`summary.toml`, counted again from `input-pages.csv`,
  `output-pages.csv`, `order-contents.csv` and `day.toml`).
- `config.toml` takes the snapshot's names (the owner's choice, 2026-12-17): `label_sort_rules` → `sort_rules`,
  `label_groups` → `groups`, `label_order` → `order_by`. Keys renamed are a new X: `config.toml` 2.0, migrated
  with the dates.
- From 3.2, the migration reads the stored inputs again, on the dev PC (the owner's words: "i can migrate it
  with dev pc"). Every date of the owner's data keeps its inputs today; one without migrates from its 3.2 files alone (Q9).

The other shape, not picked: `input-pages.csv` keeps the batch, group and output page of each row, and a reread
copies them from the rows it replaces. It needs one file fewer, but leaves the printed places in the file a
reread rewrites. Review 2 kept each group's pages in `day.toml`; the owner moved them out (2026-12-18): "i want
day.toml to be a readable file, not a bloated file".

## A reread

Read labels again, for a batch or a date, with today's `parser.toml`:

- **What was printed stays** (Q1): where each page was printed is in `output-pages.csv`, which a reread never
  writes, so no group PDF changes and a reread writes no PDF. A printed page always keeps its order and its
  part: where the read would give it none (`not_a_label`, `packing_list`, `other_order`, no Order ID) or
  split its copy otherwise, its row stays the saved one, listed as `kept_as_saved`. A copy the read now puts
  in another group, or leaves out where it was written, or writes where it was left out, is listed:
  `placed_otherwise`, with the group the read chose. A new place inside its own group is not listed: one changed ship-by date would move every copy
  after it.
- **Every answer stays**: an answer is in `day.toml`, by input and page, and goes with the copy that holds its
  page, whichever part that page now is. A value given (`given`, by field) always wins over what the read now
  finds, and Q13 lists it where they differ. A choice (`chosen`) applies only while the read still raises its
  problem on that page; where that changes a printed copy, `kept_as_saved` lists it.
- **A disabled label profile used for this batch** (Q15, drawn as recommended): kept as that choice
  (`use_profile`), not as the values it gave, on each question **Try disabled** is on. Each read applies the
  profile as `parser.toml` has it then, so a fixed profile corrects them; one `parser.toml` no longer has
  gives nothing, and the page is listed `kept_as_saved`.
- A copy an answer left out (`no_order_id` skipped, `keep_earlier`, `leave_out`) whose problem the read no
  longer raises stays left out, and is listed `placed_otherwise` with the group the read would choose: it is
  in no group PDF, to print by hand.
- **An amend asks again** ([D-APP-59](../software-design/decisions/app.md)): it writes its batch's answers
  anew; a reread keeps them.
- **What the rules do not know keeps the saved value** ([D-APP-53](../software-design/decisions/date-files.md)):
  a page whose logo or tag no courier names keeps its saved courier; a shop no account lists keeps its saved
  shop.
- **A new problem that needs an answer `day.toml` lacks** (Q2): the page's row stays the saved one, its content
  ID kept, and `kept_as_saved` names the problem in `why`. The Day screen lists it. A problem the owner left
  by **Ignore and continue** has no answer either: while the read still raises it, it is listed so; once a
  fixed `parser.toml` no longer raises it, the row takes the read's values.
- **A missing input stops it** (Q3), named, with nothing written; so does one whose page count differs from
  `day.toml`'s: the file matched is not the one saved. A group PDF deleted by Cleanup is not needed and not
  looked for, as now. A date whose inputs Cleanup deleted can still be viewed, but not read again.
- **Otherwise it never stops** (Q3): every finding is recorded and the Day screen lists it. What the verifier
  finds on no page (V2, an input file; V5, a group PDF whose pages differ from its rows in `output-pages.csv`,
  left as it is) is in `problems.toml`'s `verifier`, by batch. What the read's own checks (V3, V4) find is on
  its pages only: a printed copy now split otherwise as `kept_as_saved`; an Order ID now in two written copies, of one batch or two, as `order_id_twice`, on both copies, but for a copy saved again
  over the other by the owner's `save_again`. Between copies already written a reread never raises
  `saved_earlier`: that guard is a new save's; a copy left out as `saved_earlier` is checked again.
- **An input whose bytes are not its SHA-256 is read as it is, with a warning** (Q5), as
  [D-APP-68](../software-design/decisions/date-files.md) says. The warning is worked out when the date opens,
  as now, not stored: put the first file back and it is gone.
- **It switches by `checksum.toml`**: written last, renamed first; before it the date is as it was, after it the
  reread is saved ([Who writes what](#who-writes-what)).

A page is found by its input and page, never by its Order ID. Within a date's files the input is its `pdf_id`.

## Who reads what

| Reader | Reads |
|---|---|
| The panel, a date at a time | `summary.toml` (its orders); `day.toml` (its inputs' file names) and the folder's listing, for *All PDFs deleted* ([D-APP-55](../software-design/decisions/date-files.md)), as the panel reads `day.toml` today |
| Day screen | `day.toml` (with the findings saved anyway and the answers), `summary.toml`, `problems.toml`, `order-contents.csv`; `checksum.toml` when it opens, each file checked against it; `input-pages.csv` and `output-pages.csv` whole, for that check, then for the problems' orders and shops, **Left out**, the reminders' lines (v0.11) and a group PDF made again |
| A summary of a batch or a date, of all accounts or one | `day.toml`, `summary.toml`, `order-contents.csv`, `problems.toml`; `input-pages.csv` for *files hold the same orders* |
| Stats | `summary.toml`; `order-contents.csv` after the other parts show, for the order contents |
| Search | Only what its filter needs: `summary.toml` first when it can pass a date over (its shops, couriers, items, ship-by dates); `input-pages.csv`; `order-contents.csv` for an item filter. On every date with a matching row, its `output-pages.csv` (whether the copy was written, and its group and page: a repeat or a left-out copy is a row too), and `day.toml` and `order-contents.csv` for the orders found |
| Save, amend | `day.toml` (the batches), `output-pages.csv` (the pages written), `input-pages.csv` (their Order IDs, the already-saved guard), `order-contents.csv` (its content IDs) |
| Saved earlier, the 7 dates before | `input-pages.csv`, `output-pages.csv` (the pages written) |
| Reread | `day.toml` (inputs, rules as used, answers), `output-pages.csv` (the pages written), `input-pages.csv` (a row kept as saved, a saved courier or shop), `order-contents.csv` (its content IDs), the stored inputs |

## Who writes what

A change writes only the files it changes ([save](../software-design/data/save.md) writes the three whole for
every change today). `operation.toml` still holds each file the change writes, whole, so that it alone can carry
the change out ([D-APP-56](../software-design/decisions/date-files.md)); `replaced\` keeps only the files it
replaces.

**Each change has one switch file**: written last in the working folder, then renamed over the date's before
anything else moves in. The change is saved exactly when the working copy is gone and `replaced\` holds the
date's; `operation.toml` names it, and `began_from` holds the seal of the date's `day.toml` and the SHA-256
of its `checksum.toml`. A date without the file keeps an empty one in `replaced\`, as `save.md` does for
`day.toml`.

| Change | Writes | Switch |
|---|---|---|
| Save, amend, undo | `day.toml`, `output-pages.csv`, `input-pages.csv`, `problems.toml`, `order-contents.csv`, `summary.toml`, `checksum.toml`; the PDFs it makes or takes away | `checksum.toml` |
| A mark: *Sent*, the printed tick | `day.toml` | `day.toml` |
| A missing output made again | the PDF | the PDF |
| A fix by Check data | the files whose data it fixes; `checksum.toml` when it writes a file other than `day.toml` | `checksum.toml` if it writes one, else `day.toml` |
| Reread | `input-pages.csv`, `problems.toml`, `order-contents.csv` that come out different, `summary.toml` and `checksum.toml`; no PDF, never `output-pages.csv` | `checksum.toml` |
| Migration | every file | `checksum.toml` |

## Filled in: a normal date

Made-up values. 2026-10-07: batch 1, one input of 3 pages (two orders and a packing list), both groups printed;
batch 2, one input of 2 pages (one order, its slip on the next page, its tracking ID typed by the owner).

`day.toml`

```toml
schema = "4.0"
date = 2026-10-07

[input_pdfs.1]
file_name = "Shopee pagi.pdf"
size = 812345
sha256 = "61459e8a8203c5b1…"     # 64 hex digits
page_count = 3
create_time = 2026-10-07T08:02:11+07:00
modify_time = 2026-10-07T08:02:11+07:00

[input_pdfs.2]
file_name = "Shopee siang.pdf"
size = 402311
sha256 = "9c0d77e1b4a2f830…"
page_count = 2
create_time = 2026-10-07T12:40:03+07:00
modify_time = 2026-10-07T12:40:03+07:00
given = [
  { page = 1, field = "tracking_id", value = "JY0000005678" },
]

[sort_rules.1]
name = "default"
order_by = ["ship_by asc", "name asc"]
groups = [
  { code = "A", name = "Sepatu", filter = 'name contains "sepatu"' },
  { code = "Z", name = "Lainnya" },
]

[print_batches.1]
create_time = 2026-10-07T08:05:40+07:00
modify_time = 2026-10-07T08:05:40+07:00
input_pdfs = [1]
sort_rule_id = 1
group_pdfs = [
  { code = "A", file_name = "1-A Sepatu x1.pdf", press_print_time = 2026-10-07T08:06:02+07:00, is_printed = true },
  { code = "Z", file_name = "1-Z Lainnya x1.pdf", press_print_time = 2026-10-07T08:06:30+07:00, is_printed = true },
]

[print_batches.2]
create_time = 2026-10-07T12:41:15+07:00
modify_time = 2026-10-07T12:41:15+07:00
input_pdfs = [2]
sort_rule_id = 1
group_pdfs = [
  { code = "A", file_name = "2-A Sepatu x1.pdf", is_printed = false },
]
# sha256: 0a1b2c…
```

`output-pages.csv`

```
batch_id,group_code,output_page,pdf_id,page,schema:1.0
1,A,1,1,1,
1,Z,1,1,2,
2,A,1,2,1,
2,A,2,2,2,
```

`input-pages.csv` (the order columns after `tracking_id` shortened here)

```
pdf_id,page,shop,order_id,part,courier_code,tracking_id,content_id,ship_by_date,…,schema:1.0
1,1,Toko Alfa,580000000000000001,1,jnt-express,JY0000001234,1,2026-10-08,…,
1,2,Toko Alfa,580000000000000002,1,spx,SPXID00000000001,2,2026-10-08,…,
1,3,,,,,,,,…,
2,1,Toko Beta,580000000000000003,1,jnt-express,JY0000005678,1,2026-10-09,…,
2,2,,580000000000000003,2,,,,,…,
```

`order-contents.csv`

```
content_id,name,variant,quantity,sku,schema:1.0
1,Sepatu Lari,42,1,,
2,"Kaos Polos, Hitam",L,2,KP-HT-L,
2,Kaus Kaki,,3,,
```

`problems.toml`

```toml
schema = "1.0"

[[page]]
pdf_id = 1
page = 3
problems = [{ type = "packing_list" }]

[[page]]
pdf_id = 2
page = 1
problems = [{ type = "slip_next_page" }, { type = "no_tracking_id" }]   # given in day.toml: input 2, page 1
```

`summary.toml` (batch 2 only)

```toml
schema = "1.0"

[pdf_summaries.2]
order_count = 1
shops = ["Toko Beta"]
problems = [{ type = "slip_next_page", page_count = 1 }, { type = "no_tracking_id", page_count = 1 }]

[[batch_summaries.2.shops]]
shop = "Toko Beta"
order_count = 1
earliest_ship_by_date = 2026-10-09
latest_ship_by_date = 2026-10-09
couriers = [{ courier_code = "jnt-express", order_count = 1 }]
picking_list = [{ name = "Sepatu Lari", variant = "42", quantity = 1 }]
groups = [{ code = "A", order_count = 1, order_contents = [{ content_id = 1, order_count = 1, first_output_page = 1 }] }]
```

`checksum.toml`

```toml
schema = "1.0"

[sha256]
"output-pages.csv" = "3b9d…"
"input-pages.csv" = "c4e1…"
"problems.toml" = "77ab…"
"order-contents.csv" = "e019…"
"summary.toml" = "8f20…"
```

## Filled in: the worst cases

**A reread corrects an Order ID.** `parser.toml` is fixed and 2026-10-07 is read again. The row of input 1, page 1 before and after:

```
1,1,Toko Alfa,580000000000000001,1,jnt-express,JY0000001234,1,2026-10-08,…,
1,1,Toko Alfa,580000000000000091,1,jnt-express,JY0000001234,1,2026-10-08,…,
```

Only the Order ID changes. `output-pages.csv` still prints input 1, page 1 on page 1 of group A
(`1,A,1,1,1`), and Search finds the new Order ID there. The answer of input 2, page 1 is applied again.

**The read now places a copy otherwise** (Q1). Fixed, the read finds "sepatu" on input 1, page 2, which group A
takes. `output-pages.csv` still prints it in group Z (`1,Z,1,1,2`); the row takes the new item lines, and is
listed:

```toml
[[page]]
pdf_id = 1
page = 2
problems = [{ type = "placed_otherwise", group_code = "A" }]
```

**The read now needs an answer** (Q2). Fixed, the read finds no Order ID on input 2, page 1, and `day.toml` has
no answer for it there. The row stays the saved one, word for word, and is listed:

```toml
[[page]]
pdf_id = 2
page = 1
problems = [{ type = "slip_next_page" }, { type = "kept_as_saved", why = "no_order_id" }]
```

**A printed page the read no longer takes for a label.** Fixed, the read takes input 1, page 2 for
`not_a_label`. Group Z still prints it, so it keeps its saved row, its Order ID with it: the already-saved
guard and Search still find the order. Listed as `{ type = "kept_as_saved", why = "not_a_label" }`.

**A typed value the read now finds otherwise.** Fixed, the read finds JY0000005679 on input 2, page 1. The
answer wins: `input-pages.csv` keeps JY0000005678.

**A reread stopped halfway.** The PC went off after the switch, with `input-pages.csv` moved in and the rest not yet:

```
packing-data\
  2026-10-07\
    checksum.toml         new: names the new input-pages.csv, problems.toml, summary.toml
    input-pages.csv       new
    problems.toml         old
    summary.toml          old
    order-contents.csv    old (unchanged by this reread, so not written)
    day.toml              untouched
    output-pages.csv      untouched
  working\2026-10-07\
    operation.toml        operation = "read_again", switch = "checksum.toml", began_from: day.toml's seal
                          and checksum.toml's SHA-256, input-pages.csv, problems.toml, summary.toml,
                          checksum.toml whole
    progress.txt          started, operation_written, records_written, records_kept, switched
    problems.toml         new, waiting to move in
    summary.toml          new, waiting to move in
    replaced\
      checksum.toml, input-pages.csv, problems.toml, summary.toml   the date's, as they were
```

At the next start the owner is asked: **Resume** moves `problems.toml` and `summary.toml` in (from the
working folder or `operation.toml`, whichever has the SHA-256 `checksum.toml` names) and deletes the working
folder; **Discard** puts `replaced\` back, `checksum.toml` last. Stopped before `switched`, the date folder is untouched: **Resume**
reads again, **Discard** deletes the working folder.

## `day.toml`

```
day.toml {
  schema: String                          // "4.0"
  date: Date                              // equals the folder's name
  input_pdfs: Map<PdfID, InputPdf>
  sort_rules: Map<RuleID, SortRule>       // each plan a live batch used, as it was
  print_batches: Map<BatchID, PrintBatch> // the live batches
}

InputPdf {
  file_name: String               // the name it had when it was chosen
  size: u64
  sha256: Sha256                  // stored as {batch} Input {pdf} {first 12}.pdf
  page_count: u16                 // input-pages.csv has a row for each
  create_time: Datetime           // of the chosen file, as 3.2 keeps it; no screen shows it
  modify_time: Datetime
  given: List<Given>              // the values the owner gave its pages
  chosen: List<Chosen>            // the owner's choices for its pages' problems
}

Given {                           // written by a save or an amend; a reread only reads it
  page: u16                       // the label page; it goes with the copy that holds this page
  field: GivenField               // order_id | tracking_id | courier
  value: String                   // the Order ID or tracking ID typed, or the CourierCode picked
}

Chosen {                          // written by a save or an amend; a reread only reads it
  page: u16                       // the copy's part 1
  type: ProblemType               // no_order_id, changed_copies, saved_earlier, or one Try disabled is on:
                                  // unknown_logo, unknown_courier, courier_conflict, no_tracking_id
  choice: Choice                  // skip (no_order_id: the copy left out); keep or leave_out
                                  // (changed_copies); keep_earlier (left out) or save_again
                                  // (saved_earlier); use_profile (the four Try disabled is on; Q15)
  profile: Option<[CourierCode, String]>  // use_profile: the label profile, by its courier and name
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
  create_time: Datetime           // first save
  modify_time: Datetime           // newest save (an amend); a reread leaves it
  input_pdfs: List<PdfID>         // reading order; an input is of one batch
  sort_rule_id: RuleID
  saved_anyway: List<VerifierFinding>   // the findings the owner saved it anyway with; empty: none
  group_pdfs: List<GroupPdf>      // one per group of its rule with a row in output-pages.csv, in the rule's
                                  // order
}

GroupPdf {                        // its pages are its rows in output-pages.csv
  code: String                    // GroupRule.code
  file_name: Path                 // written by the save: {batch}-{code} {name} x{count}.pdf, or a name given
                                  // for this batch; a reread never changes it, though it may count otherwise
  press_print_time: Option<Datetime>  // when Print last opened its preview (Sent)
  is_printed: bool                // the owner's tick
}
```

## `output-pages.csv`

Where each page was printed: a row for every page of every group PDF, in print order (by batch, its groups in
`day.toml`'s order, then `output_page`). Written by a save or an amend, never by a reread. The field names are
the headers; the last column's header is `schema:1.0` and its cells are empty, as in `input-pages.csv`.

- An input page is on one output page at most: the app makes no reprints
  ([D-APP-69](../software-design/decisions/app-features.md#d-app-69--no-reprints)).
- A group's rows run from `output_page` 1 with no gap; each group with rows has its `GroupPdf` in `day.toml`, and
  each `GroupPdf` has rows (V5).
- A two-page order takes two rows in a row, part 1 first, as `input-pages.csv` parts them.

```
OutputPage {
  batch_id: BatchID
  group_code: String              // GroupPdf.code of that batch in day.toml
  output_page: u16                // its page in the group PDF, from 1
  pdf_id: PdfID                   // the input page printed there: an input of that batch
  page: u16
}
```

## `input-pages.csv`

Rows sorted by input and page. The field names are the headers; an absent value is an empty cell. The last
column's header is `schema:1.0` and its cells are empty; a new column goes before it.

- Every row says its input, page, order and part. The order's data (shop, courier, tracking ID, content, …) is
  on part 1 only, said once.
- Every column is the read's, the owner's answers applied, but for a printed page kept as saved; after the
  migration, the values 3.2 saved, until the date is read again. Its batch is its input's; whether and where
  it is written is in `output-pages.csv`. Its problems are in `problems.toml`, at the same input and page.
- A page in no copy has no order and no part; its problem says why (`packing_list`, `not_a_label`,
  `other_order`). A copy left out (`repeat`, `saved_earlier`, a skipped `no_order_id`) says why in the problems
  of its part 1; a `repeat` names the copy kept, by its input and part 1 page, as 3.2 does.

```
InputPage {
  pdf_id: PdfID
  page: u16                       // 1 to the input's page_count
  shop: String                    // part 1: the shop found, else the sender as read; empty: no sender
  order_id: String                // the copy's order; empty: a page in no copy, or no Order ID read or typed
  part: Option<u8>                // the page's place in its copy, 1, 2, …; none: a page in no copy
  courier_code: Option<CourierCode>   // part 1; none: no clue named one
  tracking_id: String             // part 1; an instant label's pickup code when it prints none (D-LABEL-24)
  content_id: Option<OrderContentID>  // part 1; none: no item lines, for no packing slip (its problem says
                                      // so) or a slip whose lines were not read (0 today)
  total_quantity: Option<u16>     // part 1; the printed Qty Total, none on the Shopee-style slip
  ship_by_date: Option<Date>      // part 1
  weight_grams: Option<u32>       // part 1
  province: String                // part 1; empty: not printed or not read
  city: String                    // part 1
  district: String                // part 1
}
```

## `problems.toml`

```
problems.toml {
  schema: String                                // "1.0"
  page: List<PageProblems>        // [[page]], sorted by input and page; a page with no problem is not in it
  verifier: Map<BatchID, List<FileFinding>>     // what the verifier found on no page in this read (V2, V5),
                                  // by batch; V3 and V4 are on their pages. The findings a batch was saved
                                  // anyway with are the owner's, in day.toml (saved_anyway)
}

PageProblems {                    // a page and its problems; its order and shop are its copy's part 1 row
  pdf_id: PdfID                   // in input-pages.csv
  page: u16
  problems: List<Problem>
}

Problem {                         // its answer, if any, is in day.toml at the same input and page
  type: ProblemType
  logos: List<CourierCode>        // courier_conflict: the couriers the logos name, two when they disagree
  forms: List<CourierCode>        //   and those whose tracking ID form fits
  printed_quantity: Option<u16>   // qty_total_differs: the Qty Total printed
  counted_quantity: Option<u16>   //   and the item lines' sum
  batch_id: Option<BatchID>       // saved_earlier: the batch that has the order; order_id_twice: the other copy's batch
  kept: Option<[PdfID, u16]>      // repeat: the copy kept, by its input and part 1 page (3.2's pdf, page_start)
  group_code: Option<String>      // placed_otherwise: the group the read chose; none: left out
  why: Option<KeptWhy>            // kept_as_saved: the problem the read now raises (one with no answer, or
                                  // one that would take a printed page's order), or split_otherwise
}

KeptWhy = a ProblemType | split_otherwise   // split_otherwise: the read parts the printed copy otherwise
```

A copy's problem sits on its part 1; a page's own (a page in no copy, `unknown_page`) on that page.

| `type` | What it is | Its answer in `day.toml` |
|---|---|---|
| `unknown_logo` | a problem: a logo `parser.toml` does not know | none when answered in Parse rules; for this batch only, `chosen` use_profile (a disabled profile) |
| `no_order_id` | a problem | `given` order_id, or `chosen` skip: the copy left out |
| `unknown_courier` | a problem: no clue names a courier | `given` courier, or `chosen` use_profile (a disabled profile) |
| `courier_conflict` | a problem: the clues name different couriers (`logos`, `forms`) | `given` courier, or `chosen` use_profile |
| `no_tracking_id` | a problem | `given` tracking_id, or `chosen` use_profile; none: saved without one |
| `changed_copies` | a problem: an order whose copies differ | `chosen` keep or leave_out, for each copy |
| `saved_earlier` | left out: saved in another batch of this date (the 7 dates before are checked, never stored) | `chosen` keep_earlier (left out) or save_again |
| `repeat` | left out: the same label as a copy written in the batch | none |
| `packing_list`, `not_a_label`, `other_order` | left out: a page in no copy | none |
| `reason_not_kept` | left out: a page in no copy of a date migrated without its inputs (Q9) | none |
| `unknown_page`, `no_packing_slip`, `slip_next_page`, `qty_total_differs`, `no_area`, `no_ship_by` | a warning; `unknown_page` is a page kept with an order that shows no label and no items | none |
| `placed_otherwise`, `kept_as_saved`, `order_id_twice` | a reread's, listed on the Day screen | none |

Worked out when shown, not stored: *files hold the same orders* (from `input-pages.csv`), *from a shop with
no account* (the shop against `config.toml`'s accounts) and *values given by hand* (from `given`). The app's
own names follow these at the build: `courier_unknown`, `courier_doubt`, `differs`, `no_slip`, `split`,
`total_differs`, `repeats` and `saved_in` become `unknown_courier`, `courier_conflict`, `changed_copies`,
`no_packing_slip`, `slip_next_page`, `qty_total_differs`, `repeat` and `saved_earlier`.

## `order-contents.csv`

What the orders are packed with: a row for each item of each order content, a content's rows together, sorted
by `content_id`, then name, variant and quantity, as 1.1 sorts them. Two orders with the same items share one
content ([D-LABEL-15](../software-design/decisions/label.md)); a reread or an amend keeps the ID its earlier
save gave each same content. The field names are the headers; the last column's header is `schema:1.0` and its
cells are empty, as in `input-pages.csv`. A name or variant holding a comma or a quote is quoted, as CSV quotes
it. Every content an `input-pages.csv` row names has rows here, and every content here is named by one: an
undo takes out the contents only its batch named.

A new content takes the highest `content_id` in the file + 1, read from the date's `order-contents.csv` as the
change began; there is no counter (Q11). An ID an undo freed may so be given again; nothing still names it.

```
OrderContentItem {
  content_id: OrderContentID      // the owner's column `id`
  name: String
  variant: String                 // empty for `Default` or none
  quantity: u16
  sku: Option<String>             // the Seller SKU on the slip; empty: the slip prints none
}
```

## `summary.toml`

A summary of all accounts adds the shops up; one account's adds its shops, found in `config.toml` when shown.
Units are the picks summed. It has no seal: `checksum.toml` holds its SHA-256, checked when a date opens; the
panel and Stats read it as it is, and one that does not read is damage. Every value in it is counted from
`input-pages.csv`, `output-pages.csv`, `problems.toml`, `order-contents.csv` and `day.toml` (which input is of
which batch): a copy kept so that many dates read fast, rebuilt from them.

```
summary.toml {
  schema: String                  // "1.0"
  pdf_summaries: Map<PdfID, PdfSummary>
  batch_summaries: Map<BatchID, BatchSummary>
}

PdfSummary {                      // an input, shared by the shops of its orders
  order_count: u16                // its copies written
  shops: List<String>             // the shops of its orders, each once, sorted
  left_out: List<PageCount>       // every page not written, by why: the ledger's brackets on the Day screen
  problems: List<PageCount>       // the pages that carry each problem: the warnings count. Not left_out again:
                                  // a copy's problem sits on its part 1 only, so its pages count otherwise
}

PageCount { type: ProblemType, page_count: u16 }

BatchSummary { shops: List<ShopSummary> }

ShopSummary {
  shop: String                    // as input-pages.csv holds it; empty: no sender
  order_count: u16
  earliest_ship_by_date: Option<Date>
  latest_ship_by_date: Option<Date>
  couriers: List<CourierCount>    // most orders first
  picking_list: List<ItemPick>    // its units per item
  groups: List<GroupSummary>      // its orders in each group that has any
  left_out: List<PageCount>       // its pages not written, by why, for one account's summary (V6); shop "":
                                  // also the pages in no copy
}

CourierCount { courier_code: Option<CourierCode>, order_count: u16 }   // none: Unknown

GroupSummary {
  code: String                    // GroupPdf.code
  order_count: u16
  order_contents: List<OrderContentSummary>   // each content once, by first_output_page
}

OrderContentSummary {
  content_id: OrderContentID
  order_count: u16
  first_output_page: u16          // where it first prints in the group PDF: every shop's contents sort by it
}
```

## `checksum.toml`

The SHA-256 of each of the date's files but `day.toml`, as the app last wrote it (Q10). When a date opens,
each file is checked against it: one that differs is named on the Day screen as changed outside the app, and
used as it is ([D-APP-68](../software-design/decisions/date-files.md)). `day.toml` keeps its own seal, so a
mark writes it alone. Every other change writes `checksum.toml` last, as its switch: it names the files of
the change, so **Resume** knows each new one. A reread copies the SHA-256 of `output-pages.csv`, which it does
not write.

```
checksum.toml {
  schema: String                  // "1.0"
  sha256: Map<Path, Sha256>       // by file name: output-pages.csv, input-pages.csv, problems.toml,
                                  // order-contents.csv, summary.toml
}
```

## The types the files share

```
ItemPick {                        // as in order-contents.csv
  name: String
  variant: String                 // empty for `Default` or none
  quantity: u16
  sku: Option<String>             // the Seller SKU on the slip
}

VerifierFinding {                 // day.toml's saved_anyway: a finding, error or warning, as the owner saved
                                  // past it, kept as it was then; its message is made from it
  check: VerifierCheck
  severity: Severity
  kind: FindingKind
  pdf_id: Option<PdfID>
  page_start: Option<u16>
  page_end: Option<u16>
  order_id: Option<String>        // as it was when found
  shop: Option<String>            // the order's shop, when it names an order
  places: List<OutputPlace>       // where it is printed, each place: "written 2 times: 2-B page 4, 2-Z page 9"
}

Severity    = error | warning
FindingKind = missing (1:0) | doubled (1:N) | no_input | split_over_files | other_order_of_pages | changed_input
            | order_id_twice
OutputPlace { group_code: String, output_page: u16 }

VerifierCheck = input_file (V2) | ledger (V3) | order_ids (V4) | group_pdf (V5)

FileFinding {                     // problems.toml: a VerifierFinding of V2 or V5 cut to its place, nothing
                                  // copied; a reread works it out again
  check: VerifierCheck            // input_file (V2) or group_pdf (V5)
  kind: FindingKind
  pdf_id: Option<PdfID>           // V2: the input
  group_code: Option<String>      // V5: the group PDF, of the batch it is listed under
}

PdfID          = u8               // an input of the date; an amend may number it again
BatchID        = u8               // 1, 2, 3, … within the date
RuleID         = u8
OrderContentID = u16
CourierCode    = String           // the courier's ID, Courier.code of parser.toml (D-UI-48)
Sha256         = String           // 64 hex digits, lower case
Path           = String           // a file name in the date folder
Date           = 2026-10-07       // YYYY-MM-DD
Datetime       = 2026-10-07T14:26:00+07:00
```

## What it changes in the design in force

Each goes into `decisions/` and the design docs with the owner's yes, as a new record naming the one it changes:

- [I7 and I8](../software-design/workflow/README.md): the switch is `checksum.toml` (`day.toml` for a mark),
  not the working `day.toml` alone, and the date has seven files, not three.
- [D-APP-61](../software-design/decisions/date-files.md): an Order ID put right that another order of the
  date holds is no longer refused; the reread goes on and lists `order_id_twice` (Q3).
- [05-after-save](../software-design/workflow/05-after-save.md), step 21 *Read labels again*, and
  [outcomes](../software-design/workflow/outcomes.md): a finding no longer stops the reread; only a missing
  input, or one of another page count, does (Q3).
- [D-APP-59](../software-design/decisions/app.md): a value typed or picked for this batch is no longer gone
  after the batch: it stays in `day.toml` and applies to every reread; an amend still asks again.
- [D-APP-68](../software-design/decisions/date-files.md) point 1 and [save](../software-design/data/save.md):
  the hashes `day.toml` held move to `checksum.toml`; a changed input's warning is worked out as now.
- [D-APP-39](../software-design/decisions/app.md) and [D-APP-56](../software-design/decisions/date-files.md)
  point 3: a date is seven files, not three; `replaced\` keeps only the files a change replaces.
- [D-APP-55](../software-design/decisions/date-files.md) point 6 kept `summary_pdf_path`; the draft drops it
  (Q14).
- [D-APP-65](../software-design/decisions/app.md): **Use** on a disabled profile gave its values "as a value
  typed is"; the draft keeps the profile chosen instead (Q15).
- [I2](../software-design/workflow/README.md) and [D-UI-37](../software-design/decisions/ui-screens.md): an
  Order ID once in a batch holds for a save; a reread may now leave it twice, listed `order_id_twice` (Q3).

## Against today, and the migration

Today (3.2) a date is `day.toml`, `orders.csv` and `order-contents.toml`; `day.toml` holds the counts, the
warnings as sentences and the reprints older versions made. The migration (Q4) keeps every value saved or typed, and
takes from the inputs only what 3.2 never held. A later reread reads them all again, as it reads any date.

| 3.2 | 4.0 |
|---|---|
| `day.toml` `orders_csv_sha256`, `order_contents_sha256` | gone: `checksum.toml` holds every file's SHA-256 but `day.toml`'s |
| `LabelPdf` `filename`, `size`, `hash_sha256`, `create_time`, `modify_time`, `page_count` | kept: `InputPdf`, `filename` → `file_name`, `hash_sha256` → `sha256` |
| `LabelPdf` `order_count`, `shops` | `summary.toml`, counted |
| `LabelPdf` ship-by dates, `couriers` | gone: no screen reads them by input; `summary.toml` has them by shop and batch |
| `LabelPdf` and `LabelBatch` `warnings` (sentences), `LabelPdf` `errors` | worked out again by the migration's read into `problems.toml` (all empty in the owner's data) |
| `LabelBatch` `errors` (a batch saved anyway) | `saved_anyway`, the migration's verifier findings for that batch (none in the owner's data) |
| `label_sort_rules` | kept: `sort_rules`, its names as `config.toml` 2.0; a rule with no `label_order` (before v0.10, none in the owner's data) gets the legacy order written in, `["content_orders desc", "order_content asc"]`, here and in `config.toml` |
| `label_batches` `id`, times, `input_pdfs`, `sort_rule_id` | kept: `print_batches`, keyed by `id` |
| `result_groups`: `LabelGroup` `code`, `output_path`, `press_print_time`, `is_printed` | kept: `group_pdfs`, `output_path` → `file_name` |
| `orders.csv` `batch_id`, `group_code`, its row order, `page_start` to `page_end` | `output-pages.csv`, a row for each page |
| `LabelGroup` `order_contents`, the batch's `picking_list`, ship-by dates, `couriers`, `order_count` | `summary.toml`, counted |
| `left_out` `saved_earlier` | the copy's rows, in no group, with its problem. `chosen` keep_earlier only where the migration's read finds its label differs from the saved one, the case the owner was asked about; one printing the same was left out by the already-saved guard ([D-UI-37](../software-design/decisions/ui-screens.md)), with no answer |
| `left_out` `repeat`, `repeat_none_kept` | the copy's rows with `repeat`; for `repeat_none_kept`, `chosen` leave_out on each copy's `changed_copies` |
| `left_out_pages` | the pages' rows with their problem; a `no_order_id` run also `chosen` skip. A date migrated without its inputs (Q9) gives a page in no copy that `left_out_pages` does not name `reason_not_kept` (0 runs kept in the owner's data, and no date without its inputs) |
| `summary_pdf_path` | gone if the owner says so (Q14; empty since D-APP-55) |
| `reprints` | gone: read by nothing since [D-APP-69](../software-design/decisions/app-features.md#d-app-69--no-reprints) |
| `orders.csv` order columns | the part 1 row of `input-pages.csv`, every value kept as saved |
| an `orders.csv` value where the migration's read raises a problem that takes an answer (no Order ID, no tracking ID, a courier conflict) | also `given` in `day.toml`, with that value, unless Q12 says otherwise |
| pages in no copy, a copy's other parts, the problems, the area of a page 3.2 left empty | taken from the migration's read |
| `order-contents.toml` 1.1 `order_content` | `order-contents.csv`, a row for each item, every value kept |
| `order-contents.toml` `auto_increment` | gone: a new content takes the highest `content_id` + 1 (Q11) |

## Counts in the owner's data

Read 2026-12-18, counts only: 42 dates, 321 batches (1 to 15 a date), 522 inputs (1 shop each), 27,209
pages (at most 1,618 a date), 27,046 orders. Today's `day.toml` is 46 KB on a median date; `output-pages.csv` is
about 9 KB on a date of 650 pages.

- 1,371 of 1,399 groups (98%) are ticked printed: a reread almost always meets printed groups.
- 286 of 321 batches store only the groups with orders: 1,399 of the rules' 2,211.
- 137 orders (0.5%) take two pages; none takes more.
- 25 copies are left out as `saved_earlier`, by the guard or by the owner: 3.2 does not say which. Typed Order
  IDs, tracking IDs and chosen couriers are not recorded today, so not counted.
- 3,067 order contents, none with no items; 2,373 of 3,290 items have a comma or a quote in their name or
  variant, so a quoted cell in `order-contents.csv` is the usual case.
- 3 reprints, 5 orders in them, dropped by the migration. 11 batches amended. No batch saved anyway; no warnings or errors stored; no
  input in two batches; no Order ID twice on a date.

## The owner's answers

The owner's words (2026-12-18): "q1 no, q2 keep, q3 stop, q4 keep, q5 warn"; then, on Q3, a reread never
stops while its files are complete, and a missing one stops it. Q1, Q2, Q4 and Q5 are the recommendations the draft was drawn on.

- **Q1.** May a reread move an order to another group, or to another place in its group PDF? **No.**
  It stays where it was printed and is listed (`placed_otherwise`); no printed PDF changes. If yes, a group
  PDF it changes keeps its *Sent* and its printed tick (the owner's choice, 2026-12-18), and the reread
  writes `output-pages.csv`, which a reread otherwise never writes.
- **Q2.** A reread finds a new problem that needs an answer: **keep the page as saved, and list it**
  (`kept_as_saved`).
- **Q3.** A reread fails the verifier: **it never stops while its inputs are all there; a missing input stops
  it, with nothing written.** The owner's words (2026-12-18): "i think re-read should never stop, just that
  the problems should be recorded as always"; "if the files are complete of course, for missing ones, jsut
  stop". Every finding is recorded in `problems.toml` and listed. An input whose page count differs stops it
  too: "unless the file matching has problem and mistakenly read another pdf. then probably it should stop".
  A group PDF deleted by Cleanup does not count as missing: "group pdfs are meant to be cleanup".
- **Q4.** The migration: **keep the saved and hand-typed values**, and take only what is missing
  from the inputs. Its cost: 3.2 does not record which values were typed, so one becomes an answer only
  where the migration's read raises a problem; any other saved value lasts until the date is read again.
- **Q5.** A reread meets an input whose bytes are not its SHA-256 (a file replaced by hand). The owner's
  D-APP-68 says "dont enforce hash match, just warn". **Warn, as D-APP-68 says**, recorded with the other
  findings; by Q3 it stops the reread only when its page count differs.

- **Q9.** A date whose inputs were deleted ("input pdf cleanup is optional, but i would also want to delete
  them some day to save space"): **it migrates from its 3.2 files alone**, its saved values kept, its pages in
  no copy taken from `left_out_pages`, its problems left empty. The owner's words (2026-12-18): "schema
  migration is fine. re-read is not": it is never read again.
- **Q10.** The files' SHA-256 in `summary.toml`: the owner's words (2026-12-18), "i think i dont need sha256
  written for each file in summary.toml. it seems wasteful". Asked with Excel saving `input-pages.csv` and
  turning an Order ID into 5.8E+17, which only they show; the owner: "if kept then put it in another file.
  checksum.toml or similar". **Kept, in `checksum.toml`**, which also takes over the switch from
  `summary.toml`.
- **Q11.** The next content ID. Today `order-contents.toml` keeps `auto_increment`, so an ID is never given
  again: batch 2 alone has content 7, the owner undoes batch 2, and the next save gives its new content 8.
  Nothing in the date's files still names the old 7 once its batch is undone, and the summary PDF numbers
  contents its own way ([D-LABEL-19](../software-design/decisions/summaries.md)). The owner's words
  (2026-12-18): "no counter should work fine, as long as data is handled properly". **No counter: a new
  content takes the highest `content_id` in `order-contents.csv` + 1**, so after that undo it is 7 again.

## Waits for the owner

Q12, Q13 and Q15 shape the draft. Q6, Q14 and Q16 can wait until the build: a rule, fields dropped and a file
renamed, cheap in the same alpha. Q8 is settled by moving the pages out of `day.toml`, unless the owner says
otherwise.

- **Q6. The same file in two batches of one date.** In the morning the owner saves `labels.pdf` as batch 1.
  In the afternoon the same `labels.pdf` is chosen again, by mistake, for batch 3. Today the app refuses it
  (*Used in batch 1*). If it were let in, `input-pages.csv`, one row for each page of an input, would hold one row for
  a page two batches read. **Recommended: keep refusing it.**
- **Q8. A hand edit the app cannot see.** Asked when `day.toml` held each group's pages: someone takes a page
  out of group A by hand, `summary.toml` still says 40 orders where there are now 39, and nothing notices.
  The pages are now in `output-pages.csv`, whose SHA-256 `checksum.toml` holds, so that edit shows when the
  date opens, as one of the read's files does. **Settled: the batch save time Q8 recommended is not added.**
- **Q12. A saved value the migration cannot place** (the walk of 2026-12-18; it reopens Q4's cost). On a 3.2
  date an order has tracking ID JY000000123: typed by the owner, or read by an older parser that cut its last
  letter ([D-APP-52](../software-design/decisions/date-files.md)); 3.2 does not say which. Today's read finds
  no tracking ID on that page. Drawn now, as Q4 was answered: it becomes `given`, and wins over every later
  reread, even a fixed one that reads JY0000001234. The other way: no `given` from the migration; the page
  is `kept_as_saved` with its value, and a later read that finds a tracking ID there takes it, even where the
  owner had typed one. **Recommended: no `given` from the migration**: an old parser's slip never becomes
  permanent.
- **Q13. A given value the read finds otherwise.** The owner typed JY0000005678 on batch 1; a fixed
  `parser.toml` now reads JY0000005679 there. Drawn now: the typed value wins without a word, and only the
  newest batch can be amended, so a typing slip on batch 1 of 5 cannot be put right. **Recommended: list it
  on the Day screen (`given_differs`, with the value read), and let its Fix change the given value on any
  batch: a change that writes `day.toml` and reads that batch again, no PDF.** How the Fix looks can wait
  until the build.
- **Q14. Fields nothing reads.** `day.toml` keeps, for each input, its size and when the owner's file was made
  and last changed (`size`, `create_time`, `modify_time`), as 3.2 does; 3.2 also keeps `summary_pdf_path`,
  empty since D-APP-55 (the plan's open question). No screen shows them and no check reads them; the input
  itself is kept, by its SHA-256, under its first name. **Recommended: drop all four**, three lines less per
  input. The other way: keep the input's three, for the owner reading `day.toml` by hand.
- **Q15. A disabled profile used for one batch** ([D-APP-65](../software-design/decisions/app.md)). A J&T
  profile that is off reads the tracking IDs of five orders; the owner presses **Use**. Later the profile
  turns out to cut the last letter, and the owner fixes it in Parse rules and reads the date again. D-APP-65
  keeps the values "as a value typed is": the cut IDs stay, and count as typed by hand. Drawn now: the
  choice is kept (`chosen` use_profile, on every question **Try disabled** is on), so the reread applies the
  fixed profile. **Recommended: keep the choice, as drawn.**
- **Q16. One word for what a read finds.** `problems.toml` and `PdfSummary.problems` hold problems (a Fix),
  warnings, pages left out and a reread's findings; the app calls them all findings, and problems and
  warnings apart ([D-UI-49](../software-design/decisions/ui-screens.md)). **Recommended: `findings.toml` and
  `findings`**, "problem" kept for the kinds that take an answer.

Not asked now: a slip whose item lines were not read gets no content and no warning, as today (0 such
contents in the owner's data); a `no_items` warning is cheap to add later.

The reminders (v0.11, [D-APP-66](../software-design/decisions/reminders.md)) wait for the owner's own design:
"for reminders i need to think about how it will work first in details" (2026-12-18). How a reread meets a
reminder whose Order ID it corrects is settled with that design.
