# A date's files, reworked: the owner's draft

## In short

A date is six files instead of three.

- `day.toml`: what the owner did. Which input PDFs were read, the sort rule each batch used, the group PDFs,
  the printed ticks and *Sent*. No typed value.
- `pages.csv`: one row for each page of each input PDF. Which batch and group PDF it went to, at which page,
  and what its label says: Order ID, tracking ID, courier, shop, ship-by date, weight, area. A typed value is
  simply the value.
- `order-contents.csv`: the items of each order. Orders with the same items share one.
- `problems.toml`: what to take note of, page by page: problems, warnings, why a page was left out. The
  owner's typed answers are kept here, for reference only.
- `summary.toml`: the counts the panel, the summaries and Stats show, so they open fast. Rebuilt from the
  files above.
- `checksum.toml`: a fingerprint of `pages.csv`, `order-contents.csv` and `problems.toml`, so a file saved
  by Excel is named when the date opens.

**Check and Fix**, after `parser.toml` is put right:

- **Check** reads the date's input PDFs again and lists what now reads otherwise. It writes nothing.
- **Fix** writes the new values into the pages as they were saved. It never moves an order to another group
  PDF and never makes a PDF.
- A value the new read cannot find keeps the old one. A page that now reads as something else stays as saved,
  and is listed.
- Fix stops only when an input PDF is missing or has another page count, or when `pages.csv`,
  `order-contents.csv` or `problems.toml` is missing.

**What else changes**

- `pages.csv`, `order-contents.csv` or `problems.toml` deleted by hand: the date cannot be changed until it is
  back. Today **Read labels again** makes it again.
- The migration runs once, on the dev PC, and keeps every saved and typed value.

**Answered:** one label a page (Q18); the five answer choices gone (Q19). No question is open.

Everything below is for the reviewer and the builder.

---

# The reference

The owner's draft of a date's files for v0.11 ([R-APP-21](app.md), [Q-APP-31](../software-design/questions/app.md)).
Not the design and not built; the design in force is [files.md](../software-design/data/files.md). The owner's
form (2026-12-17): "inputs (PDF) + config snapshots (rules) ---> + parser --> output PDF, parse result
snapshots, summary". The goal: "to be able to reparse/fix batch or dates in case i got my parser.toml wrong";
and "each file has clear scope and no messy reads everywhere".

**Redrawn 2026-12-18 on the owner's own shape**, after the earlier draft let a reread split the pages into
orders again and needed `kept_as_saved`, `placed_otherwise`, `split_otherwise` and replayed answers to square
that with what was printed. The owner's words:

> day.toml: what i do. instructions to reproduce the whole thing (not journal, also excluding whatever manual
> input i entered) then check&fix can read this to reproduce, see whats different after i fix the parser, as
> if i never do manual input
> pages.csv: like orders.csv, like input-pages + output-pages
> order-contents.csv: order data, for deduplication and schema simplification
> summary.toml: a self contained summary
> problems.csv/toml: anything to take note of
> checksum.csv/toml: since you always say accidental excel editing is dangerous

and the rule it is drawn by: "a dumb program that is simple and predictable is better than a smart looking
program that confuses user or have many edge cases".

## The files

| File | Holds | Written by |
|---|---|---|
| `day.toml` | What the owner did: the inputs, the sort rules as used, the batches and their group PDFs, the printed ticks and *Sent*. Enough to make the date again from its inputs; no value typed and no choice made. | every change, last: its rename is the switch, as today; a Fix writes it back as it was |
| `pages.csv` | A row for every page of every input: where it was printed, and what it reads as, with the values the owner typed. | a save, an amend, an undo; a Fix only a printed row's values |
| `order-contents.csv` | The items of each order content; orders packed alike share one ([D-LABEL-15](../software-design/decisions/label.md)). | a save, an amend, an undo, a Fix |
| `problems.toml` | Everything to take note of, by page: problems, warnings, why a page was left out, the verifier's findings; with the owner's answers, for reference only. | a save, an amend, an undo, a Fix |
| `summary.toml` | Every count a summary shows, so the panel, Stats and a summary of many dates read it alone. Kept for speed: rebuilt from the other files by every change that writes them. | every change that writes the three files above, or finds it missing |
| `checksum.toml` | The SHA-256 of `pages.csv`, `order-contents.csv` and `problems.toml`, so one changed outside the app (Excel saving `pages.csv`) is named when the date opens ([D-APP-68](../software-design/decisions/date-files.md)). | every change that writes one of them, or finds it missing |

- `day.toml` keeps its seal, `# sha256: <hex>` of the text before it, as today, so a mark writes it alone.
- `problems` and `checksum` are TOML: a problem carries different values by its type, which CSV would hold in
  mostly empty columns.
- A CSV's field names are its headers; an absent value is an empty cell; a text with a comma or a quote is
  quoted. The last column's header is `schema:1.0`, its cells empty; a new column goes before it
  ([D-APP-35](../software-design/decisions/versions.md)).
