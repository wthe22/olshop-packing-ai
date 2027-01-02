# Start

What the app asks before the Day screen, in the order of [program › Start](../app/program.md#start).

## The data folder (first start)

When `packing-app.toml` is missing beside the program, or names no data folder:

```
┌────────────────────────────────────────────────────────────────────────────────────────┐
│  ◈ Packing v0.13                                                                       │
│  Where should the data be kept?                                                   │
│  Input and output PDFs are kept there, one folder per date.                            │
│  ┌ 🗀 Next to the program ─────────────────────────────────────────────────────────┐   │
│  │   D:\Packing\packing-data                                                      │   │
│  └─────────────────────────────────────────────────────────────────────────────────┘   │
│                                       [ Choose another folder ]  [ Use this folder ]   │
└────────────────────────────────────────────────────────────────────────────────────────┘
```

- Both questions of a first start are a card in the middle of the window, under the program's name and
  version.
- **Use this folder** writes `data_dir = "packing-data"` (beside the program, so the folder can be copied whole).
- **Choose another folder** writes the chosen path, relative when it is inside the program's folder.
- A folder that cannot be written (e.g. under `Program Files`) is refused with the reason.
- `parser.toml` and `config.toml` are written into the folder from the bundled copies when they are
  missing: the couriers and their clues in `parser.toml`, and a `config.toml` with no account and no sort rule (a
  batch then uses the built-in `default`, one group that takes every order) ([rules files](../rules-file/README.md)). A data folder that has them keeps them.

## A data folder that does not open

When the data folder cannot be opened as usual: it is not there (moved, renamed, a drive not connected; it is
never made again, empty, in its old place), it cannot be written (its `.lock` file does not open), or
`parser.toml` or `config.toml` does not load or cannot be written from its bundled copy
([D-APP-47](../decisions/app.md)). Choosing another data folder (the start's **Choose a folder**, Settings ›
**Change**) does the same for that folder.

```
┌────────────────────────────────────────────────────────────────────────────────────────┐
│  ◈ Packing v0.9.0-alpha.4                                                               │
│  The data folder cannot be opened                                                      │
│  config.toml, line 3, column 1: expected a table name                                  │
│  Open in Read-only to view the data without changing it.                               │
│                                                               [ Open in Read-only ]    │
└────────────────────────────────────────────────────────────────────────────────────────┘
```

A folder that is not there has no data to view, so its card has **Choose another folder** in place of **Open in
Read-only** and its line: *D:\Packing\packing-data was not found. If it was moved or renamed, choose it where it is
now. If its drive is not connected, connect the drive and start the app again.* The folder chosen opens as at a first
start. When it goes while the app runs, the next change is refused: *The data folder
D:\Packing\packing-data was not found, so nothing was changed. Put it back or connect its drive, then try again.*

**Open in Read-only** opens the Day screen in read-only mode; the two other questions of the start offer it too. A screen that needs the
rules (the Day screen, Search) names the file that does not load in its error line.

## A change that did not finish

When the data folder opens and `working\` holds a change that did not finish
([save](../data/save.md#a-change-that-did-not-finish), [D-APP-56](../decisions/date-files.md)): one card a
change, oldest first, before the older dates' card and before any date opens; and at once after an error that left
one, so a second one never comes on top of it. It is told of only while this copy can take the data folder's lock,
never in read-only mode. What is asked is asked on the operation's own screen, which then goes on as always.

```
┌────────────────────────────────────────────────────────────────────────────────────────┐
│  ◈ Packing v0.13                                                                       │
│  ⚠ An unexpected error occurred                                                        │
│  Saving batch 5 of Mon, 23 Nov 2026 was interrupted. View batch to check and           │
│  complete the operation.                                                               │
│                                               [ Open in Read-only ]  [ View Batch ]    │
└────────────────────────────────────────────────────────────────────────────────────────┘
```

| How it was left | What the window does |
|---|---|
| **Interrupted** before it was saved | The card above. **View** opens the operation's screen, and asks there: *Saving batch 5 of Mon, 23 Nov 2026 was interrupted. Try again?* **Yes**, **No** |
| **Nothing was changed yet**, or an input PDF of the save is gone or changed | *An unexpected error occurred. Batch 5 of Mon, 23 Nov 2026 was not saved. No changes were made. Please save the batch again.* **OK** |
| **Saved already**, its files only to be moved in | It is finished without a question; the date opens with *Batch 5 was saved.* When a program holds a file of it open, the card shows with why, and **View** tries again |
| **Not as Packing left it**: its `operation.toml` or the date's files were changed | *Data was changed outside the app or damaged. Check data of Mon, 23 Nov 2026 to find the problem.* **Open in Read-only**, **Check Data** |

- **View Batch** (named after what it opens; **View** below for all of them) opens, and **Yes** does:

| Operation | View opens | Yes |
|---|---|---|
| Save, amend | the [Sort](sort.md) screen, the labels read again, with the plan, the copies and the values typed as they were left. A group unticked for the batch is not listed | the same as **Save batch** |
| Revert, a PDF made again, a mark | the date (**View Date** where no batch is named) | carries it out again |
| **Fix** | [Check data](check-data.md), by **Check Data** | carries it out again, then checks the date |
| Migration, by **Continue** | stays on the card | carries it out again |

- **No** cancels the operation: its date is as it was before, and the screen stays.
- **Check Data** opens the data folder read-only and [Check data](check-data.md) over the date, which is checked as it is. The
  page asks above its dates: *Saving batch 5 of Mon, 23 Nov 2026 was interrupted, and the operation data is
  incomplete or corrupted. Discard will cancel this operation. Batch 5 will not be saved.*; or *… and data was changed
  outside Packing.* **Discard** ends read-only and checks the date again. With the backup of the date damaged too it says in red
  *… and both the operation data and the backup are corrupted. The data can no longer be fixed automatically. A technical
  fix is needed.*, with no button: the only emergency of these.
- **Open in Read-only** opens the data folder [read-only](#read-only) and leaves the change as it is; its date opens. Until it
  is answered the bar says beside the version *Saving batch 5 was interrupted* with **View Batch** of the card, and so does the
  head of every screen that opens over it, as Search, Stats and the summaries count that date too. The card's
  sentence is on hover. A tampered one says *Data was changed outside the app or damaged* with **Check Data**. It adds no
  row, so nothing moves.
- An operation carried out again whose PDFs do not pass the check is cancelled, and the error line says what was found. A PDF
  it could not prove whole is left out: *1 PDF could not be checked and was left out. It will be created again
  when you open or print it.*
- A refusal (a file open in another program) shows in red on the card, which stays.

## Older dates

When the data folder opens, and a date's `day.toml` was saved by an older version
([D-APP-51](../decisions/versions.md)): the first line of each `day.toml` names 3.x, or a lower Y of 4 than
this copy writes; or when its `parser.toml` is of schema 1.x, from before v0.10.0-alpha.16
([D-APP-64](../decisions/app.md)), or its `config.toml` of schema 1.x or 2.x, from before v0.13.0-alpha.14
([config](../rules-file/config.md#versions)). The same card appears when Settings › **Change** chooses such
a folder. No date opens before the answer, and nothing is written. Its title and line name what is asked
about: *Some dates are in an older format* (*1 date is in an older format*), *The parse rules are in an older
format* (*The parse rules were saved by an older version. Migrate them …*), *The sort rules are in an older
format*, *The parse rules and the sort rules are in an older format*, or with dates too *Some files are in an
older format* (*The parse rules and 2 dates were saved …*, *The parse rules, the sort rules and 2 dates were
saved …*).

```
┌────────────────────────────────────────────────────────────────────────────────────────┐
│  ◈ Packing v0.13                                                                       │
│  Some files are in an older format                                                     │
│  The sort rules and 2 dates were saved by an older version. Migrate them to use them   │
│  in this version.                                                                      │
│  Older versions may not be able to use them afterwards.                                │
│  Details ⌄                                                                             │
│                                                                                        │
│  Details opened:                                                                       │
│  ┌────────────────────────────────────────────────────────────────────────────────┐    │
│  │ WHAT CHANGES                                                                   │    │
│  │ The sort rules are written in a new format. Orders still go to the same        │    │
│  │ groups.                                                                        │    │
│  │ The old config.toml is kept as config 2.0.toml                                 │    │
│  │ In each date, the sort rules are written in the new format too, and pages.csv  │    │
│  │ is renamed to label-pages.csv                                                  │    │
│  │ RULES FILES                                                                    │    │
│  │ config.toml                                                          2.0 → 3.0 │    │
│  │ DATES                                                                          │    │
│  │ Wed, 7 Oct 2026                                                      4.0 → 4.1 │    │
│  │ Thu, 8 Oct 2026                                                      4.0 → 4.1 │    │
│  └────────────────────────────────────────────────────────────────────────────────┘    │
│                                                    [ Open in Read-only ]  [ Migrate ]  │
└────────────────────────────────────────────────────────────────────────────────────────┘
```

- **Closed at first**: a line why, and a general note, muted; what changes and the dates are behind
  **Details**, as under a stopped read, closed each time the card opens. The owner reads the question
  without versions or file names ([D-APP-51](../decisions/versions.md)).
- **Details**: *What changes*, a plain line per change that each `day.toml` schema above the oldest date's
  brought, named by what it gives (`3.1`: *The shop names of each input PDF are added*; `4.1`: *In each date, the sort
  rules are written in the new format too, and pages.csv is renamed to label-pages.csv*); for the parse rules
  *Each courier's logos, tracking ID and keywords become a label profile named Default* and *The old
  parser.toml is kept as parser 1.0.toml*; for the sort rules *The sort rules are written in a new format.
  Orders still go to the same groups.* and *The old config.toml is kept as config 2.0.toml*, from 1.0 also *The Delete
  output PDFs setting moves to app.toml*. Then *Rules files*, a row each,
  `parser.toml` with *1.0 → 2.0* or `config.toml` with *2.0 → 3.0*; then *Dates*, each date as the Day screen names it with
  its schema now and the one it becomes (*4.0 → 4.1*). The box scrolls when long.
- **Migrate** first keeps the old `parser.toml` beside it as `parser 1.0.toml` and writes the 2.0 file;
  then the same for `config.toml`, kept as `config 2.0.toml` and written as 3.0; the Delete output PDFs number of one of
  1.x is written into `app.toml` before it ([config](../rules-file/config.md#versions));
  a backup takes another free name when that one is taken and never overwrites. Then it writes the dates
  again one after the other, each as an ordinary commit under the data folder's lock, on its own thread,
  the card showing *Migrating dates: 12 of 300*. Both buttons wait. When everything is done, the Day screen
  opens as at any start.
- **A date of 4.0** needs no input PDF: its sort rules are written in the new words, its label order's renamed fields with
  them, and `label-pages.csv` takes the place of `pages.csv`, in one commit. Nothing else of it changes
  ([files](../data/files.md#daytoml)).
- **A date of 3.x** is written as six files
  ([D-APP-71](../decisions/date-files.md#d-app-71--a-date-is-six-files-fix-puts-values-right-and-never-what-was-printed)):
  every value saved or typed is kept, and its stored inputs are read only for what 3.x never held (a value
  saved empty, the pages of a batch in no copy, the problems), as [21](../workflow/05-after-save.md#21-check-and-fix)
  reads them. A batch one of whose inputs is missing is migrated from its files alone: its pages 3.x does
  not cover get their rows, in no group and with no problem. When the rules or the PDF library cannot be
  loaded, every date is migrated from its files alone. `orders.csv` and `order-contents.toml` are taken
  away; a 3.x left-out reason becomes the row's problem, and its reprints are dropped
  ([D-APP-69](../decisions/app-features.md#d-app-69--no-reprints)).
- **A date that cannot be migrated** (damaged, `orders.csv` or `order-contents.toml` missing, an input of another page
  count, another copy writing) stays as it was. The card then says *2 dates could not be migrated and stay
  as they are* and opens **Details**, each date with its reason in red; **Migrate** tries again, **Open
  read-only** opens every date as it is. A rules file whose new form fails a check stays as it is, with
  *The parse rules could not be migrated and stay as they are.* (or *The sort rules …*) and the reason on
  its row.
- **Open in Read-only** opens the data folder read-only ([below](#read-only)): a date of a lower Y of 4 is
  looked at in its format; a date of 3.x is not read and shows as damage naming its format; the rules files
  are read as their new form in memory; nothing is written.
- The question is asked at every start until no date is of an older schema, `parser.toml` is 2.x and
  `config.toml` 3.x.

## Read-only

The title bar shows a red *Read-only* mark beside the version, and the Day screen shows the line *Read-only:
the data can be viewed but not changed.* under its title. Nothing in the data folder is written: no lock file, no change that did not finish asked about,
no date file, no `parser.toml` or `config.toml` written from the bundled copies. What would write is not offered:
**+ New batch**, **Amend**, **Revert**, Check data's **Fix**, **Print**, the *Sent* and **Printed** marks, the summaries
made on request, the Shops page's changes, the [Reminders](reminders.md)
page's changes, and the Sort rules screen's changes (its groups take no input; its switch shows the rule's state). The **Printed** tick shows
its state and cannot be clicked. **Open**, Search, the panel and the Day screen of any date work as usual; a
write asked for anyway is refused with the same line. It lasts until the app starts again. The theme and
Settings › **Change** still work: they write `packing-app.toml` beside the program, not the data folder
([D-APP-33](../decisions/app.md)); a folder chosen there opens as at start.

## No first account

The start asks no name: the Day screen of today opens. The first read of labels asks which account each shop
belongs to ([New batch › The shop prompt](new-batch.md#the-shop-prompt)), and accounts can be made ahead on
the [Shops](shops.md) page.

## The rules files

A `parser.toml`, `config.toml` or `app.toml` that does not parse is [a data folder that does not open](#a-data-folder-that-does-not-open). A
sort rule whose filter has an error opens the [Sort rules](sort-rules.md) screen on that rule before the Day
screen.
