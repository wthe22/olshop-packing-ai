# Verification

Wrong code could copy a page twice, drop one, put an order in two group PDFs, write the pages in the wrong
order, or print a wrong count. **The verifier**, crate `packing-verify`, checks every output against the
`day.toml`, `orders.csv` and `order-contents.toml` about to be committed, before the commit ([D-APP-12](../decisions/app.md)). Which invariant
each check proves is the [verification matrix](../workflow/README.md#verification-matrix).

## Independent of what it checks

- Its only PDF library is `lopdf`; it does not use `packing-engine`, `packing-pdf`, `packing-store` or
  PDFium ([architecture](architecture.md#who-may-use-whom)).
- It reads the three files in the change's working folder, and the date's current files for the already-saved guard, into
  types of its own.
- Its expected side comes from the inputs and the three files, never from the files it checks.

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

A shared object (a font, an image) is digested once per file and the result reused. The form ignores how
a writer stores a page — compression, object numbers, the order of objects — and keeps what it draws: on
the sample downloads every page PDFium copies has the digest of its source page, and every page of a file
has a digest of its own.

## What it checks in a batch

| # | Check | Finding when it fails |
|---|---|---|
| V2 | Every input file in the date folder has the `hash_sha256` and `page_count` of `day.toml`; the verifier finds it by its name, ` Input ` in it and a space and the first 12 characters of the SHA-256 at its end, and checks the bytes | Error: an input missing; Warning: an input changed, compared as it is ([D-APP-68](../decisions/date-files.md)) |
| V3 | **The ledger**: every page of every input lies in exactly one written copy or one left-out copy; *pages read = written + left out* | Error: a page in no copy (1:0), a page in two (1:N) |
| V4 | Order IDs are unique in `orders.csv` and in no other live batch of the date; each `repeat` names a kept copy that is written; a `repeat_none_kept` order has no copy written; each `saved_earlier` names a live batch that holds the order | Error |
| V5 | Each group PDF has the page count its orders give, and its page *k* has the digest of the source page `orders.csv` puts at *k* | Error: missing (1:0), doubled (1:N), a page of no input, an order split over two files. Warning: every page there once, in another order |
| V6 | A summary saved on request (**Save to PDF**): its printed counts (orders, units, pages read, written and left out, each group bar's orders and units), read as text, equal the files'; on an account's summary saved on request, those of its orders | Error |

Saving a batch writes no summary PDF, so V6 does not run at save ([D-APP-55](../decisions/date-files.md)). The
checks of a **reprint** and a **missing output written again** are V2 and V5 for the files they write
([reprint](reprint.md)); a **batch's summary saved on request** is checked by V6 against its batch's files,
and an account's against the orders whose shop the account lists in `config.toml` (*No account*: those of no
listed shop) only ([summary PDF](../labels/summary-pdf.md#saved-on-request)). A finding stops it and nothing
is kept.

## What it checks when labels are read again

**Read labels again** ([21](../workflow/05-after-save.md#21-read-labels-again)) writes no output: the group
PDFs stay. It puts right the records (`orders.csv`, `order-contents.toml`, `day.toml`); the outputs can be
written again from them at any time ([D-APP-55](../decisions/date-files.md)). The verifier runs V2 to V4 on
every live batch with the three new files from the working folder, and V5 on each group PDF still in the date
folder; a group PDF that is not there is not looked for. A finding stops it: *The labels were
not read again: the group PDFs do not match. Nothing was written.*, with the findings.

V4 also checks the accounts: no shop name (spaces and case ignored) stands under two accounts in
`config.toml`.

## Two severities, never one list

An **error** is a check that failed. A **warning** is V5's other order alone: every page is there exactly
once. Either stops the save ([D-APP-18](../decisions/app-features.md)):

- The dialog names the findings in plain words, errors and warnings in two lists, and offers
  **Save anyway** and **Cancel — nothing is saved** ([Sort › Saving](../ui/sort.md#saving)).
- **Cancel** deletes the working folder and keeps the draft.
- **Save anyway** commits the batch with the findings in its `errors` and `warnings`; the Day card shows
  them until the batch is reverted or amended.

A reprint, a missing output written again or a read again has no *anyway*: a finding stops it and nothing
is kept.

## Messages

Each finding names the input page and the order: *page 12 of `labels_1.pdf` (order 580000000000000042)
is written 2 times: 2-B page 4, 2-Z page 9.* — *page 13 of `labels_1.pdf` (order …) is in no output.*

## Cost

The digests are the work: about 7 s for 600 pages without the per-object reuse, much less with it. *Save
batch* shows its stage and a progress bar (`save-progress`: *Copying inputs*, *Writing*, *Verifying*,
*Saving*), so the window never looks frozen.

## What it cannot find

An order the reader never saw (a label missing from the download), and a choice the files state
consistently but the owner did not want (an order in the wrong group by a wrong filter): the verifier proves
that the outputs are what the files say. That the files say the right thing is proved by the
known-answer tests ([code rules](../../development/code-rules.md#tests)) and checked by the owner on the
Sort screen.