- A list with nothing in it is left out of a file.
- `pages.csv`, `order-contents.csv` or `problems.toml` missing (deleted by hand) is named on the Day screen,
  and every change to the date is refused, Fix included: a Fix cannot make again where a page was printed.
  `summary.toml` or `checksum.toml` missing is a warning, as a file changed outside the app, and the next
  change that writes the other three writes it again.
- A file that does not read, a gap in `pages.csv`, a content a row names that `order-contents.csv` lacks, or a
  group PDF with no rows is damage, as [save](../software-design/data/save.md#when-a-date-opens) has it: the
  date stops with a plain message naming the file and line; it can be viewed, nothing is written to it.
- `config.toml` takes the snapshot's names (the owner's choice, 2026-12-17): `label_sort_rules` → `sort_rules`,
  `label_groups` → `groups`, `label_order` → `order_by`: `config.toml` 2.0, migrated with the dates.

## Check and Fix

How a saved date is read again, but for an amend of its newest batch: Check data's **Check** and **Fix**
([D-APP-52](../software-design/decisions/date-files.md)). **Read labels again** on the Day screen is gone: it
was offered only for a missing file.

1. **Make it again.** From `day.toml`, the stored inputs and today's `parser.toml`: each batch is read as a new
   batch reads it, with its sort rule as used, and nothing typed or chosen ("as if i never do manual
   input"). The 7 dates before are not looked at.
2. **Check: what differs.** The result against `pages.csv` and `order-contents.csv`, page by page: a value
   that reads otherwise (*Order ID: X → Y*, *Tracking ID: JY0000005678 → none*), a page that reads as another
   order or as none now. Nothing is written.
3. **Fix: the pages' values, never the printing.** Every row keeps its batch, group, output page and part:
   which pages make an order, which were left out, and every PDF stay as printed (Q1,
   [D-APP-53](../software-design/decisions/date-files.md)). A row of a copy, printed or left out, that the
   result reads as the same copy and part takes each value the result finds; a value it does not find keeps
   the saved one, a typed one too (Q2). A row that reads otherwise stays as saved, word for word, and so does
   one whose new Order ID another order of the date holds; a page in no copy stays as saved, with its problems
   ([D-APP-61](../software-design/decisions/date-files.md)). The rows' problems become the result's, with no
   answers; a problem of a missing value (`no_tracking_id`, `no_order_id`) is written only where the cell is
   still empty after the Fix. `order-contents.csv`, `summary.toml` and `checksum.toml`
   follow. `day.toml` is written back as it was, and no PDF is written.
4. **What stops it**: an input missing, or of a page count other than `day.toml`'s (Q3), or `pages.csv`,
   `order-contents.csv` or `problems.toml` missing: named, nothing written. A group PDF deleted by Cleanup is
   not needed. An input whose bytes are not its SHA-256 is read, and warned about when the date opens, as
   today (Q5).

An amend is not a Fix: it asks again, as a new batch does, and makes its batch's group PDFs again
([D-APP-59](../software-design/decisions/app.md)).

## Cases and outcomes

21 cases of a saved date, 5 outcomes, none new: saved, a **warning**, **left out**, **refused**, and the
**Resume** / **Discard** question the app already asks. A line on Check's list is a warning: it needs no
fix, and nothing is written. Damage is refused with its plain message, as today. One table a screen, as the
owner asked; 8 of the 21 are new or changed. Cases 1 and 4 to 6 are met wherever a date is opened: the Day
screen, New batch, Check data, the panel, Stats and the summaries.

**Day screen: a date opens** ([day](../software-design/ui/day.md)), 7 cases, 2 changed

| # | Case | Today | In the draft |
|---|---|---|---|
| 1 | A date file changed outside the app | a warning, used as it is | as today, by `checksum.toml` |
| 2 | `day.toml` whose seal does not hold | a warning, used as it is | as today |
| 3 | An input whose bytes are not its SHA-256 | a warning | as today |
| 4 | `summary.toml` or `checksum.toml` missing | — | a warning; any change writes it again, a mark too: a missing file differs |
| 5 | `pages.csv`, `order-contents.csv` or `problems.toml` missing | named; Read labels again makes it (D-APP-40) | refused, nothing written |
| 6 | A file that does not read, a gap in `pages.csv`, a content or group named in one file and missing in another | damage: refused | as today |
| 7 | A stored problem | a warning; a page in no copy left out; a verifier's finding an error | as today, stored as its parts |

**New batch, Day screen, Search: a change** ([new batch](../software-design/ui/new-batch.md),
[search](../software-design/ui/search.md)), 3 cases, 1 changed

| # | Case | Today | In the draft |
|---|---|---|---|
| 8 | Save, amend, undo | saved | as today |
| 9 | A mark: the printed tick, *Sent* | saved, the three files written | saved, `day.toml` alone |
| 10 | A missing output PDF made again by **Open** or **Print** | saved | as today |

**Check data: Check and Fix**
([check data](../software-design/ui/check-data.md)), 8 cases, 3 changed

| # | Case | Today | In the draft |
|---|---|---|---|
| 11 | Check: a value that reads otherwise | a warning | as today |
| 12 | Fix: a printed page read as the same copy and part | saved | as today |
| 13 | Fix: a value the new read does not find | saved empty; a courier and a shop kept | saved: the saved value kept (Q2) |
| 14 | Fix: a printed page that now reads as another order, or as no label | stays as saved, a warning (D-APP-61) | as today |
| 15 | Fix: an Order ID put right that another order of the date holds | the whole Fix refused | as 14; the rest saved |
| 16 | Fix: a row of a copy left out | left out, as saved | left out; its values put right as a printed row's |
| 17 | Check or Fix: an input missing, or of another page count | refused | as today |
| 18 | Fix: a group PDF deleted by Cleanup | not needed | as today |

**Start: a change that did not finish** ([start](../software-design/ui/start.md)), 1 case, none changed

| # | Case | Today | In the draft |
|---|---|---|---|
| 19 | A change stopped halfway | Resume or Discard | as today |

**The migration, once, on the dev PC**, 2 cases, both new

| # | Case | Today | In the draft |
|---|---|---|---|
| 20 | A date with its inputs | — | saved: every saved or typed value kept, the rest read |
| 21 | A date whose inputs were deleted (none today) | — | saved from its 3.2 files alone, never read again |

## The numbers

- **Fields, 88 → 90.** Today: `day.toml` 57 (its root 8, an input 13, a batch 16, a group 5, a content's count
  2, a left-out copy 6, left-out pages 4, a reprint 3), the sort rules 7, `orders.csv` 16,
  `order-contents.toml` 8. The draft: `day.toml` 24, the sort rules counted in it; `pages.csv` 17;
  `order-contents.csv` 5; `problems.toml` 10; `summary.toml` 32; `checksum.toml` 2.
- **States, 11 → 27.** Today: 3 left-out reasons of a copy, 4 of a page, `is_printed` true or false, a field
  `asc` or `desc`. The draft: 23 problem types and the same 4; an answer is the value typed or picked.

## Who reads what

| Reader | Reads |
|---|---|
| The panel, a date at a time | `summary.toml`; `day.toml`'s input names and the folder's listing, for *All PDFs deleted* ([D-APP-55](../software-design/decisions/date-files.md)) |
| Day screen | `day.toml`, `summary.toml` (its counts), `problems.toml`, `pages.csv` (**Left out**, the problems' orders, the reminders' lines), `order-contents.csv`; `checksum.toml` when it opens, each file checked against it |
| A summary of many dates, of all accounts or one; Stats | `summary.toml` alone; a shop's account from `config.toml` when shown |
| A summary of a batch or a date | the same, and that date's `problems.toml` and `pages.csv` for its warnings and errors one by one, as the summary PDF prints them |
| Search | `summary.toml` to pass a date over (its shops, couriers, items, ship-by dates); `pages.csv`; `order-contents.csv` for an item filter; `day.toml` for a group PDF's file name |
| Save, amend | `day.toml`, `pages.csv` (the Order IDs: the already-saved guard), `order-contents.csv` (its content IDs) |
| Saved earlier, the 7 dates before | `pages.csv` |
| Check, Fix | `day.toml`, the stored inputs, `pages.csv`, `order-contents.csv` |

## Who writes what

Every change goes through the date's working folder as [save](../software-design/data/save.md#a-change) has
it, with one difference: it writes only the files that would differ from the date's, and always `day.toml`,
last. So a mark writes `day.toml` alone, and a Fix that changes no item leaves `order-contents.csv` alone.
Renaming `day.toml` over the date's is the switch, as today; a Fix writes it back as it was. `operation.toml`
holds each file whole, so that it alone can carry the change out, and `replaced\` keeps the date's files, as
today ([D-APP-56](../software-design/decisions/date-files.md)); `began_from` holds `day.toml`'s seal and the
SHA-256 of `checksum.toml`.

| Change | Writes |
|---|---|
| Save, amend, undo | the files that differ, `day.toml` last; the PDFs it makes or takes away |
| A mark | `day.toml` |
| A missing output made again | the PDF; `day.toml` as it was |
| Fix | the files that differ, `day.toml` as it was; never a PDF |
| Migration | all six files |

## Filled in: a normal date

Made-up values. 2026-10-07: batch 1, one input of 3 pages (two orders and a packing list), both groups printed;
batch 2, one input of 2 pages (one order, its slip on the next page, its tracking ID typed by the owner).

`day.toml`

```toml
schema = "4.0"
date = 2026-10-07

[input_pdfs.1]
file_name = "Shopee pagi.pdf"
sha256 = "61459e8a8203c5b1…"     # 64 hex digits
page_count = 3

[input_pdfs.2]
file_name = "Shopee siang.pdf"
sha256 = "9c0d77e1b4a2f830…"
page_count = 2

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

`pages.csv` (the columns after `ship_by_date` shortened here)

```
pdf_id,page,batch_id,group_code,output_page,order_id,part,shop,courier_code,tracking_id,content_id,total_quantity,ship_by_date,…,schema:1.0
1,1,1,A,1,580000000000000001,1,Toko Alfa,jnt-express,JY0000001234,1,,2026-10-08,…,
1,2,1,Z,1,580000000000000002,1,Toko Alfa,spx,SPXID00000000001,2,,2026-10-08,…,
1,3,1,,,,,,,,,,,…,
2,1,2,A,1,580000000000000003,1,Toko Beta,jnt-express,JY0000005678,1,,2026-10-09,…,
2,2,2,A,2,580000000000000003,2,,,,,,,…,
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

[[pages]]
pdf_id = 1
page = 3
problems = [{ type = "packing_list" }]

[[pages]]
pdf_id = 2
page = 1
problems = [{ type = "slip_next_page" }, { type = "no_tracking_id", answer = "JY0000005678" }]
```

`summary.toml` (batch 2 only)

```toml
schema = "1.0"

[batches.2.inputs.2]
order_count = 1
shops = ["Toko Beta"]
problems = [{ type = "slip_next_page", page_count = 1 }, { type = "no_tracking_id", page_count = 1 }]

[[batches.2.shops]]
shop = "Toko Beta"
order_count = 1
earliest_ship_by_date = 2026-10-09
latest_ship_by_date = 2026-10-09
couriers = [{ courier_code = "jnt-express", order_count = 1 }]
picking_list = [{ name = "Sepatu Lari", variant = "42", quantity = 1 }]
groups = [
  { code = "A", name = "Sepatu", order_count = 1, order_contents = [
    { content_id = 1, order_count = 1, first_output_page = 1, items = [{ name = "Sepatu Lari", variant = "42", quantity = 1 }] },
  ] },
]
```

`checksum.toml`

```toml
schema = "1.0"

[sha256]
"pages.csv" = "c4e1…"
"order-contents.csv" = "e019…"
"problems.toml" = "77ab…"
```

## Filled in: the worst cases

**Fix corrects an Order ID.** `parser.toml` is fixed; Check shows *Order ID: 580000000000000001 →
580000000000000091* on input 1, page 1. Fix writes it; the batch, group and output page stay:

```
1,1,1,A,1,580000000000000001,1,Toko Alfa,jnt-express,JY0000001234,1,,2026-10-08,…,
1,1,1,A,1,580000000000000091,1,Toko Alfa,jnt-express,JY0000001234,1,,2026-10-08,…,
```

**A typed value the new read does not find.** Input 2, page 1: Check shows *Tracking ID: JY0000005678 →
none*. Fix keeps JY0000005678 (Q2); the cell is not empty, so `problems.toml` has no `no_tracking_id` there.

**A typed value the new read finds otherwise.** Check shows *Tracking ID: JY0000005678 → JY0000005679*. Fix
writes JY0000005679.

**A printed page that reads otherwise now.** The fixed read takes input 1, page 2 for no label. Check lists
*580000000000000002 · Its page now reads as no label*. Fix leaves its row as saved, word for word, so the
already-saved guard and Search still find the order; `problems.toml` notes `not_a_label` on it.

**A copy the owner left out.** At the save, input 3, page 4 had no Order ID and the owner chose **Skip**: its
row has no group, and `problems.toml` has `{ type = "no_order_id" }` with no answer. The fixed
read finds 580000000000000007 there: Check lists *labels.pdf, page 4 · Now reads as order
580000000000000007, in no group PDF*, to print by hand. Fix leaves the row and its problem as saved.

**A Fix stopped halfway.** The PC went off after the switch, with `pages.csv` moved in and the rest not yet:

```
packing-data\
  2026-10-07\
    day.toml              switched: written back as it was
    pages.csv             new
    problems.toml         old
    summary.toml          old
    checksum.toml         old
    order-contents.csv    old (unchanged by this Fix, so not written)
  working\2026-10-07\
    operation.toml        operation = "fix", began_from: day.toml's seal and checksum.toml's SHA-256;
                          day.toml, pages.csv, problems.toml, summary.toml, checksum.toml whole
    progress.txt          started, operation_written, records_written, records_kept, switched
    problems.toml         new, waiting to move in
    summary.toml          new, waiting to move in
    checksum.toml         new, waiting to move in
    replaced\
      the date's six files, as they were
```

At the next start the owner is asked, as for any change: **Resume** moves the rest in and deletes the working
folder; **Discard** puts `replaced\` back, `day.toml` last. Stopped before `switched`, the date folder is
untouched: **Resume** does the Fix again, **Discard** deletes the working folder.

## `day.toml`

What the owner did, as it is now: not a journal. A batch amended holds its newest save; a batch undone is gone.

```
day.toml {
  schema: String                          // "4.0"
  date: Date                              // equals the folder's name
  input_pdfs: Map<PdfID, InputPdf>
  sort_rules: Map<RuleID, SortRule>       // each rule a batch used, as it was
  print_batches: Map<BatchID, PrintBatch> // the live batches
}                                         // then the line # sha256: <hex> of the text before it

InputPdf {
  file_name: String               // the name it had when it was chosen
  sha256: Sha256                  // stored as {batch} Input {pdf} {first 12}.pdf
  page_count: u16                 // pages.csv has a row for each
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
  modify_time: Datetime           // newest save (an amend); a Fix leaves it
  input_pdfs: List<PdfID>         // reading order; an input is of one batch
  sort_rule_id: RuleID
  group_pdfs: List<GroupPdf>      // one per group with a page printed, in the rule's order
}

GroupPdf {                        // its pages are the rows of pages.csv with its batch and code
  code: String                    // GroupRule.code, or ? for the rest (groups.md)
  file_name: Path                 // {batch}-{code} {name} x{count}.pdf, or a name given for this batch
  press_print_time: Option<Datetime>  // when Print last opened its preview (Sent)
  is_printed: bool                // the owner's tick
}
```

## `pages.csv`

A row for every page of every input, sorted by input and page; a page is never skipped, and a gap is damage.
A page holds one label at most: the owner's exports are A6, one label a page (Q18).
A save or an amend writes its batch's rows whole; an undo takes them out; a Fix writes only a printed row's
columns from `order_id` on, never `part`.

- Where it was printed: `batch_id`, `group_code`, `output_page`. A group's rows run from `output_page` 1 with no
  gap; each `GroupPdf` in `day.toml` has rows, and each row with a group has its `GroupPdf` (V5). A two-page
  order takes two output pages in a row, part 1 first. A page is printed once at most: the app makes no
  reprints ([D-APP-69](../software-design/decisions/app-features.md#d-app-69--no-reprints)).
- A page not printed has no group: a copy left out, or a page in no copy. Why is in `problems.toml`. The
  already-saved guard and Search match printed rows only, as they match `orders.csv` today.
- What it reads as: the order's values are on its part 1 only, said once; a part 2 row has its Order ID and
  part. A value the owner typed or picked is the row's value; which ones were typed is in `problems.toml`'s
  answers until the next Fix.

```
Page {
  pdf_id: PdfID
  page: u16                       // 1 to the input's page_count
  batch_id: BatchID               // kept for speed: the input's batch in day.toml, so the row reads
                                  // alone; written with the row
  group_code: Option<String>      // the group PDF it is printed in; none: not printed
  output_page: Option<u16>        // its page in that group PDF, from 1
  order_id: String                // its copy's order; empty: a page in no copy, or no Order ID read or typed
  part: Option<u8>                // its place in its copy, 1, 2, …; none: a page in no copy
  shop: String                    // part 1: the listed shop found, else the sender as read; empty: no sender
  courier_code: Option<CourierCode>   // part 1; none: no clue named one
  tracking_id: String             // part 1; an instant label's pickup code when it prints none (D-LABEL-24)
  content_id: Option<OrderContentID>  // part 1; none: no item lines read
  total_quantity: Option<u16>     // part 1; the printed Qty Total, none on the Shopee-style slip
  ship_by_date: Option<Date>      // part 1
  weight_grams: Option<u32>       // part 1
  province: String                // part 1; empty: not printed or not read
  city: String                    // part 1
  district: String                // part 1
}
```

## `order-contents.csv`

A row for each item of each order content, a content's rows together, sorted by `content_id`, then name, variant
and quantity. Two orders with the same items share one content; a Fix or an amend keeps the ID an earlier save
gave each same content. Every content a `pages.csv` row names has rows here, and every content here is named by
one: an undo takes out the contents only its batch named. A new content takes the highest `content_id` in the
file + 1 (Q11); an ID an undo freed may so be given again, and nothing still names it.

```
OrderContentItem {
  content_id: OrderContentID      // the owner's column `id`
  name: String
  variant: String                 // empty for `Default` or none
  quantity: u16
  sku: Option<String>             // the Seller SKU on the slip; empty: the slip prints none
}
```

## `problems.toml`

What the last read of each batch noted: a save's or an amend's, with the owner's answers; after a Fix, the
printed pages' are the Fix's, without answers, and a page not printed keeps its own. The answers are for
reference only: nothing reads them to decide. **Fix** and **Ignore and continue** belong to a read before its
save; on a saved date each stored problem shows as a **warning**, a page in no group as **left out**, and a
verifier type as an error (*errors, saved anyway*), as today.

```
problems.toml {
  schema: String                  // "1.0"
  pages: List<PageProblems>       // [[pages]], sorted by input and page; a page with no problem is not in it
  batch: Map<BatchID, List<Problem>>  // what is on no page: an input file (V2), a group PDF (V5)
}

PageProblems {
  pdf_id: PdfID
  page: u16                       // a copy's problem is on its part 1; a page's own on that page
  problems: List<Problem>
}

Problem {
  type: ProblemType
  answer: Option<String>          // the Order ID or tracking ID typed, or the CourierCode picked, at the
                                  // save or amend; a copy kept or left out is no answer: its row's group
                                  // says it (Q19)
  pdf_id: Option<PdfID>           // on a batch: the input it is about (V2)
  group_code: Option<String>      //   or the group PDF (V5)
}
```

The clues of a courier conflict are not stored: the page is the trace
([D-LABEL-29](../software-design/decisions/label.md)).

| `type` | What it is | Its `answer` |
|---|---|---|
| `unknown_logo` | a problem: a logo `parser.toml` does not know | none |
| `no_order_id` | a problem | the Order ID typed; none: the copy left out, its row in no group |
| `unknown_courier` | a problem: no clue names a courier | the courier picked |
| `courier_conflict` | a problem: the clues name different couriers | the courier picked |
| `no_tracking_id` | a problem | the tracking ID typed; none: saved without one |
| `changed_copies` | a problem: an order whose copies differ, on each copy | none: the copy printed is the one kept; with none printed, the order was left out |
| `saved_earlier` | saved in another batch of this date, the printed row with the same Order ID (the 7 dates before are checked, never stored) | none: a row in no group was left out, a printed row saved again |
| `repeat` | left out: the same label as the printed row of the batch with the same Order ID | none |
| `packing_list`, `not_a_label`, `other_order` | a page in no copy, or a printed page that reads so now | none |
| `unknown_page`, `no_packing_slip`, `slip_next_page`, `no_area`, `no_ship_by` | a warning | none |
| `qty_total_differs` | a warning: the row's `total_quantity` against the sum of its content's items | none |
| `missing`, `doubled`, `order_id_twice`, `no_input`, `split_over_files`, `other_order_of_pages` | an error: the verifier's (V2 to V5), on a batch saved anyway | none |

Worked out when shown, not stored: *files hold the same orders* (from `pages.csv`), *from a shop with no
account* (the shop against `config.toml`'s accounts) and *changed outside the app* (from `checksum.toml`, and
an input against its SHA-256). *Values given by hand* is shown before the save only, from the read; a saved
date does not show it, so nothing reads the answers. The app's own names follow these at
the build: `courier_unknown`, `courier_doubt`, `differs`, `no_slip`, `split`, `total_differs`, `repeats` and
`saved_in` become `unknown_courier`, `courier_conflict`, `changed_copies`, `no_packing_slip`, `slip_next_page`,
`qty_total_differs`, `repeat` and `saved_earlier`.

## `summary.toml`

Self-contained: a summary of many dates, of all accounts or one, and Stats read this file alone; a summary
of a batch or a date reads its warnings one by one from that date's `problems.toml`. Every value is counted from `pages.csv`, `problems.toml` and `order-contents.csv`, with a group's name
from `day.toml`: kept for speed, written again by every change that writes those files, and counted again
by the verifier.
A summary of one account adds its shops, found in `config.toml` when shown. Units are the picks summed.

```
summary.toml {
  schema: String                  // "1.0"
  batches: Map<BatchID, BatchSummary>
}

BatchSummary {
  inputs: Map<PdfID, InputSummary>
  shops: List<ShopSummary>
}

InputSummary {                    // the ledger's brackets on the Day screen
  order_count: u16                // its copies printed
  shops: List<String>             // the shops of its orders, each once, sorted
  left_out: List<PageCount>       // every page not printed, by why
  problems: List<PageCount>       // the pages that carry each other problem or warning
}

PageCount { type: ProblemType, page_count: u16 }

ShopSummary {
  shop: String                    // as pages.csv holds it; empty: no sender
  order_count: u16
  earliest_ship_by_date: Option<Date>
  latest_ship_by_date: Option<Date>
  couriers: List<CourierCount>    // most orders first
  picking_list: List<ItemPick>    // its units per item
  groups: List<GroupSummary>      // its orders in each group that has any
  left_out: List<PageCount>       // its copies' pages not printed, by why (V6)
}

CourierCount { courier_code: Option<CourierCode>, order_count: u16 }   // none: Unknown

GroupSummary {
  code: String                    // GroupPdf.code
  name: String                    // kept for speed: the group's name in day.toml's sort rule
  order_count: u16
  order_contents: List<ContentSummary>   // each run in printing order; a sort may split a content into runs
                                         // (D-LABEL-15), so a content may be here twice
}

ContentSummary {
  content_id: OrderContentID
  order_count: u16
  first_output_page: u16          // where the run starts in the group PDF
  items: List<ItemPick>           // kept for speed: its rows in order-contents.csv
}

ItemPick { name: String, variant: String, quantity: u16, sku: Option<String> }
```

## `checksum.toml`

The SHA-256 of `pages.csv`, `order-contents.csv` and `problems.toml`, as the app last wrote them (Q10).
`summary.toml` is rebuilt from them, so it has none. When a date opens, each is checked against it: one that
differs is named on the Day screen as changed outside the app, and used as it is
([D-APP-68](../software-design/decisions/date-files.md)). `day.toml` keeps its own seal.

```
checksum.toml {
  schema: String                  // "1.0"
  sha256: Map<Path, Sha256>       // by file name: pages.csv, order-contents.csv, problems.toml
}
```

## The types the files share

```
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

- [I7 and I8](../software-design/workflow/README.md) and [D-APP-39](../software-design/decisions/app.md): a
  date is six files, not three.
- [D-APP-68](../software-design/decisions/date-files.md) point 1 and [save](../software-design/data/save.md):
  the hashes `day.toml` held move to `checksum.toml`.
- [save](../software-design/data/save.md): a change writes only the files that differ, and `day.toml` always,
  last; a mark writes `day.toml` alone, not the three files.
- [D-APP-61](../software-design/decisions/date-files.md), its last sentence, and
  [05-after-save](../software-design/workflow/05-after-save.md) step 21.4: an Order ID put right that another
  order of the date holds no longer refuses the whole Fix, and a verifier finding no longer stops it; that
  page stays as saved, as one that reads otherwise already does, and the finding is noted in `problems.toml`.
  Only a missing file, or an input of another page count, stops it (Q3). The last row of
  [outcomes](../software-design/workflow/outcomes.md) follows.
- [D-APP-55](../software-design/decisions/date-files.md) point 6 kept `summary_pdf_path`: gone, not an
  instruction to make the date again.
- [files.md](../software-design/data/files.md): a batch saved anyway keeps its verifier findings in
  `problems.toml`, by type, not as sentences in `day.toml`.
- [files.md](../software-design/data/files.md): a content ID is never given twice within a date. With no
  counter (Q11), an ID an undo freed may be given again; nothing still names it.
- [D-APP-40](../software-design/decisions/date-files.md) and save's *When a date opens*: `pages.csv`,
  `order-contents.csv` or `problems.toml` missing is no longer made again by **Read labels again**, and **Read
  only** is not offered: every change is refused until it is back. `summary.toml` or `checksum.toml` missing
  is a warning, written again by any change.
- [D-RULES-10](../software-design/decisions/rules.md): a rule with no `label_order` gets the legacy order from
  the migration, not from Check data's **Fix** (none in the owner's data).

