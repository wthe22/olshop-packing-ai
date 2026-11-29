# Start

What the app asks before the Day screen, in the order of [program › Start](../app/program.md#start).

## The data folder (first start)

When `packing-app.toml` is missing beside the program, or names no data folder:

```
┌────────────────────────────────────────────────────────────────────────────────────────┐
│  ◈ Packing v0.8.0-beta.5                                                               │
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

## Dates of an older Packing

When a date of the data folder still holds `journal.jsonl` (the format of v0.8.0-beta.4 and older), before
any date opens. The app converts nothing: the owner runs `tools/migrate-journal.py convert` with Packing
closed ([D-APP-45](../decisions/date-files.md)). Choosing another data folder (the start's **Choose a
folder**, Settings › **Change**) asks the same about that folder.

```
┌────────────────────────────────────────────────────────────────────────────────────────┐
│  ◈ Packing v0.8.0-beta.5                                                               │
│  Dates of an older Packing                                                             │
│  3 dates are in the format of v0.8.0-beta.4 and older. Close Packing and run           │
│  tools/migrate-journal.py convert on the data folder; until then they are read-only.   │
│                                                       [ Open read-only ]  [ Open ]     │
└────────────────────────────────────────────────────────────────────────────────────────┘
```

- **Open** opens the data folder as usual; each of those dates is read-only and its Day screen shows one
  line naming the script ([messages › Opening](messages.md)).
- **Open read-only** opens the Day screen in read-only mode. It is the only way into it.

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

A `parser.toml` or `config.toml` that does not parse stops here with its file, line and column and
**Open folder**. A
sort rule whose filter has an error opens the [Sort rules](sort-rules.md) screen on that rule before the Day
screen.
