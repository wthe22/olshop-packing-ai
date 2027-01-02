# Steps 16–21: after the save

The [Day](../ui/day.md) screen shows the live batches of the open date, newest first: each
group PDF with **Open** and its printed tick, and *Left out ▸*, *Warnings ▸* and *Saved
with `<n>` errors ▸* where they apply. **Open** shows a file in the app's PDF viewer, whose **Open with default app** sends it to the PC's PDF viewer.

## 16. Print, Sent and Printed

**Print** opens the print preview of an output over the app's window. For a group PDF it sets the group's
`press_print_time` as the preview opens; the preview does not say whether Print or Cancel was pressed, so the
*Sent* mark's ✕ clears it. The tick beside a group PDF says it has really been printed: a click sets
`is_printed`, with or without *Sent*. Each is a change that writes `day.toml` alone
([save](../data/save.md#a-change)). Both are notes only: nothing is enforced or blocked
([D-APP-26](../decisions/app-features.md)). An amend writes the batch afresh, so both start empty.

**Reprint** prints the pages the printer skipped or spoiled again: the owner names them by their place in a
group PDF, or finds them there by an Order ID or a tracking ID, the app copies them into one PDF in memory, checks it and opens the print preview, as often as it
takes ([Reprint](../ui/reprint.md)). A print there changes neither mark; once no page is left, its last button sets or
clears the same printed tick.

**Keeps:** I5, I8.

## 17. Revert (newest live batch only)

After a question that names the batch and its files and offers to save its input PDFs or discard them
([D-APP-31](../decisions/app-features.md)). *Save* opens the Windows folder picker; closing it reverts
nothing.

It is a change ([save](../data/save.md#a-change)) whose `operation.toml` lists the batch's outputs and input
PDFs to take away:

1. Saved: copy the batch's input PDFs into a new folder `{date} batch {n} reverted {hh.mm}` of the folder
   picked (` (2)` after the name when it is taken).
2. Set aside the batch's outputs and input PDFs. A file Windows refuses to move stops the revert: the
   files moved go back, the copies of step 1 are taken away, and the message names the file to close.
3. The switch: the date's files without the batch, its rows and its contents. `day.toml` keeps only the
   inputs another live batch uses.
4. The working folder deleted, the set-aside files with it; the date's summary taken from the files
   written.

A [reminder](../ui/reminders.md#found) of one of its orders is looked for again when the Reminders page opens;
its notes stay.

The batch's orders count as unsaved again, the next batch takes its number, and its input numbers are free
again. The copies are the owner's: nothing reads them again.

**Keeps:** I2, I6, I7 — only the newest batch, because later numbers and the guard depend on it.

## 18. Amend (newest live batch only)

For "a filter was wrong, do the last batch again":

1. Its inputs are read again from the date folder, in `day.toml`'s order, with the sort rule of the same name as
   it is now in `config.toml`, or the batch's snapshot when no rule has that name
   ([D-RULES-2](../decisions/rules.md)). The guard (step 7) leaves the batch's own orders out of the
   saved set; each repeat's kept copy is preselected from `label-pages.csv`.
2. **Back** shows the amend's file list: the owner may add files from anywhere and take files off; a file
   taken off leaves its orders unsaved, for a later batch ([D-APP-19](../decisions/app-features.md)).
3. **Save batch** runs steps 11–15 with `amends: true` and the same number. Its inputs are numbered as if
   the batch were undone first, and every output and input PDF of the batch's earlier save is set aside.
   **Cancel amend** writes nothing.

**Check:** printed labels may no longer match the batch written again; its Sent time and printed tick start empty.

## 19. Search

**Search** reads the dates of a range or all of them one at a time, a page of orders at a time, and shows
each order with its trace ([search](../app/search.md#reading-the-dates)). It writes nothing. **Open** on an
order shows its group PDF at the order's first page, and the viewer's **Print** prints it again.

## 20. A missing output

An output of a live batch that is not there (found missing when the date opened, deleted since,
or deleted by Cleanup) is written again by **Open** or **Print** when every input PDF it is made from is
there: a group PDF from only the stored inputs its own orders come from, by the files; verified (V2 or V5), committed, moved into the date folder
([search](../app/search.md#a-missing-output)). A gone output whose input PDF is gone or changed shows
*⚠ missing* and no button; on a date with no input PDF, *PDF deleted* ([D-APP-55](../decisions/date-files.md)).

**Keeps:** I5, I12 — the file written again is checked like the original.

## 21. Check and Fix

How a saved date is read again after `parser.toml` is put right, on the [Check data](../ui/check-data.md)
page ([D-APP-52](../decisions/date-files.md),
[D-APP-71](../decisions/date-files.md#d-app-71--a-date-is-six-files-fix-puts-values-right-and-never-what-was-printed)).
**Check** writes nothing; **Fix** and **Fix all** are asked first (*Fix Mon, 23 Nov?*). Each shows its
progress (*Checking, PDF 2 of 5, page 3 of 24*, the PDFs counted over all the date's batches). Read-only mode
offers no Fix.

1. **Read again.** For each live batch, oldest first: its stored inputs in `day.toml`'s order, with today's
   `parser.toml` and the batch's own sort rule from `day.toml`, read as a new batch reads them, nothing
   typed or chosen. The 7 dates before are not looked at.
2. **Check: what differs.** The result against `label-pages.csv` and `order-contents.csv`, each saved copy paired
   with its label by the page it starts on ([D-APP-61](../decisions/date-files.md)): a value that reads
   otherwise (*Order ID: X → Y*, *Tracking ID: JY0000005678 → (empty)*), a page that reads as another order
   or as none now. Nothing is written.
3. **Fix: the pages' values, never the printing.** Every row keeps its batch, group, output page and part,
   and every PDF stays ([D-APP-53](../decisions/date-files.md)). A row of a copy, printed or left out, that
   reads as the same copy and part takes each value found; a value not found keeps the saved one, a typed
   one too. A row that reads otherwise stays as saved, word for word, and so does one whose new Order ID
   another order of the date holds; a page in no copy stays as saved, with its problems. An order whose logo
   or tag the rules do not know keeps its courier; one whose shop no account lists keeps its shop. The
   printed pages' problems become the read's, with no answers; a problem of a missing value
   (`no_tracking_id`) only where the cell is still empty. `order-contents.csv`, `summary.toml` and
   `checksum.toml` follow ([save](../data/save.md#a-change)); each content keeps the `OrderContentID` its
   batch's save gave it ([files](../data/files.md#order-contentscsv)). `day.toml` is written as it was, and
   no PDF is written.
4. **Verify** every live batch (V2–V4), and each group PDF still in the date folder (V5)
   ([verification](../app/verification.md#what-it-checks-at-a-fix)); a group PDF that is not there is not
   looked for ([D-APP-55](../decisions/date-files.md)). A finding does not stop the Fix: it is noted on its
   batch in `problems.toml`. Files written that do not read stop it, and nothing is written.
5. **What stops it**, named, with nothing written: an input missing; an input of another page count than
   `day.toml`'s (*labels_1.pdf has 18 pages, but had 20 when it was saved, so its labels cannot be
   read.*); `label-pages.csv`, `order-contents.csv` or `problems.toml` missing. A group PDF deleted by Cleanup is not needed. An input
   whose bytes are not its SHA-256 is read as it is ([D-APP-68](../decisions/date-files.md)).

A date of `day.toml` 3.x is not read: Check names it (*Data in an older format*, *Saved in format
3.2. Fix updates it.*), and its Fix migrates it as **Migrate** at the start does ([start](../ui/start.md#older-dates)).

An amend is not a Fix: it asks again, as a new batch does, and makes its batch's group PDFs again
([D-APP-59](../decisions/app.md)).

**Keeps:** I8, I12 — every value comes from its label page; what was printed stays as printed.

## Failure model

Each of 16–21 is one change: before the switch the date is as before; after it the change is saved. One
that did not finish is told of at the next start, and **View** asks to try again
([save](../data/save.md#a-change-that-did-not-finish)).