## Against today, and the migration

Today (3.2) a date is `day.toml`, `orders.csv` and `order-contents.toml`. The migration keeps every value saved
or typed (Q4), and takes from the stored inputs only what 3.2 never held: 3.2's orders and left-out records
decide which pages make a copy, and a page 3.2 does not cover, where the read sees something else, gets its
row in no group and with no problem, as a date without its inputs does (Q9). It reads the inputs on the dev PC
(the owner's words: "i can migrate it with dev pc"), not on the slow PC.

| 3.2 | 4.0 |
|---|---|
| `day.toml` `orders_csv_sha256`, `order_contents_sha256` | `checksum.toml` |
| `LabelPdf` `filename`, `hash_sha256`, `page_count` | kept: `InputPdf` `file_name`, `sha256`, `page_count` |
| `LabelPdf` `size`, `create_time`, `modify_time`; `summary_pdf_path` | gone: not instructions to make the date again |
| `LabelPdf` `order_count`, `shops` | `summary.toml`, counted |
| `LabelPdf` ship-by dates, `couriers` | gone: no screen reads them by input; `summary.toml` has them by shop |
| `LabelPdf` and `LabelBatch` `warnings` (sentences), `LabelPdf` `errors` | `problems.toml`, from the migration's read (all empty in the owner's data) |
| `LabelBatch` `errors` (a batch saved anyway) | `problems.toml`, the migration's verifier findings (none in the owner's data) |
| `label_sort_rules` | kept: `sort_rules`, its names as `config.toml` 2.0; a rule with no `label_order` (none in the owner's data) gets the legacy order, `["content_orders desc", "order_content asc"]` |
| `label_batches` `id`, times, `input_pdfs`, `sort_rule_id` | kept: `print_batches`, keyed by `id` |
| `result_groups`: `code`, `output_path`, `press_print_time`, `is_printed` | kept: `group_pdfs`, `output_path` → `file_name` |
| `LabelGroup` `order_contents`, the batch's `picking_list`, ship-by dates, `couriers`, `order_count` | `summary.toml`, counted |
| `orders.csv`, a row an order | `pages.csv`, a row for each of its pages: its batch and group, its output pages counted from the rows' order in its group, every value as saved |
| `left_out` `saved_earlier`, `repeat` | the copy's rows, in no group; `problems.toml` its reason, with no answer: 3.2 records none |
| `left_out` `repeat_none_kept` (an order whose copies differ, left out; none in the owner's data) | each copy's rows, in no group; `problems.toml` `changed_copies` |
| `left_out` `kept` | gone: the printed row with the same Order ID says it |
| `left_out_pages` | the pages' rows; `problems.toml` its reason |
| `reprints` | gone ([D-APP-69](../software-design/decisions/app-features.md#d-app-69--no-reprints)) |
| `order-contents.toml` 1.1 | `order-contents.csv`, every value kept; `auto_increment` gone (Q11) |
| what 3.2 never held: a 3.1 batch's pages in no copy, an area left empty, the problems | the migration's read of the stored inputs; a date without its inputs takes none (Q9): a page in no copy gets its row, in no group and with no problem (none in the owner's data) |

## Counts in the owner's data

Read 2026-12-18, counts only: 42 dates, 321 batches (1 to 15 a date), 522 inputs (1 shop each), 27,209
pages (at most 1,618 a date), 27,046 orders.

- 1,371 of 1,399 groups (98%) are ticked printed: a Fix almost always meets printed groups.
- 137 orders (0.5%) take two pages; none takes more.
- 25 copies are left out as `saved_earlier`; 0 runs of `left_out_pages` and 0 repeats are recorded. Typed
  values are not recorded today, so not counted.
- 3,067 order contents, none with no items; 2,373 of 3,290 items have a comma or a quote in their name or
  variant, so a quoted cell in `order-contents.csv` is the usual case.
- 3 reprints, dropped by the migration. 11 batches amended. No batch saved anyway; no warnings or errors stored;
  no input in two batches; no Order ID twice on a date.

## The owner's answers

The owner's words (2026-12-18): "q1 no, q2 keep, q3 stop, q4 keep, q5 warn"; then, on Q3, a reread never
stops while its files are complete, and a missing one stops it.

- **Q1.** May a reread move an order to another group, or to another place in its group PDF? **No.** Fix keeps
  every row's batch, group and output page.
- **Q2.** A reread finds a problem that needs an answer: **keep the page as saved, and list it.** A value the
  new read does not find keeps the saved one, a typed one too; Check lists it.
- **Q3.** **A reread never stops while its inputs are all there; a missing input stops it, with nothing
  written.** The owner's words (2026-12-18): "i think re-read should never stop, just that the problems should
  be recorded as always"; "if the files are complete of course, for missing ones, jsut stop". An input whose
  page count differs stops it too: "unless the file matching has problem and mistakenly read another pdf. then
  probably it should stop". A group PDF deleted by Cleanup does not count: "group pdfs are meant to be
  cleanup".
- **Q4.** The migration: **keep the saved and hand-typed values**, and take only what is missing from the
  inputs.
- **Q5.** An input whose bytes are not its SHA-256: **warn, as D-APP-68 says** ("dont enforce hash match, just
  warn"); by Q3 it stops only when its page count differs.
- **Q8.** A hand edit the app cannot see: settled by `checksum.toml`, which holds `pages.csv`'s SHA-256.
- **Q9.** A date whose inputs were deleted ("input pdf cleanup is optional, but i would also want to delete
  them some day to save space"): **it migrates from its 3.2 files alone**; "schema migration is fine. re-read
  is not": it is never read again.
- **Q10.** The files' SHA-256: "i think i dont need sha256 written for each file in summary.toml. it seems
  wasteful"; "if kept then put it in another file. checksum.toml or similar". **In `checksum.toml`.**
- **Q11.** The next content ID: "no counter should work fine, as long as data is handled properly". **A new
  content takes the highest `content_id` + 1.**
- **The answers, for reference only** (2026-12-18): "putting it as reference only at problems.toml would be
  better. no other use. re-read can wipe them". D-APP-59 and D-APP-65 stay as they are.
- **The shape** (2026-12-18): the six files above, in the owner's words at the top. It settles Q14 (an
  input's size and times, and `summary_pdf_path`, are not instructions to make the date again: dropped) and
  Q16 (the owner's word is "problems": kept).
- **Q18.** One label a page: "its impossible. i always use a6 size exports. always max 1 per page". **A row a
  page holds one label at most.**
- **Q19.** Five answer choices no job reads: "okay". **`skip`, `keep`, `leave_out`, `keep_earlier` and
  `save_again` are gone**; a row's group says whether its copy was kept. What stays of an answer is the value typed or
  picked; `use_profile`, `save_anyway`, and the clues of a courier conflict (D-LABEL-29) went with them, as
  no job reads them.
- **The cases** (2026-12-18): "separate the table again per ui. its hard to check if every ui cases are
  mixed". **One table a screen.**

## Waits for the owner

Nothing: no question is open.

Followed, not asked (each was a question in an earlier screen):

- **Q6, the same file in two batches:** stays a block (*Used in batch 1*), as
  [outcomes](../software-design/workflow/outcomes.md) has it since alpha.12; so a page is in one batch, and
  `pages.csv` has one row for it.
- **Q17, what Fix keeps:** every value the new read does not find, typed or read, by the owner's "q2 keep".
  Check shows *1000 → none*, so it is seen. The other way clears it, but then Fix must know which values were
  typed, and the answers are for reference only.
- **Removed, as no job reads them:** `reason_not_kept` (every date has its inputs: 522 listed, 523 stored);
  Check's line for an order the sort rule would now put in another group (Fix never moves an order); the
  SHA-256 of `summary.toml` (it is rebuilt); `printed_quantity` and `counted_quantity` (the row and its
  content hold them); `Problem.batch_id` and `kept` (the printed row with the same Order ID says them).

Not asked now: a slip whose item lines were not read gets no content and no warning, as today (0 such contents
in the owner's data).

The reminders (v0.11, [D-APP-66](../software-design/decisions/reminders.md)) wait for the owner's own design:
"for reminders i need to think about how it will work first in details" (2026-12-18). How a Fix meets a reminder
whose Order ID it corrects is settled with that design.
