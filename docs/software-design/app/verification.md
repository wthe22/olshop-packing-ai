# Verification

Wrong code could copy a page twice, drop one, put an order in two group PDFs, write the pages in the wrong
order, or print a wrong count. **The verifier**, crate `packing-verify`, checks every output against the
date's [files](../data/files.md) about to be committed, before the commit ([D-APP-12](../decisions/app.md)).
Which invariant each check proves is the [verification matrix](../workflow/README.md#verification-matrix).

## Independent of what it checks

- Its only PDF library is `lopdf`; it does not use `packing-engine`, `packing-pdf`, `packing-store` or
  PDFium ([architecture](architecture.md#who-may-use-whom)).
- It reads the date's files in the change's working folder, and the date's current files for the
  already-saved guard, into types of its own.
- Its expected side comes from the inputs and the date's files, never from the files it checks.

## The page digest

A page's **digest** is XXH3-64 of the page as drawn, in a fixed form:

1. The page's effective `MediaBox`, `CropBox` (the `MediaBox` when absent) and `Rotate`, inherited from the
   page tree where the page has none.
2. Its content: every stream of `/Contents`, decoded, in order.
3. Its effective `Resources`, with every reference resolved and every stream decoded; dictionary keys in
   sorted order; `/Length`, `/Filter`, `/DecodeParms` and `/Parent` left out; a number written as its
   value to four decimals (PDFium writes a `1.0` as `1`); a reference already being written is written as
   a back-mark, so a loop ends. A stream `lopdf` cannot decode (an image's DCT) is taken as stored, with
   its filter.

A shared object (a font, an image) is digested once per file, a stream of the same stored bytes is decoded once
per check, and the result reused. The form ignores how
a writer stores a page — compression, object numbers, the order of objects — and keeps what it draws: on
the sample downloads every page PDFium copies has the digest of its source page, and every page of a file
has a digest of its own.

## What it checks in a batch

| # | Check | Finding when it fails |
|---|---|---|
| V2 | Every input file in the date folder has the `sha256` and `page_count` of `day.toml`; the verifier finds it by its name, ` Input ` in it and a space and the first 12 characters of the SHA-256 at its end, and checks the bytes | Error: an input missing; Warning: an input changed, compared as it is ([D-APP-68](../decisions/date-files.md)) |
| V3 | **The ledger**: every page of every input lies in exactly one written copy or one left-out copy, or is left out as a page in no copy; *pages read = written + left out* | Error: a page in no copy (1:0), a page in two (1:N) |
| V4 | Order IDs, a label's others too, are unique among the batch's printed labels and in no other live batch of the date with the same label; each `repeat` has a copy of its order printed; a `changed_copies` order has none; each `saved_earlier` order is printed by a live batch; the batch's number follows the date's | Error |
| V5 | Each group PDF has the page count its rows give, and its page *k* has the digest of the source page whose row in `label-pages.csv` has `output_page` *k* | Error: missing (1:0), doubled (1:N), a page of no input, an order split over two files. Warning: every page there once, in another order |
| V6 | A summary saved on request (**Save to PDF**): its printed counts (orders, a label's others too, units, pages read, written and left out, each group bar's labels and units), read as text, equal the files'; on an account's summary saved on request, those of its orders | Error |

Saving a batch writes no summary PDF, so V6 does not run at save ([D-APP-55](../decisions/date-files.md)). The
checks of a **missing output written again** are V2 and V5 for the file it writes
([search](search.md)); a **batch's summary saved on request** is checked by V6 against its batch's files,
and an account's against the orders whose shop the account lists in `config.toml` (*No account*: those of no
listed shop) only ([summary PDF](../labels/summary-pdf.md#saved-on-request)). A finding stops it and nothing
is kept.

## What it checks at a Fix

Check data's **Fix** ([21](../workflow/05-after-save.md#21-check-and-fix)) writes no output: the group PDFs
stay. It puts right the values of the pages' rows; the outputs can be written again from the files at any
time ([D-APP-55](../decisions/date-files.md)). The verifier runs V2 to V4 on every live batch with the new
files from the working folder, and V5 on each group PDF still in the date folder; a group PDF that is not
there is not looked for. A finding does not stop the Fix: each batch's findings are noted in
`problems.toml`, in place of that batch's earlier verifier findings, but for those about a group PDF not in
the folder, which stay. Files written that do not read stop it: *Not fixed, and nothing
was changed.*, with why.

V4 also checks the accounts: no shop name (spaces and case ignored) stands under two accounts in
`config.toml`.

## What it checks at a reprint

A [reprint](../ui/reprint.md) is a PDF in memory of some pages of a group PDF. Before its print preview opens,
its page *k* must have the digest of the group PDF's page the owner asked for at *k*, and it must hold no page
more or less. Otherwise nothing is printed, and why is said; it is no finding of the batch and is never stored.

## The findings as stored

Each finding has one of six types, and the input or group PDF it is about when it is about one. A batch
saved anyway, or a Fix, keeps them in `problems.toml` under the batch ([files](../data/files.md#problemstoml));
the words are made when they are shown.

| Type | The findings of that type |
|---|---|
| `missing` | Something the files name that is not there: a page in no copy (V3); a page in no output, a group PDF not written, not a PDF or short of pages (V5); a repeat with no copy printed (V4); a batch number past the next |
| `doubled` | Something there more than once: a page in two copies (V3); a page written twice, a page the files do not write, a group PDF with pages too many (V5); a `changed_copies` order with a copy printed (V4); a batch number below the newest; a shop under two accounts |
| `order_id_twice` | An Order ID on two printed labels of the batch, as the main one or another, or saved in another live batch with the same label, or on another order's label there (V4) |
| `no_input` | An input missing, or changed (a warning) (V2); a copy naming an input the batch did not read, or pages past its end (V3) |
| `split_over_files` | An order whose pages are in two group PDFs (V5) |
| `other_order_of_pages` | A warning: every page of a group PDF there once, in another order (V5) |

A finding of V6 on a summary saved on request is `missing` and never stored.

## Two severities, never one list

An **error** is a check that failed. A **warning** is V5's other order alone: every page is there exactly
once. Either stops the save ([D-APP-18](../decisions/app-features.md)):

- The dialog names the findings in plain words, errors and warnings in two lists, and offers
  **Save anyway** and **Cancel** ([Sort › Saving](../ui/sort.md#saving)).
- **Cancel** deletes the working folder and keeps the draft.
- **Save anyway** commits the batch with the findings in `problems.toml`; the Day card shows them until
  the batch is reverted or amended.

A missing output written again has no *anyway*: a finding stops it and nothing is kept.

## Messages

Each finding names the input page and the order: *page 12 of `labels_1.pdf` (order 580000000000000042)
is in the output PDFs 2 times: 2-B page 4, 2-Z page 9.* — *page 13 of `labels_1.pdf` (order …) is in no output PDF.*

## Cost

The digests are the work, and decoding most of it (a logo of 20 KB decodes to 12 MB), so nothing is decoded
twice: half a second for 1,343 pages in 15 group PDFs. *Save batch* shows its stage and a progress bar (`save-progress`: *Copying the input PDFs*, *Writing file 2 of 3*, *Checking the output PDFs*,
*Saving*), so the window never looks frozen.

## What it cannot find

An order the reader never saw (a label missing from the download), and a choice the files state
consistently but the owner did not want (an order in the wrong group by a wrong filter): the verifier proves
that the outputs are what the files say. That the files say the right thing is proved by the
known-answer tests ([code rules](../../development/code-rules.md#tests)) and checked by the owner on the
Sort screen.
