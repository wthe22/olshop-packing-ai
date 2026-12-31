# Cleanup

A date kept with as little storage as possible ([D-APP-43](../decisions/date-files.md),
[D-APP-55](../decisions/date-files.md)). **Cleanup** deletes the PDFs of a date's records and nothing else.
The page is [Cleanup](../ui/archive.md); the file is still `archive.md`, and the code keeps the old word.

## Known PDFs only

A cleanup deletes only the PDFs the date's records name:

- **Input PDFs**: the stored inputs `day.toml` names by number and fingerprint, live batches' or not.
- **Output PDFs**: the live batches' group PDFs.

Every other file stays and counts under *Other*: backups, copies, summaries saved by hand, old summary PDFs
(a summary PDF in a date folder is not a thing any more, [summary PDF](../labels/summary-pdf.md)). The date's six
[files](../data/files.md) always stay.

- **Delete All PDFs**: every known input and output PDF.
- **Delete Output PDFs**: every known output PDF; the input PDFs stay, so each can be made again. A date with an
  input PDF of a saved batch missing keeps its output PDFs.

## Which date was cleaned up

Nothing is stored. The app looks in the folder:

- no live input PDF left: **All PDFs deleted**;
- live input PDFs there but no known output PDF: **Output PDFs deleted** (Cleanup page only).

A date with some input PDFs missing is not cleaned up: it shows the missing input
([Messages](../ui/messages.md)). Today is never cleaned up, by hand or on its own.

## Cleaning up

- **By hand**: ticked dates on the [Cleanup](../ui/archive.md) page, asked first
  ([D-APP-55](../decisions/date-files.md)). A date with any known PDF has a tick; **Delete Output PDFs** acts
  on the ticked dates that hold a known output PDF.
- **On its own**: when Settings' *Delete output PDFs of dates older than [31] days* is enabled, every older
  date (counted from today) that still holds a known output PDF loses its output PDFs at each start
  ([01 Start](../workflow/01-start-and-open.md#1-start)), without a question and with the same progress
  dialog ([D-APP-57](../decisions/date-files.md)). Its input PDFs stay, so it is a date with output PDFs
  deleted (below); an output PDF that **Open** or **Print** made again goes at the next start. The number is
  `delete_output_pdfs_after_days` of the data folder's `app.toml`
  ([data](../data/README.md#apptoml)); missing: off. A date folder that holds no
  PDF but its stored input PDFs is passed over without reading its files ([D-APP-48](../decisions/app.md)).
- **How**: under the data folder's lock ([One writer](../data/README.md#one-writer)), date by date, oldest
  first: the outputs first, the inputs last, so a date that stops half way can be cleaned again. A file
  Windows refuses to delete (open in a viewer) is left and named; the rest go on, but the inputs of the date's saved
  batches, which stay with it, so the date keeps its tick and can be cleaned again. More than one date shows
  its progress.
- A date with a change that did not finish, with no live batch, damaged, or opened read-only is not cleaned. Read-only mode
  cleans nothing.

## A date with all PDFs deleted

- **Panel**: its row is muted with the mark; tooltip *All PDFs of this date were deleted* ([panel](../ui/panel.md)).
- **Day screen**: each batch card keeps its groups, counts, order contents, Sent times, printed ticks,
  warnings and **Left out**. Every output PDF row says *PDF deleted* with no button;
  **Amend**, **Revert** and **+ New batch** are not shown. **Day summary** and the summaries still work: they
  are read from the date's files.
- **Search**: its orders are found and shown; the mark is shown on them, and
  they have no **Open**; the trace names the input and pages they came from. Tooltip *All PDFs of this date were deleted*.
- **Check data**: *All PDFs deleted*: nothing to read.
- The already-saved guard still counts its orders as saved.

## A date with Output PDFs deleted

Its input PDFs are there, so everything works. The Day screen shows each gone output PDF by the table in
[Day](../ui/day.md): greyed **Print** and **Open** that make it again
([search › A missing output](search.md#a-missing-output)), *⚠ missing* only where an input PDF it is made
from is gone or changed. Search's **Open** on an order whose group PDF is not there shows its input PDF at the
order's first page. Check data compares only the group PDFs still in the folder
([verification](verification.md#what-it-checks-at-a-fix)).
