# Data

Where the app keeps what it knows. The rules that fill the files are in [../workflow/](../workflow/README.md).

| File | Content |
|---|---|
| [files.md](files.md) | `day.toml`, `label-pages.csv`, `order-contents.csv`, `problems.toml`, `summary.toml`, `checksum.toml`: the truth of a date and their fields |
| [save.md](save.md) | How a change is carried out and committed, a change that did not finish, and what is checked when a date opens |

## The files

```
Packing.exe
pdfium.dll
packing-app.toml          where the data folder is, the theme
packing-data\             the data folder (its name is the owner's choice)
  parser.toml             how labels are read: couriers, courier clues
  config.toml             the accounts, the sort rules
  app.toml                deleting old output PDFs on its own, the reminders
  2026-10-07\ …           one folder per date, every file of the date directly in it:
    day.toml              what the owner did: inputs, sort rules, batches, group PDFs, marks
    label-pages.csv       a row for every page of every input
    order-contents.csv    the items of each order content
    problems.toml         what to take note of, by page
    summary.toml          every count, kept for speed
    checksum.toml         the SHA-256 of label-pages.csv, order-contents.csv and problems.toml
    2 Input 03 61459e8a8203.pdf   an input of batch 2
    2-A Sepatu x12.pdf    a group PDF of batch 2
  working\               a change being carried out, until it is done
    2026-10-07_2\         a change of batch 2 of that date; 2026-10-07\: of no batch
      operation.toml      the change, whole, written once
      progress.txt        its steps so far
      replaced\           the date's files, and the files it takes away, until it is done
```

- `packing-app.toml` (beside the program): the program's own preferences, nothing that touches the data.
  Written at the first start ([Start](../ui/start.md)), by Settings › **Change** and **Theme**; each write
  keeps the other values.
- A setting that touches the data goes into the data folder's [`app.toml`](#apptoml), one that only touches
  the program into `packing-app.toml` ([D-APP-74](../decisions/reminders.md)).
- `parser.toml` and `config.toml` (in the data folder): the owner's rules
  ([rules files](../rules-file/README.md)). Written from the copies bundled in the program when missing;
  from then on they are the owner's. They travel with the data folder, so a copy on another PC that uses
  the same data folder shares them ([D-APP-30](../decisions/app-features.md)).

```
Root {
  schema: String // X.Y version, starts at 1.0
  data_dir: Path // absolute, or relative to the program's folder
  theme: Theme   // system (missing: system) | light | dark ([D-UI-8](../decisions/ui.md))
}
```
A date folder holds the work of one date for every account ([accounts](../app/accounts.md)); batch numbers
run through a date. A date folder has no subfolder ([D-APP-32](../decisions/app.md)); a file other than the
six that `day.toml` does not name is the owner's. A change is carried out in `working\` and moved into the date folder when it is done
([save](save.md)).

## `app.toml`

What the app keeps in the data folder of itself, apart from the rules the owner edits
([D-APP-74](../decisions/reminders.md)): a setting on the data, and the [reminders](../ui/reminders.md).

```toml
schema = "1.0"
delete_output_pdfs_after_days = 31

[[reminders]]
order_id = "580000000000000001"
create_time = "2026-10-06T14:26:00+07:00"
notes = "Buyer wants black, not pink. Check before packing."
found_date = "2026-10-07"

[[reminders]]
order_id = "580000000000000014"
create_time = "2026-10-07T09:10:00+07:00"
notes = "Add bubble wrap, the last one arrived broken."
```

```
Root {
  schema: String // "1.0"
  delete_output_pdfs_after_days: Option<u16> // at least 1; missing: off
  reminders: List<Reminder> // in the order they were added; missing: none
}

Reminder {
  order_id: String // unique, spaces around it and upper or lower case not counted
  // when it was added; the reminder is for that date and the 7 after it; missing: made by 0.11.0-alpha.10,
  // for every date
  create_time: Option<Datetime>
  notes: String // one line, may be empty
  found_date: Option<Date> // the date whose live batch prints the order; missing: not found
}
```

