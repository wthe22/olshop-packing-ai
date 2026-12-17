# How a date is saved

Every change to a date — a save, an amend, an undo, a reprint, a missing output made again, reading labels
again, a mark, a fix by Check data, a migration — writes the date's [files](files.md) again whole. Crate
`packing-store` owns this.

## A change

Each change is carried out in a working folder of the data folder, `working\{date}_{batch}\`
(`working\{date}\` for a change of no batch: a reprint, a missing output made again, a mark, reading labels
again, a migration). A date has one change at a time: while a working folder of it is there, every other
change of it is refused ([D-APP-56](../decisions/date-files.md)).

1. **Begin.** Make the working folder and add `started` to its `progress.txt`. Write `operation.toml`
   whole, then add `operation_written` with its SHA-256. Write `orders.csv`, `order-contents.toml` and
   `day.toml` as they will be, `day.toml` last; add `records_written`.
2. **Carry out** what `operation.toml` lists, into the working folder: an undo's input PDFs copied into
   the folder the owner chose (`copied_out`); a save's input PDFs copied in (`inputs_copied`); each output
   PDF made (`pdf_made`). Then the check ([verification](../app/verification.md)). A finding stops here:
   **Save anyway** (a save only) adds the findings to the batch and writes the three files again
   (`saved_anyway`); **Cancel** deletes the working folder. Each PDF checked adds `pdf_checked` with its
   SHA-256.
3. **Keep** the date's three files: copied into `replaced\` (`records_kept`). A date with none keeps an
   empty `day.toml` there.
4. **Set aside** the files the change takes away or replaces (an amend's and an undo's outputs and
   inputs, a PDF made again): moved into `replaced\` (`set_aside`). A file Windows refuses to move stops the
   change: the files moved go back, and the message names the file to close.
5. **Switch: rename the working `day.toml` over the date's.** Before it nothing is saved, after it the
   change is (`switched`). The date's `day.toml` must still be the one the change began from.
6. **Move in** every other file of the working folder, replacing a file of the same name; delete the
   working folder, `replaced\` with it.

Each file is written to a temporary name, `sync_all`ed and renamed into place. A rename never leaves half
a file. A mark writes only the three files, through the same steps.

### `operation.toml`

Written once at the beginning and never changed: everything the change needs, so that it alone can carry
the change out.

```
Root {
  schema: String                // "1.0"
  operation: Operation          // save | amend | undo | reprint | make_again | mark | read_again | fix | migrate
  date: Date
  batch: Option<BatchID>
  file: Option<String>          // the PDF a reprint or a make again writes
  began_from: Option<Sha256>    // the seal of the date's day.toml when it began; none: the date had none
  start_time: Datetime
  app_version: String
  save_anyway: bool
  copy_out_to: Option<Path>     // an undo: the folder its input PDFs are copied into
  remove: List<String>          // the date's files it takes away or replaces
  check: Check                  // none | batch { batch, accounts } | reprint { number, orders } | restore { file } | read_again
  records: { orders_csv, order_contents_toml, day_toml: String }   // the three files, whole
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
| `records_written` | | the three files written |
| `copied_out` | | an undo's input PDFs copied out |
| `inputs_copied` | | the input PDFs copied in |
| `pdf_made` | the file | a PDF made |
| `pdf_checked` | SHA-256, the file | a made PDF passed the check |
| `saved_anyway` | | the owner chose Save anyway |
| `records_kept` | | the date's three files copied into `replaced\` |
| `set_aside` | | the files taken away moved into `replaced\` |
| `switched` | | the switch |
| `resumed` | | Resume, before the switch: the change begins again |
| `finished` | | Resume, after the switch: the files checked, before moving in |
| `taken_out` | | Discard, after the switch: the change's files taken out |

A line cut short by a stop is ended before the next is added. A line whose code is unknown, whose fields
do not count right or whose SHA-256 is not one is not read. Nothing is decided on the steps alone: they
show the owner what was done, prove `operation.toml` whole and give each checked PDF's SHA-256.

## A change that did not finish

A working folder left by a stop is asked about at the start, before the older dates' question and before
any date opens ([start](../ui/start.md#a-change-that-did-not-finish)): **Resume** or **Discard**, every time,
whatever step it stopped at. Nothing is written before the answer. It is asked only while this copy holds
the data folder's lock, never in read-only mode.

The change **has switched** exactly when the working `day.toml` is gone and `replaced\day.toml` is there:
the first leaves only by the switch, the second is written just before it.

**Before the switch**, the date is as it was.

- **Resume** needs a whole `operation.toml`, and the date's `day.toml` still the one it began from. The
  files set aside go back, `replaced\` is deleted, the three files are written again from `operation.toml`
  (`resumed`), and the change is carried out again from step 2: an input copy kept only when its size and
  SHA-256 hold, every PDF made again and checked again. A finding asks again: **Save anyway** (a save only)
  or **Discard**.
- **Discard** puts the files set aside back and deletes the working folder; an undo's copies are deleted
  from the owner's folder, by name, never the folder's other files. It is always possible.

**After the switch**, the change is saved.

- **Resume** finishes it. `orders.csv` and `order-contents.toml` are taken from the date folder, the
  working folder or `operation.toml`, whichever has the SHA-256 the date's `day.toml` names. Each input is
  checked by its SHA-256 and copied in again from its source when it does not hold. A made PDF is moved in
  only when a `pdf_checked` line has its SHA-256; one that does not is deleted and named, and the date shows
  it missing, to be made again by **Open** or **Print** ([reprint](../app/reprint.md#a-missing-output)). Then
  `finished`, and the rest moves in. It cannot when the date's `day.toml` is damaged, or a file it names is
  nowhere to be had.
- **Discard** takes the change back: the files it brought in that replaced none move out of the date
  folder (`taken_out`), then the files it set aside and the date's three files go back, `day.toml` last. It
  cannot when a kept copy is damaged or gone. Run again after a stop, it goes on where it stopped.

A change that can be neither resumed nor discarded is passed with **Skip** and asked about again at the
next start; its date takes no change meanwhile.

## When a date opens

Opening a date writes nothing. It is read in this order:

1. **Hashes**: `orders.csv` or `order-contents.toml` that is missing beside `day.toml`, or whose SHA-256 is
   not the one `day.toml` holds (changed outside the program), is named on the [Day screen](../ui/day.md)
   with Read labels again and Read only ([D-APP-40](../decisions/date-files.md)). A changed file is only
   warned about: it is read as it is, and the next save writes it with its hash; a missing one takes no
   write until Read labels again writes it ([D-APP-68](../decisions/date-files.md)).
2. **Read** the three files. A file that does not read, a `date` that is not the folder's, or an order,
   group or content that one file names and another lacks is **damage**: the date stops with a plain message
   naming the file and line ([Messages](../ui/messages.md)); it can be viewed, nothing is written to it. It is
   never a crash, and the app never repairs it. A file changed in step 1 that does not read is damage too.
3. **Inputs**: every input of a live batch must exist in the date folder with its `hash_sha256`. One that is
   missing is reported and never used: an amend, reprint, read again or missing output that needs it stops
   with its name. One whose bytes are not its `hash_sha256`, or whose `hash_sha256` is any other text
   than a SHA-256 (a hand-made date), is warned about and used as it is ([D-APP-68](../decisions/date-files.md)).
4. **Outputs**: every output of a live batch must exist in the date folder. A missing one is shown on its
   batch card as *⚠ missing*; **Open** and **Print** write it again ([reprint](../app/reprint.md#a-missing-output)).

A date folder with none of the three files is empty: nothing is read and no file is made until its first
commit.

## Size

`orders.csv` takes about 150 bytes an order: a date of three batches and 600 orders is about 90 KB. The
start reads only the `day.toml` of this month's dates and the open date's month's, the others when needed; a search reads the `orders.csv` and `order-contents.toml` of the
dates it covers ([reprint](../app/reprint.md#reading-the-dates)).
