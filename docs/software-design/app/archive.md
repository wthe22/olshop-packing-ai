# Archive

A date kept with as little storage as possible ([D-APP-43](../decisions/date-files.md)). **Archive** deletes
every PDF of the date folder: the label PDFs (inputs), the group PDFs, the summary PDFs, the reprints and the
summaries made on request. Every other file stays: `day.toml`, `orders.csv` and `order-contents.toml`.
*Output PDFs only* deletes every PDF but the label PDFs ([D-APP-54](../decisions/date-files.md)): the
date is not archived, and every output can be written again from its label PDFs.

## Which date is archived

A date is **archived** when it has a live batch and none of its live batches' inputs is in the date folder.
Nothing is stored to say so. A date with some inputs missing is not archived: it shows the missing input
([Messages](../ui/messages.md)). Today is never archived, by hand or on its own.

## Archiving

- **By hand**: ticked dates on the [Archive](../ui/archive.md) page, asked first: every PDF, or the output
  PDFs only (the foot's choice).
- **On its own**: when the Archive page's *Automatic* is on, every date older than its number of days
  (counted from today) that is not archived yet is archived at each start
  ([01 Start](../workflow/01-start-and-open.md#1-start)), without a question and with the same progress
  dialog. The number is `archive_after_days` of `packing-app.toml` ([data](../data/README.md#the-files));
  missing: off. A date folder that holds no PDF is passed over without reading its files: nothing of it
  can be archived ([D-APP-48](../decisions/app.md)).
- **How**: under the data folder's lock ([One writer](../data/README.md#one-writer)), date by date, oldest
  first: the outputs first, the inputs last, so a date that stops half way is not archived and can be archived
  again. A file Windows refuses to delete (open in a viewer) is left and named; the rest go on. More than one
  date shows its progress: *Archiving: 2026-10-07, 3 of 18*.
- A date with `.partial/`, with no live batch, damaged, or opened read-only is not archived. Read-only mode
  archives nothing.

## An archived date

- **Panel**: its row is muted with the archive mark ([panel](../ui/panel.md)).
- **Day screen**: a muted line *Archived: the PDFs of this date were removed.* Each batch card keeps its
  groups, counts, order contents, Sent times, printed ticks, warnings and **Left out**; **Print**, **Open**,
  the missing marks, **Read labels again**, **Amend**, **Revert** and **+ New batch** are not shown. **Day summary** and
  the summaries still work: they are read from the date's files.
- **Search**: its orders are found and shown; the archive icon stands in place of their tick for
  **Reprint**, and they have no **Open**; the trace names the input and pages they came from.
- The already-saved guard still counts its orders as saved.

## A date whose output PDFs were removed

A date that is not archived and holds none of its live batches' outputs (group PDFs and summary PDFs) had
its output PDFs removed. Nothing is stored to say so.

- **Archive page**: *Outputs removed* in grey when it holds no output PDF at all; *Output PDFs only* gives
  it no tick until it holds one again.
- **Day screen**: a muted line *Output PDFs removed: Open and Print write them again from the label PDFs.*
  and no **⚠ missing** marks. Everything else works as on any date. **Open** and **Print** on a group PDF,
  summary PDF or reprint write it again and check it first
  ([reprint › A missing output](reprint.md#a-missing-output)).
- **Search**: **Open** on an order whose group PDF is not there shows its label PDF at the order's first
  page.
- **Check data**: its records are checked against the label PDFs; a group PDF that is not there is not
  compared ([verification](verification.md#what-it-checks-when-labels-are-read-again)).
