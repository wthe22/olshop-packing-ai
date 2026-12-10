# Start

What the app asks before the Day screen, in the order of [program › Start](../app/program.md#start).

## The data folder (first start)

When `packing-app.toml` is missing beside the program, or names no data folder:

```
┌────────────────────────────────────────────────────────────────────────────────────────┐
│  ◈ Packing v0.10.0-alpha.1                                                              │
│  Where should Packing keep its data?                                                   │
│  The labels, group PDFs and summary PDFs are kept there, one folder per date.          │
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
│  It can be opened read-only: everything can be looked at, and nothing is written.      │
│                                                                  [ Open read-only ]    │
└────────────────────────────────────────────────────────────────────────────────────────┘
```

**Open read-only** opens the Day screen in read-only mode; it is the only way into it. A screen that needs the
rules (the Day screen, Search) names the file that does not load in its error line.

## Older dates

When the data folder opens, and a date's `day.toml` was saved by an older version of this X
([D-APP-51](../decisions/versions.md)): the first line of each `day.toml` names a lower Y than this copy
writes. The same card appears when Settings › **Change** chooses such a folder. No date opens before the
answer, and nothing is written.

```
┌────────────────────────────────────────────────────────────────────────────────────────┐
│  ◈ Packing v0.10.0-alpha.1                                                             │
│  Some dates are in an older format                                                     │
│  2 dates were saved by an older version. Migrate them to make them compatible with     │
│  this version.                                                                         │
│  Note: after migrating, older versions of Packing may not be able to open or change    │
│  them.                                                                                 │
│  Details ⌄                                                                             │
│                                                                                        │
│  Details opened:                                                                       │
│  ┌────────────────────────────────────────────────────────────────────────────────┐    │
│  │ WHAT CHANGES                                                                   │    │
│  │ Added the shop names of each input PDF                                         │    │
│  │ DATES                                                                          │    │
│  │ Wed, 7 Oct 2026                                                      3.0 → 3.1 │    │
│  │ Thu, 8 Oct 2026                                                      3.0 → 3.1 │    │
│  └────────────────────────────────────────────────────────────────────────────────┘    │
│                                                       [ Open read-only ]  [ Migrate ]  │
└────────────────────────────────────────────────────────────────────────────────────────┘
```

- **Closed at first**: a line why, and a general note, muted; what changes and the dates are behind
  **Details**, as under a stopped read, closed each time the card opens. The owner reads the question
  without versions or file names ([D-APP-51](../decisions/versions.md)).
- **Details**: *What changes*, a plain line per change that each `day.toml` schema above the oldest date's
  brought, named by what it gives (`3.1`: *Added the shop names of each input PDF*); then *Dates*, each
  date as the Day screen names it with its schema now and the one it becomes (*3.0 → 3.1*). The box
  scrolls when long.
- **Migrate** writes the dates again one after the other, each as an ordinary commit under the data
  folder's lock, on its own thread, the card showing *Migrating dates: 12 of 300*. Both buttons wait.
  When every date is done, the Day screen opens as at any start.
- **A date that cannot be migrated** (damaged, a file changed outside the program, another copy writing)
  stays as it was. The card then says *2 dates could not be migrated and stay as they are* and opens
  **Details**, each date with its reason in red; **Migrate** tries again, **Open read-only** opens every
  date as it is.
- **Open read-only** opens the data folder read-only ([below](#read-only)): the dates are looked at in the
  older format, their inputs' shops taken from their orders, and nothing is written.
- The question is asked at every start until no date is of an older schema.

## Read-only

The title bar shows a red *Read-only* mark beside the version, and the Day screen shows the line *Read-only:
this copy changes nothing in the data folder.* under its title. Nothing in the data folder is written: no lock file, no `.partial/` settled,
no date file, no `parser.toml` or `config.toml` written from the bundled copies. What would write is not offered:
**+ New batch**, **Amend**, **Revert**, **Read labels again**, **Accept**, **Print**, the *Sent* and **Printed** marks, the summaries
made on request, **Reprint** and the ticks that choose its orders, the Accounts screen's changes, and the Sort
rules screen's changes (its groups take no input; its switch shows the rule's state). The **Printed** tick shows
its state and cannot be clicked. **Open**, Search, the panel and the Day screen of any date work as usual; a
write asked for anyway is refused with the same line. It lasts until the program starts again. The theme and
Settings › **Change** still work: they write `packing-app.toml` beside the program, not the data folder
([D-APP-33](../decisions/app.md)); a folder chosen there opens as at start.

## No first account

The start asks no name: the Day screen of today opens. The first read of labels asks which account each shop
belongs to ([New batch › The shop prompt](new-batch.md#the-shop-prompt)), and accounts can be made ahead on
the [Accounts](accounts.md) screen.

## The rules files

A `parser.toml` or `config.toml` that does not parse is [a data folder that does not open](#a-data-folder-that-does-not-open). A
sort rule whose filter has an error opens the [Sort rules](sort-rules.md) screen on that rule before the Day
screen.
