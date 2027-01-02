# How a date is saved

Every change to a date — a save, an amend, an undo, a missing output made again, a mark, Check data's
**Fix**, a migration — writes the date's [files](files.md) that differ from the date's, a missing one
included, and `day.toml` always, last. Crate `packing-store` owns this.

| Change | Writes |
|---|---|
| Save, amend, undo | The files that differ, `day.toml` last; the PDFs it makes or takes away |
| A mark (*Sent*, **Printed**) | `day.toml` |
| A missing output made again | The PDF; `day.toml` as it was |
| **Fix** ([21](../workflow/05-after-save.md#21-check-and-fix)) | The files that differ, `day.toml` as it was; never a PDF |
| Migration ([start](../ui/start.md#older-dates)) | All six files; `orders.csv` and `order-contents.toml` of `day.toml` 3.x taken away |

## A change

Each change is carried out in a working folder of the data folder, `working\{date}_{batch}\`
(`working\{date}\` for a change of no batch: a missing output made again, a mark, a Fix, a migration). A
date has one change at a time: while a working folder of it is there, every other change of it is refused
([D-APP-56](../decisions/date-files.md)).

1. **Begin.** Make the working folder and add `started` to its `progress.txt`. Write `operation.toml`
   whole, then add `operation_written` with its SHA-256. Write the six files as they will be, `day.toml`
   last; add `records_written`.
2. **Carry out** what `operation.toml` lists, into the working folder: an undo's input PDFs copied into
   the folder the owner chose (`copied_out`); a save's input PDFs copied in (`inputs_copied`); each output
   PDF made (`pdf_made`). Then the check ([verification](../app/verification.md)). A finding stops here:
   **Save anyway** (a save only) adds the findings to the batch and writes the files again
   (`saved_anyway`); **Cancel** deletes the working folder. A Fix's findings are noted on their batches and
   do not stop it. Each PDF checked adds `pdf_checked` with its SHA-256.
3. **Keep** the date's files: copied into `replaced\` (`records_kept`). A date with none keeps an empty
   `day.toml` there.
4. **Set aside** the files the change takes away or replaces (an amend's and an undo's outputs and
   inputs, a PDF made again, a migrated date's `orders.csv` and `order-contents.toml`): moved into
   `replaced\` (`set_aside`). A file Windows refuses to move stops the change: the files moved go back, and
   the message names the file to close. Just before step 3 each of the date's files the change writes again is
   tried the same way: one open in Excel stops the change there, named.
5. **Switch: rename the working `day.toml` over the date's.** Before it nothing is saved, after it the
   change is (`switched`). The date's files must still be the ones the change began from.
6. **Move in** every other file of the working folder, replacing a file of the same name; a date file the
   same as the date's is not moved, so one open in Excel that the change does not alter stays as it is.
7. **Reminders**, after a save, an amend and a Fix: `found_date` of [`app.toml`](README.md#apptoml) is set to
   the date for each [reminder](../ui/reminders.md#found) that is for it and whose order it prints now. The change is saved
   whether or not this can be written.
8. **Delete** the working folder, `replaced\` with it, renamed first to end in `.done`: a stop while it is
   deleted leaves no change to ask about, and the next start deletes the rest. A stop before this is finished at the next
   start, which does step 7 again.

Each file is written to a temporary name, `sync_all`ed and renamed into place. A rename never leaves half
a file.

### `operation.toml`

Written once at the beginning and never changed: everything the change needs, so that it alone can carry
the change out.

```
Root {
  schema: String                // "1.0"
  operation: Operation          // save | amend | undo | make_again | mark | fix | migrate
  date: Date
  batch: Option<BatchID>
  file: Option<String>          // the PDF a make again writes
  began_from: Option<Sha256>    // the seal of the date's day.toml when it began; none: the date had none
  began_from_checksum: Option<Sha256>  // the SHA-256 of the date's checksum.toml when it began; none: none
  start_time: Datetime
  app_version: String
  save_anyway: bool
  copy_out_to: Option<Path>     // an undo: the folder its input PDFs are copied into
  remove: List<String>          // the date's files it takes away or replaces
  check: Check                  // none | batch { batch, accounts } | restore { file } | fix
  records: { pages_csv, order_contents_csv, problems_toml, summary_toml, checksum_toml, day_toml: String }
                                // the six files, whole
  copy: List<CopyIn>            // CopyIn { file, source: Path, sha256, size }: an input PDF to copy in
  make: List<MakePdf>           // MakePdf { file, sources: List<{ date, file }>, pages: List<[source, page]> }
}                               // then the line # sha256: <hex> of the text before it
```

It is used only when its last line holds and `progress.txt` names that SHA-256: a stop while it was
written leaves one that is not used.

### `progress.txt`

One line a step, added and never rewritten: `{time}\t{code}`, then the code's fields, each after a tab.

| Code | Fields | Written |
|---|---|---|
| `started` | the operation | the working folder made |
| `operation_written` | SHA-256 of `operation.toml` | it is whole on disk |
| `records_written` | | the six files written |
| `copied_out` | | an undo's input PDFs copied out |
| `inputs_copied` | | the input PDFs copied in |
| `pdf_made` | the file | a PDF made |
| `pdf_checked` | SHA-256, the file | a made PDF passed the check |
| `saved_anyway` | | the owner chose Save anyway |
| `records_kept` | | the date's files copied into `replaced\` |
| `set_aside` | | the files taken away moved into `replaced\` |
| `switched` | | the switch |
| `resumed` | | Resume, before the switch: the change begins again |
| `finished` | | Resume, after the switch: the files checked, before moving in |
| `taken_out` | | Discard, after the switch: the change's files taken out |

A line cut short by a stop is ended before the next is added. A line whose code is unknown, whose fields
do not count right or whose SHA-256 is not one is not read. Nothing is decided on the steps alone: they
show the owner what was done, prove `operation.toml` whole and give each checked PDF's SHA-256.

## A change that did not finish

A working folder left by a stop is told of at the start, before the older dates' question and before
any date opens, and at once after an error that left it
([start](../ui/start.md#a-change-that-did-not-finish)). It is looked at only while this copy holds the data folder's lock,
never in read-only mode.

The change **has switched** exactly when the working `day.toml` is gone and `replaced\day.toml` is there:
the first leaves only by the switch, the second is written just before it.

**Before the switch**, the date's own files are as they were, but PDFs the change takes away may be set aside already, so
the date may miss them; **after it**, files may still wait to be moved in. So the window names the change on every screen until it is
answered ([start](../ui/start.md#a-change-that-did-not-finish)).

- **View** of a save or an amend puts the files set aside back and reads the labels again from the PDFs `operation.toml`
  names, by their SHA-256; the working folder stays until the answer. **Yes** cancels it and saves from the Sort
  screen.
- **Yes** on any other needs a whole `operation.toml`, and the date's `day.toml` and `checksum.toml` still the ones
  it began from. The files set aside go back, `replaced\` is deleted, the six files are written again from
  `operation.toml`
  (`resumed`), and the change is carried out again from step 2: an input copy kept only when its size and
  SHA-256 hold, every PDF made again and checked again. A finding cancels it.
- **No** (**Discard** on Check data) puts the files set aside back and deletes the working folder; an undo's copies are deleted
  from the owner's folder, by name, never the folder's other files. It is always possible.

**After the switch**, the change is saved.

- The program finishes it on its own. Each file of the change but `day.toml` is left in the date folder when it is
  already the text `operation.toml` holds, else taken from the working folder or written from
  `operation.toml`. Each input is checked by its SHA-256 and copied in again from its source when it does
  not hold. A made PDF is moved in only when a `pdf_checked` line has its SHA-256; one that does not is
  deleted and named, and the date shows it missing, to be made again by **Open** or **Print**
  ([search](../app/search.md#a-missing-output)). Then `finished`, and the rest moves in. It cannot without a
  whole `operation.toml`, or when the date's `day.toml` is damaged.
- **Discard** on Check data, when it cannot be finished, takes the change back: the files it brought in that replaced none move out of the date
  folder (`taken_out`), then the files it set aside and the date's files go back, `day.toml` last. It
  cannot when the kept `day.toml` is damaged. Run again after a stop, it goes on where it stopped.

A change that can be neither resumed nor discarded, which takes two damaged files, leaves the data folder to be viewed
only, until it is restored from a backup copy.

## When a date opens

Opening a date writes nothing. It is read in this order:

1. **Hashes**: `day.toml` whose seal does not hold, a file whose SHA-256 is not the one `checksum.toml`
   holds, or one of the five beside `day.toml` missing, is named on the [Day screen](../ui/day.md)
   ([D-APP-68](../decisions/date-files.md)). A changed file, or `summary.toml` or `checksum.toml` missing,
   is only warned about: it is read as it is, and the next change writes it again. `label-pages.csv`,
   `order-contents.csv` or `problems.toml` missing refuses every change of the date until it is back
   ([D-APP-71](../decisions/date-files.md#d-app-71--a-date-is-six-files-fix-puts-values-right-and-never-what-was-printed)).
2. **Read** the files. A file that does not read (one that is not UTF-8 text included), a `date` that is not
   the folder's, a `day.toml` of 3.x (until it is migrated), a gap in `label-pages.csv`, a problem type this copy does
   not know, or a content, input or group PDF that one file names and another lacks is **damage**: the date
   stops with a plain message naming the file and line ([Messages](../ui/messages.md)); it can be viewed,
   nothing is written to it. It is never a crash, and the app never repairs it. A `day.toml` missing beside
   the other files is damage too.
3. **Inputs**: every input of a live batch must exist in the date folder with its `sha256`. One that is
   missing is reported and never used: an amend, a Check or a missing output that needs it stops with its
   name. One whose bytes are not its `sha256`, or whose `sha256` is any other text than a SHA-256 (a
   hand-made date), is warned about and used as it is ([D-APP-68](../decisions/date-files.md)).
4. **Outputs**: every output of a live batch must exist in the date folder. A missing one is shown on its
   batch card as *⚠ missing*; **Open** and **Print** write it again ([search](../app/search.md#a-missing-output)).

A date folder with none of the six files is empty: nothing is read and no file is made until its first
commit.

## Size

`label-pages.csv` takes about 120 bytes a page: a date of three batches and 600 orders is about 75 KB. The start
reads only the `day.toml` and `summary.toml` of this month's dates and the open date's month's, the others
when needed; a search reads the files of the dates it covers ([search](../app/search.md#reading-the-dates)).