- Each start deletes the output PDFs of the dates older than `delete_output_pdfs_after_days`; their input
  PDFs and orders stay ([cleanup](../app/archive.md#cleaning-up)). Settings writes and removes it; 0 is an
  error at its place.
- Missing, the setting is off and there is no reminder. It is written first when there is something to keep.
- It is written whole, under the data folder's lock, read again under it first: two copies never lose each
  other's line. Keys this version does not know are kept.
- One that does not read (edited by hand) stops the start as `config.toml` does
  ([start](../ui/start.md#the-rules-files)). One of a newer X does not: the setting and the reminders are not
  used, and Settings and the Reminders page say so. Neither is ever written over.

## What is truth, and what is derived

| File | Kind | Written | Read for |
|---|---|---|---|
| `day.toml`, `label-pages.csv`, `order-contents.csv`, `problems.toml` | **Truth** | Each that differs, at every commit ([save](save.md)) | Every decision, the screens, the owner and other programs |
| `summary.toml` | Counts kept for speed | Every commit that changes them | The panel's count of a date's labels, Stats |
| `checksum.toml` | Hashes | Every commit that changes `label-pages.csv`, `order-contents.csv` or `problems.toml` | Naming a file changed outside the program |
| `{batch} Input {pdf} {short hash}.pdf` | Inputs | Copied into the working folder at save, moved in after the switch; taken out by an undo | Reading, amend, Check data's **Check** and **Fix**, the migration, a missing output, the verifier |
| The group PDFs | Outputs | Made in the working folder, verified, moved in after the switch | Printing |
| `parser.toml` | The owner's parser rules | The owner, the logo prompt | Reading labels; a saved batch keeps what it used |
| `config.toml` | The accounts and the sort rules | The owner, the Sort rules screen, the Shops page, the shop prompt | Planning, and an order's account when it is shown ([accounts](../app/accounts.md#the-account-of-an-order)); a saved batch keeps its own copy of the rule it used |
| `app.toml` | A setting and the reminders | Settings, the Reminders page, and each change that prints an order a reminder names ([04 Save](../workflow/04-save.md#15-move-the-rest-in)) | The cleanup at start; the Reminders, Sort and Day screens |
| `packing-app.toml` (beside the program) | Preferences | First start, Settings | Finding the data folder; the theme |

`parser.toml` and `config.toml` are inputs to a read, like the label files: nothing saved is decided by
them after the save. Every value is traceable to the label page it was read from; the history of what was
done to it is not kept.

Every saved fact has one home in the date's files; `summary.toml` and a row's `batch_id` are copies kept
for speed, written by every change from the files they are counted from. An output is reproducible from the
inputs and the date's files ([search](../app/search.md)).

## One writer

Several copies of the app may use the data folder at once ([program › Several copies](../app/program.md#several-copies)).
The data folder holds `.lock`, locked with `File::try_lock` only while a copy writes: a commit with the files
it moves, Resume or Discard of a change that did not finish, a summary made on request, a write of `parser.toml`,
`config.toml` or `app.toml`. The copy that holds it writes its computer name, process and the time into `.lock-holder`
(Windows refuses to read a locked file, so the holder is written beside it). Another copy's write waits for
the lock, a minute at most, then names the holder ([Messages](../ui/messages.md)).

Reading needs no lock. A copy finds another's commit by the seal on `day.toml`'s last line and reads the
date again, and a hand edit of another of the date's files by its SHA-256 differing from what it read; a
write reads it again under the lock before it decides. A date opened while another copy holds the
lock is opened for viewing only — a working folder is that copy's — and opened again once the lock is free.

## Types, versions and names

- `Date` is `2026-10-07`, `Time` is `14:26`, `Datetime` is ISO 8601 with the UTC offset
  (`2026-10-07T14:26:00+07:00`). A `*_time` field is a `Datetime`.
- `PdfID: u8` (an input of the date), `BatchID: u8` (1, 2, 3, … within the date),
  `OrderContentID: u16` and `RuleID: u8`. `CourierCode` is `Courier.code` of `parser.toml`. `Sha256` is 64
  hex digits in lower case; `Path` a file name in the date folder.
- Every TOML file and CSV file (its last column's header, `schema:1.1`) carry `schema` as an `X.Y`
  version, starting at `1.0`. The schema version is not the app version: `day.toml` `4.1`; `label-pages.csv` and
  `summary.toml` `1.1`; `order-contents.csv`, `problems.toml`, `checksum.toml`, `app.toml` and `packing-app.toml`
  `1.0`; `parser.toml` `2.0` and `config.toml` `3.0` ([D-APP-3](../decisions/app.md), [D-APP-62](../decisions/app.md)).
- **A copy reads every version of its own X** and passes over what it does not know: a key, a field, a
  column. A change an older copy of the same X can pass over keeps X; one that needs another way of reading
  or changes what data means raises X. A file of a higher X is not read: the copy says it was saved
  by a newer version of the app. A file of a lower X is not read by the app ([D-APP-46](../decisions/versions.md)), but for a
  `day.toml` of 3.x and a `parser.toml` or `config.toml` of 1.x, which the start's **Migrate** writes as
  this copy does ([start](../ui/start.md#older-dates)).
- **Nothing is lost** but by an action meant to remove it: a copy writes no date whose files hold a key or a
  column it does not know, nor any file of a newer Y; such a date opens for viewing only, and the Day screen
  says why ([D-APP-34](../decisions/versions.md)).
- **Default file names** use only letters, digits, space, `-` and `_`. Any other character becomes a space,
  repeated spaces become one, the ends are trimmed, and a name is cut at 100 characters. The owner may
  still change an output's name before saving; such a name must be a valid Windows file name and unique in
  the batch (upper and lower case count as the same).
- Page numbers count from 1 within their PDF.
