# Steps 16–21: after the save

The [Day](../ui/day.md) screen shows the live batches of the open date, newest first: each
group PDF with **Open** and its printed tick, and *Left out ▸*, *Warnings ▸* and *Saved
with `<n>` errors ▸* where they apply. **Open** shows a file in the app's PDF viewer, whose **Open with default app** sends it to the PC's PDF viewer.

## 16. Print, Sent and Printed

**Print** opens the print preview of an output over the app's window. For a group PDF it sets the group's
`press_print_time` as the preview opens; the preview does not say whether Print or Cancel was pressed, so the
*Sent* mark's ✕ clears it. The tick beside a group PDF says it has really been printed: a click sets
`is_printed`, with or without *Sent*. Each is a change that writes the three files only
([save](../data/save.md#a-change)). Both are notes only: nothing is enforced or blocked
([D-APP-26](../decisions/app-features.md)). An amend writes the batch afresh, so both start empty.

**Keeps:** I8.

## 17. Revert (newest live batch only)

After a question that names the batch and its files and offers to save its input PDFs or discard them
([D-APP-31](../decisions/app-features.md)). *Save* opens the Windows folder picker; closing it reverts
nothing.

It is refused when a reprint holds an order of the batch: the message names the reprint and its date
([D-APP-56](../decisions/date-files.md)).

It is a change ([save](../data/save.md#a-change)) whose `operation.toml` lists the batch's outputs and input
PDFs to take away:

1. Saved: copy the batch's input PDFs into a new folder `{date} batch {n} reverted {hh.mm}` of the folder
   picked (` (2)` after the name when it is taken).
2. Set aside the batch's outputs and input PDFs. A file Windows refuses to move stops the revert: the
   files moved go back, the copies of step 1 are taken away, and the message names the file to close.
3. The switch: the three files without the batch. `day.toml` keeps only the inputs another live batch uses.
4. The working folder deleted, the set-aside files with it; the date's summary taken from the files
   written.

The batch's orders count as unsaved again, the next batch takes its number, and its input numbers are free
again. The copies are the owner's: nothing reads them again.

**Keeps:** I2, I6, I7 — only the newest batch, because later numbers and the guard depend on it.

## 18. Amend (newest live batch only)

For "a filter was wrong, do the last batch again":

1. Its inputs are read again from the date folder, in `day.toml`'s order, with the sort rule of the same name as
   it is now in `config.toml`, or the batch's snapshot when no rule has that name
   ([D-RULES-2](../decisions/rules.md)). The guard (step 7) leaves the batch's own orders out of the
   saved set; each repeat's kept copy is preselected from `day.toml`.
2. **Back** shows the amend's file list: the owner may add files from anywhere and take files off; a file
   taken off leaves its orders unsaved, for a later batch ([D-APP-19](../decisions/app-features.md)).
3. **Save batch** runs steps 11–15 with `amends: true` and the same number. Its inputs are numbered as if
   the batch were undone first, and every output and input PDF of the batch's earlier save is set aside.
   An amend that leaves out an order a reprint holds is refused, naming the reprint
   ([D-APP-56](../decisions/date-files.md)). **Cancel amend** writes nothing.

**Check:** printed labels may no longer match the batch written again; its Sent time and printed tick start empty.

## 19. Search and reprint

- **Search** reads the dates of a range or all of them one at a time, a page of orders at a time, and
  shows each order with its trace ([reprint](../app/reprint.md#reading-the-dates)).
- **Reprint** writes one PDF of the ticked orders' pages: the sources read from each order's date files, the pages unchanged from the stored inputs in the original printing order, written through
  today's working folder, verified (V2, V5), switched with the reprint added to today's `day.toml`, then
  moved into today's folder ([reprint](../app/reprint.md#reprint)). A finding stops it; nothing is kept.

**Keeps:** I11. A reprint changes no batch and not the already-saved guard.

## 20. A missing output

An output of a live batch or a reprint that is not there (found missing when the date opened, deleted since,
or deleted by Cleanup) is written again by **Open** or **Print** when every input PDF it is made from is
there: a group PDF from only the stored inputs its own orders come from, by the files, a reprint from its
orders' stored inputs; verified (V2 or V5), committed, moved into the date folder
([reprint](../app/reprint.md#a-missing-output)). A gone output whose input PDF is gone or changed shows
*⚠ missing* and no button; on a date with no input PDF, *PDF deleted* ([D-APP-55](../decisions/date-files.md)).

**Keeps:** I5, I12 — the file written again is checked like the original.

## 21. Read labels again

Offered by a changed or missing `orders.csv` or `order-contents.toml` ([D-APP-40](../decisions/date-files.md))
and, as **Fix** and **Fix all**, by the [Check data](../ui/check-data.md) page
([D-APP-52](../decisions/date-files.md)). Asked first (*Read labels again?*, the question in
[Day](../ui/day.md#read-labels-again); *Fix Mon, 23 Nov?* on the page). It shows its progress (*Reading labels:
PDF 2 of 5, page 3 of 24*, the PDFs counted over all the date's batches). Read-only mode does not offer it.

1. For each live batch, oldest first: read its stored inputs in `day.toml`'s order with today's
   `parser.toml`, then plan with the batch's own sort rule from `day.toml` and its left-out copies as chosen.
2. Each saved order keeps its group, pages and printing order and takes every other field from its label
   ([D-APP-53](../decisions/date-files.md)), its Order ID included: it is paired with its label by the page
   it starts on ([D-APP-61](../decisions/date-files.md)). A page that reads otherwise than it was saved stays
   as saved. An order whose logo or tag the rules do not know keeps its
   courier; one whose shop no account lists keeps its shop. An input that is missing stops the step, with the
   file named; one changed since it was saved is read as it is ([D-APP-68](../decisions/date-files.md)).
3. Write the three files into the working folder ([save](../data/save.md#a-change)); each content keeps the `OrderContentID` its batch's save gave it
   ([files](../data/files.md#order-contentstoml)).
4. Verify every live batch (V2–V4), and each group PDF still in the date folder (V5), which stays as it is
   ([verification](../app/verification.md#what-it-checks-when-labels-are-read-again)); a group PDF that is
   not there is not looked for ([D-APP-55](../decisions/date-files.md)). A finding stops the step and
   nothing is written.
5. Switch in `orders.csv`, `order-contents.toml` and `day.toml` (its content counts and picking lists);
   the group PDFs, Sent times, printed ticks and reprints stay.

**Keeps:** I8, I12 — every value comes from its label page, checked against what was printed.

## Failure model

Each of 16–21 is one change: before the switch the date is as before; after it the change is saved. One
that did not finish is asked about at the next start: **Resume** or **Discard**
([save](../data/save.md#a-change-that-did-not-finish)).
