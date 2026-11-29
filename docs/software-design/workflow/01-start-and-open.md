# Steps 1–2: start, and open a date

## 1. Start

1. **Data folder.** Read `packing-app.toml` beside the program; `data_dir` is absolute or relative to
   the program's folder. Missing: the [Start](../ui/start.md) screen asks once (**Use `Packing\packing-data`** or
   **Choose a folder**) and writes the file.
2. **Dates of an older Packing.** Find, reading only, the dates whose folder still holds `journal.jsonl`.
   If there is any, the [Start](../ui/start.md#dates-of-an-older-packing) screen asks before any date opens:
   **Open** or **Open read-only**. The app converts nothing: the owner runs `tools/migrate-journal.py convert`
   with Packing closed ([D-APP-45](../decisions/date-files.md)). Choosing another data folder asks the same.
   - **Open**: the steps below run as usual; each of those dates opens read-only, showing only the line
     that names the script.
   - **Open read-only**: the steps below run without writing. No lock is taken, a missing rules file is read
     from its bundled copy, and every date opens for viewing only ([D-APP-33](../decisions/app.md)).
3. **Writable.** Open `{data_dir}/.lock`: a folder that cannot be written stops here. Another copy of the
   app using the folder is no stop; the lock is taken only for a write ([data](../data/README.md#one-writer)).
4. **Rules.** Read `parser.toml` and `config.toml` of the data folder; a missing one is written from the
   bundled copy. Run their checks ([rules files](../rules-file/README.md#loading)).
5. **Older data.** If the data folder holds data of v0.1 or v0.4, or date folders of v0.7 (with `input/`
   or `output/`), the Day screen will say so; nothing of it is read, changed or deleted ([accounts](../app/accounts.md#data-of-older-versions)).
6. **Accounts.** Read `accounts` of `config.toml` ([accounts](../app/accounts.md#the-accounts-file));
   none is no stop: the first read asks.
7. **Search index.** Read the `orders.csv` and `order-contents.toml` of every date on its own thread ([reprint](../app/reprint.md#the-search-index)).

**Stops:** `parser.toml` or `config.toml` that does not parse (its name, line and column); a data folder that cannot be
written.

**Check:** is today the right date to open on?

## 2. Open a date

Today's date (the PC's date) at start; another from the [panel](../ui/panel.md). A date folder that still
holds `journal.jsonl` is read-only and nothing of it is read ([D-APP-45](../decisions/date-files.md)).
Any other, in this order ([save › When a date opens](../data/save.md#when-a-date-opens)):

1. **`.partial/`** settled: back when it holds `day.toml`, else forward.
2. **Hashes** of `orders.csv` and `order-contents.toml` compared with `day.toml`; a changed or missing one
   is named ([D-APP-40](../decisions/date-files.md)).
3. **Read** `day.toml`, `orders.csv` and `order-contents.toml`. The result: the live batches with their
   orders, groups, files, Sent times and printed ticks; the inputs table; the reprints; the next batch number
   (highest live + 1) and the next `PdfID` (highest held + 1).
4. **Inputs**: SHA-256 of every input of a live batch, compared with `hash_sha256`.
5. **Outputs**: each output of a live batch exists; a missing one is marked *⚠ missing*.

A date folder with none of the three files is empty: nothing is read and no file is made until its first
commit.

Step 1 writes: it runs only while this copy holds the data folder's lock, taken if no other copy writes.
While another copy writes, the date opens for viewing only and opens again once it is done. An open date is
opened again whenever the seal on `day.toml`'s last line changed: another copy committed to it
([program › Several copies](../app/program.md#several-copies)). In read-only mode step 1 never runs.

**Stops:** damage — a file that does not read, a `date` that is not the folder's, an order, group or content
that one file names and another lacks. The date opens for viewing only, with the file and line named; the app
writes nothing to it and repairs nothing.

**Warnings:** an input missing or changed (named; an amend, reprint, read again or missing output that
needs it stops); an output missing (*⚠ missing* on its card; **Open** and **Print** write it again).

**Keeps:** I6, I7, I8, I9, I10 — every decision below is taken from these files.

**Check:** should a damaged date also block work on other dates? (It does not.)
