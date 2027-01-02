# Steps 1–2: start, and open a date

## 1. Start

1. **Data folder.** Read `packing-app.toml` beside the program; `data_dir` is absolute or relative to
   the program's folder. Missing: the [Start](../ui/start.md) screen asks once (**Use `Packing\packing-data`** or
   **Choose a folder**) and writes the file.
2. **Read-only.** When step 3 or 4 fails, the [Start](../ui/start.md#a-data-folder-that-does-not-open)
   screen names why and offers **Open in Read-only**, or **Choose another folder** when the folder is not there
   ([D-APP-47](../decisions/app.md)); choosing another data
   folder does the same. Read-only, the steps below run without writing: no lock is taken, no rules file is
   written, and every date opens for viewing only ([D-APP-33](../decisions/app.md)).
3. **Writable.** Open `{data_dir}/.lock`: a folder that cannot be written stops here. Another copy of the
   app using the folder is no stop; the lock is taken only for a write ([data](../data/README.md#one-writer)).
4. **Rules.** Read `parser.toml` and `config.toml` of the data folder; a missing one is written from the
   bundled copy, and one of an older format is read as its new form in memory until **Migrate** writes it. Run their
   checks ([rules files](../rules-file/README.md#loading)). Read [`app.toml`](../data/README.md#apptoml) when
   it is there.
5. **A change that did not finish.** Each change left in `working\` is told of, before any date opens
   and before the older dates' question; one saved already is finished
   ([start](../ui/start.md#a-change-that-did-not-finish), [save](../data/save.md#a-change-that-did-not-finish)).
   Only while this copy can take the lock; never in read-only mode.
6. **Older data.** If the data folder holds data of v0.1 or v0.4, the Day screen will say so; nothing of it is read, changed or deleted ([accounts](../app/accounts.md#data-of-older-versions)).
7. **Accounts.** Read `accounts` of `config.toml` ([accounts](../app/accounts.md#the-accounts-file));
   none is no stop: the first read asks.
8. **Each date's summary.** Read the `day.toml` and `summary.toml` of each date of this month and of the open
   date's month, on its own thread; the other dates when needed ([search](../app/search.md#reading-the-dates)).

**Stops:** `parser.toml`, `config.toml` or `app.toml` that does not parse (its name, line and column); a data folder that is
not there or cannot be written. Each offers what step 2 says.

**Check:** is today the right date to open on?

**Past midnight** the program follows the PC's date while it stays open: the new day is today, and the date open is
*yesterday* from then on, so a new batch there asks first. The open date is not changed by itself, as work on it may
still be going on.

## 2. Open a date

Today's date (the PC's date) at start; another from the [panel](../ui/panel.md), in this order ([save › When a date opens](../data/save.md#when-a-date-opens)):

1. **Hashes**: `day.toml`'s seal, and `label-pages.csv`, `order-contents.csv` and `problems.toml` against
   `checksum.toml`; a changed or missing file is named ([D-APP-68](../decisions/date-files.md)).
2. **Read** `day.toml`, `label-pages.csv`, `order-contents.csv` and `problems.toml`. The result: the live batches
   with their orders, groups, files, Sent times and printed ticks; the inputs table; the next batch number
   (highest live + 1) and the next `PdfID` (highest held + 1).
3. **Inputs**: SHA-256 of every input of a live batch, compared with its `sha256`.
4. **Outputs**: each output of a live batch exists; a missing one is marked *⚠ missing*.

A date folder with none of the six files is empty: nothing is read and no file is made until its first
commit.

Step 1 writes: it runs only while this copy holds the data folder's lock, taken if no other copy writes.
While another copy writes, the date opens for viewing only and opens again once it is done. An open date is
opened again whenever the seal on `day.toml`'s last line changed: another copy committed to it
([program › Several copies](../app/program.md#several-copies)). In read-only mode step 1 never runs.

**Stops:** damage — a file that does not read, a `date` that is not the folder's, a `day.toml` of 3.x not yet
migrated, a gap in `label-pages.csv`, an input, group or content that one file names and another lacks. The date
opens for viewing only, with the file and line named; the app writes nothing to it and repairs nothing.
`label-pages.csv`, `order-contents.csv` or `problems.toml` missing: named, and every change of the date is refused
until it is back ([D-APP-71](../decisions/date-files.md#d-app-71--a-date-is-six-files-fix-puts-values-right-and-never-what-was-printed)).

**Warnings:** an input missing (named; an amend, a Check or a missing output that needs it
stops) or changed (named, and used as it is, [D-APP-68](../decisions/date-files.md)); a date file changed
outside the program (read as it is), or `summary.toml` or `checksum.toml` missing (the next change writes it);
an output missing (*⚠ missing* on its card; **Open** and **Print** write it again).

**Keeps:** I6, I7, I8, I9, I10 — every decision below is taken from these files.

**Check:** should a damaged date also block work on other dates? (It does not.)
