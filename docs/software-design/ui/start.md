# Start

What the app asks before the Day screen, in the order of [program › Start](../app/program.md#start).

## The data folder (first start)

When `packing-app.toml` is missing beside the program, or names no data folder:

```
┌────────────────────────────────────────────────────────────────────────────────────────┐
│  ◈ Packing v0.13                                                                       │
│  Where should Packing keep its data?                                                   │
│  The input PDFs and group PDFs are kept there, one folder per date.                    │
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

When the data folder cannot be opened as usual: it cannot be written (its `.lock` file does not open), or
`parser.toml` or `config.toml` does not load or cannot be written from its bundled copy
([D-APP-47](../decisions/app.md)). Choosing another data folder (the start's **Choose a folder**, Settings ›
**Change**) does the same for that folder.

```
┌────────────────────────────────────────────────────────────────────────────────────────┐
│  ◈ Packing v0.9.0-alpha.4                                                               │
│  The data folder cannot be opened                                                      │
│  config.toml: line 3, col 1: expected a table name                                     │
│  Open it as read-only to view the data without changing it.                            │
│                                                               [ Open in Read-only ]    │
└────────────────────────────────────────────────────────────────────────────────────────┘
```

**Open in Read-only** opens the Day screen in read-only mode; the two other questions of the start offer it too. A screen that needs the
rules (the Day screen, Search) names the file that does not load in its error line.

## A change that did not finish

When the data folder opens and `working\` holds a change that did not finish
([save](../data/save.md#a-change-that-did-not-finish), [D-APP-56](../decisions/date-files.md)): one card a
change, oldest first, before the older dates' card and before any date opens; and at once after an error that left
one, so a second one never comes on top of it. Nothing is written before the
answer. It is asked only while this copy can take the data folder's lock, never in read-only mode.

```
┌────────────────────────────────────────────────────────────────────────────────────────┐
│  ◈ Packing v0.13                                                                       │
│  Unsaved changes due to an error                                                       │
│  Unexpected error occurred while saving batch 5 of Mon, 23 Nov 2026.                   │
│  Data of this date may be incomplete or inconsistent.                                  │
│  Resume Operation will finish the operation. Discard will restore this date to its     │
│  previous state.                                                                       │
│  Details ⌄                                                                             │
│                                                                                        │
│  Details opened:                                                                       │
│  ┌────────────────────────────────────────────────────────────────────────────────┐    │
│  │ FOLDER                                                                         │    │
│  │ working\2026-11-23_5                                                           │    │
│  │ STEPS DONE                                                                     │    │
│  │ 2026-11-23 07:23:00 started save                                               │    │
│  │ 2026-11-23 07:23:01 records_written                                            │    │
│  └────────────────────────────────────────────────────────────────────────────────┘    │
│                       [ Discard ]  [ Open in Read-only ]  [ Resume Operation ]         │
└────────────────────────────────────────────────────────────────────────────────────────┘
```

- **The line** under the title says what the change was doing, from its `operation.toml`, after *Unexpected error occurred
  while*: *saving batch 5 of …*, *amending batch 5 of …*, *reverting batch 5 of …*, *creating 1-A Sepatu x2.pdf
  of … again*, *marking a PDF of …*, *fixing …*, *migrating …*; *changing …* when `operation.toml` cannot be used.
- **Then the state of the date and what to do.** What Packing cannot cause itself is warned in red, *Data tampering or disk
  corruption was detected.*, in place of *Data of this date may be incomplete or inconsistent.*

| State | It says | Buttons |
|---|---|---|
| Usual | Resume Operation will finish the operation. Discard will restore this date to its previous state. | **Discard**, **Open in Read-only**, **Resume Operation** |
| Stopped before `operation.toml` was whole | Nothing was changed. After you discard the operation, it can safely be done again. | **Discard**, **Open in Read-only** |
| `operation.toml` damaged since (red) | The operation file is damaged, so the operation cannot be resumed. Discard will restore this date to its previous state. | **Discard**, **Open in Read-only** |
| The date's files changed since (red) | The files of this date were changed outside Packing, so the operation cannot be resumed. Discard and Check Data will discard the operation, keep the outside changes, and check this date for errors. | **Open in Read-only**, **Discard and Check Data**: the date opens with Check data over it; when a file of it cannot be read, the date alone, which names the file |
| The kept `day.toml` damaged (red) | The backup of this date is damaged, so the operation cannot be undone. The only safe action is to resume. | **Open in Read-only**, **Resume Operation** |
| Both damaged (red) | The backup and the operation file are both damaged. The data can only be viewed. To make changes again, restore the data folder from a backup copy. | **Open in Read-only** |

- **Details**, closed each time the card opens: the working folder and the steps `progress.txt` holds,
  each with its date and time, its code and the file of a PDF step; a SHA-256 is not shown.
- **Resume Operation** opens the date's Day screen and carries the change out over it, with the save's own progress
  dialog; a **Fix** opens Check data after it, and a migration stays on the card. A PDF it could not prove whole is left
  out, and the Day screen says so: *1 PDF could not be checked and was left out. Make it again from the date.*
- **A finding** of the check on resume opens the dialog of a save ([Sort › Saving](sort.md#saving)) over the date, with
  **Save anyway** (a save or an amend), **Discard** and **Open in Read-only**, and what the first two do in its line. A green line on the date says it is
  done: *The operation was completed.*, *The operation was discarded.*
- **Discard** gives the change up, puts the date back as it was and opens it.
- **Open in Read-only** opens the data folder [read-only](#read-only) and leaves the change as it is; its date opens. Until it is
  answered an amber line stands on top of the window and under the head of every screen that opens over it, as Search,
  Stats and the summaries count that date too: *Data of Mon, 23 Nov 2026 may be incomplete or inconsistent due to an
  error.* **Resolve Error**, which opens the card again. Resuming or discarding ends read-only.
- A refusal (a file open in another program) shows in red under the buttons; the card stays.

## Older dates

When the data folder opens, and a date's `day.toml` was saved by an older version
([D-APP-51](../decisions/versions.md)): the first line of each `day.toml` names 3.x, or a lower Y of 4 than
this copy writes; or when its `parser.toml` is of schema 1.x, from before v0.10.0-alpha.16
([D-APP-64](../decisions/app.md)), or its `config.toml` of schema 1.x, from before v0.11.0-alpha.4
([config](../rules-file/config.md#versions)). The same card appears when Settings › **Change** chooses such
a folder. No date opens before the answer, and nothing is written. Its title and line name what is asked
about: *Some dates are in an older format*, *The parse rules are in an older format* (*The parse rules were
saved by an older version. Migrate them …*), *The sort rules are in an older format*, *The parse rules and
the sort rules are in an older format*, or with dates too *Some files are in an older format* (*The parse
rules and 2 dates were saved …*).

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
│  │ The sort rules are written in the new format: what they do stays the same      │    │
│  │ What Delete output PDFs is set to moves to app.toml                            │    │
│  │ The old file is kept as config 1.0.toml                                        │    │
│  │ RULES FILES                                                                    │    │
│  │ config.toml                                                          1.0 → 2.0 │    │
│  │ DATES                                                                          │    │
│  │ Wed, 7 Oct 2026                                                      3.2 → 4.0 │    │
│  │ Thu, 8 Oct 2026                                                      3.2 → 4.0 │    │
│  └────────────────────────────────────────────────────────────────────────────────┘    │
│                                                    [ Open in Read-only ]  [ Migrate ]  │
└────────────────────────────────────────────────────────────────────────────────────────┘
```

- **Closed at first**: a line why, and a general note, muted; what changes and the dates are behind
  **Details**, as under a stopped read, closed each time the card opens. The owner reads the question
  without versions or file names ([D-APP-51](../decisions/versions.md)).
- **Details**: *What changes*, a plain line per change that each `day.toml` schema above the oldest date's
  brought, named by what it gives (`3.1`: *Added the shop names of each input PDF*); for the parse rules
  *Each courier's logos, tracking ID and words become a label profile named Default* and *The old file is
  kept as parser 1.0.toml*; for the sort rules *The sort rules are written in the new format: what they do
  stays the same*, *What Delete output PDFs is set to moves to app.toml* and *The old file is kept as config
  1.0.toml*. Then *Rules files*, a row each,
  `parser.toml` or `config.toml` with *1.0 → 2.0*; then *Dates*, each date as the Day screen names it with
  its schema now and the one it becomes (*3.2 → 4.0*). The box scrolls when long.
- **Migrate** first keeps the old `parser.toml` beside it as `parser 1.0.toml` and writes the 2.0 file;
  then the same for `config.toml`, kept as `config 1.0.toml`, its Delete output PDFs number written into
  `app.toml` before it ([config](../rules-file/config.md#versions));
  a backup takes another free name when that one is taken and never overwrites. Then it writes the dates
  again one after the other, each as an ordinary commit under the data folder's lock, on its own thread,
  the card showing *Migrating dates: 12 of 300*. Both buttons wait. When everything is done, the Day screen
  opens as at any start.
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
  read-only** opens every date as it is. A rules file whose 2.0 form fails a check stays as it is, with
  *The parse rules could not be migrated and stay as they are.* (or *The sort rules …*) and the reason on
  its row.
- **Open in Read-only** opens the data folder read-only ([below](#read-only)): a date of a lower Y of 4 is
  looked at in its format; a date of 3.x is not read and shows as damage naming its schema; the rules files
  are read as their 2.0 form in memory; nothing is written.
- The question is asked at every start until no date is of an older schema and `parser.toml` and
  `config.toml` are 2.x.

## Read-only

The title bar shows a red *Read-only* mark beside the version, and the Day screen shows the line *Read-only:
the data can be viewed but not changed.* under its title. Nothing in the data folder is written: no lock file, no change that did not finish asked about,
no date file, no `parser.toml` or `config.toml` written from the bundled copies. What would write is not offered:
**+ New batch**, **Amend**, **Revert**, Check data's **Fix**, **Print**, the *Sent* and **Printed** marks, the summaries
made on request, the Shops page's changes, the [Reminders](reminders.md)
page's changes, and the Sort rules screen's changes (its groups take no input; its switch shows the rule's state). The **Printed** tick shows
its state and cannot be clicked. **Open**, Search, the panel and the Day screen of any date work as usual; a
write asked for anyway is refused with the same line. It lasts until Packing starts again. The theme and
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
