# Settings

One page over the current screen, full width: four groups of rows, each row the setting at the left (its
name and a line under it) and its control at the right, then the table *Version support*.

```
┌ Settings ──────────────────────────────────────────────────────────────────────────── [×] ┐
│ APPEARANCE                                                                                │
│ ┌───────────────────────────────────────────────────────────────────────────────────────┐ │
│ │ Theme                                                     [☀ Light][☾ Dark][▭ System] │ │
│ │ Light, dark, or the same as Windows.                                                  │ │
│ └───────────────────────────────────────────────────────────────────────────────────────┘ │
│ DATA                                                                                      │
│ │ Data folder  C:\Packing\packing-data                                  [Open] [Change] │ │
│ │ Delete output PDFs of dates older than [ 30 ] days                         [Off] [On] │ │
│ │ Done each time Packing starts. The input PDFs and the orders stay: Open and Print     │ │
│ │ make an output PDF again.                                                             │ │
│ │ Check data                                                                     [View] │ │
│ COURIERS                                                                                  │
│ │ J&T Express                                                                  [Change] │ │
│ │ J[XY]\d{10}                                                                           │ │
│ │ Gojek                                                                        [Change] │ │
│ │ Read after Kode Pengambilan                                                           │ │
│ │ …, a row each courier of parser.toml                                                  │ │
│ │ A label's courier is named when its logo and its tracking ID both fit.          [Add] │ │
│ ABOUT                                                                                     │
│ │ ◈ Packing v0.10.0-alpha.12 — Sorts the day's input PDFs into group PDFs to print      │ │
│ │ Version v0.10.0-alpha.12 · Built 2026-12-10 10:52 · PDFium chromium/7881, a row each  │ │
│ │ Changelog                                                            [View Changelog] │ │
│ VERSION SUPPORT                                                                           │
│ │ FILE                      VERSION                         MIGRATION                   │ │
│ │ day.toml                  3.1 (v0.8.0 or later)           3.0 (v0.8.0)                │ │
│ │ orders.csv                2.1 (v0.8.0 or later)           None                        │ │
│ │ …, a row each stored file                                                             │ │
└───────────────────────────────────────────────────────────────────────────────────────────┘
```

| Group | Row | Control |
|---|---|---|
| Appearance | Theme | **Light**, **Dark** or **System** (Windows' own, the default), side by side; the chosen one raised ([D-UI-8](../decisions/ui.md)) |
| Data | Data folder | The folder of `packing-app.toml` + **Open** + **Change** |
| Data | *Delete output PDFs of dates older than [30] days*, hint *Done each time Packing starts. The input PDFs and the orders stay: Open and Print make an output PDF again.* | *Off* to begin with, the number 30. When on, each start deletes the output PDFs of the older dates ([cleanup](../app/archive.md#cleaning-up)). **On** keeps the number (at least 1), asks first when it would delete the output PDFs of any date now ([Cleanup](archive.md)'s question for output PDFs, [D-APP-57](../decisions/date-files.md)), deletes them, and writes `delete_output_pdfs_after_days` into the data folder's `config.toml`, so every PC on the data folder does the same ([config](../rules-file/config.md#deleting-old-output-pdfs)); **Off** removes it. A changed number is written when the box loses focus, asking first the same way. Read-only: not changeable |
| Data | *Check data*, *Reads each date's labels again and shows where the saved orders differ.* | **View** opens the [Check data](check-data.md) page ([D-APP-52](../decisions/date-files.md)) |
| Data | *Kept, not read*, only when there is one: each key of `packing-app.toml`, `parser.toml` or `config.toml` this version does not know, with its file and line, in a file of this version or older ([D-APP-34](../decisions/versions.md)); read each time Settings opens | — |
| Couriers | Each courier of `parser.toml`, in file order: its name, and under it its tracking-ID form, *Read after Kode Pengambilan* when it has a `tracking_caption` (the caption's own word), or *No tracking ID* when it has neither | **Change** opens the courier form ([New batch › The logo prompt](new-batch.md#the-logo-prompt)) on its name and form, with no label to fit; a courier with a form keeps one, since its logos name it only with a form. **Save** writes `parser.toml`; its code, logos and tags stay, so saved orders and sort rules keep it ([D-UI-38](../decisions/ui-screens.md)). Esc closes the form only. Read-only: not changeable |
| Couriers | *A label's courier is named when its logo and its tracking ID both fit.* | **Add** opens the courier form empty; the form may stay empty for a courier no label names by an ID. **Save** adds it after the others. Its logos come from the [logo prompt](new-batch.md#the-logo-prompt). Read-only: off |
| About | The program's name, version and what it does; then Version (`v0.10.0-alpha.12`), Built (the time the program was compiled, `2026-10-30 09:15`) and PDFium, a row each | — |
| About | *Changelog*, *What changed in each build since the last minor version.* | **View Changelog** opens [the changelog](#the-changelog) |
| Version support | A table under its own heading, as [the version support](#version-support) says | — |

There are no other settings: every other choice has one fixed default, shown where it acts
([D-APP-16](../decisions/app-features.md)). There is no log file: a date's files hold what was saved
([D-UI-2](../decisions/ui.md)). The accounts and their shops are on the [Accounts](accounts.md) screen.

**Theme** is shown at once and written into `packing-app.toml`; the OS title bar follows it.

**Change** chooses another folder and asks "Use `<folder>` for the data from now on? The data in
`<old folder>` stays where it is." It writes `packing-app.toml` (a path inside the program's folder is
written relative to it) and opens the folder as at start
([program › Start](../app/program.md#start)). A draft being prepared asks first. Nothing is moved.

## Version support

The stored files, a row each in the program's order (`day.toml`, `orders.csv`, `order-contents.toml`,
`parser.toml`, `config.toml`, `packing-app.toml`), under the column heads *File*, *Version* and *Migration*
([D-UI-32](../decisions/ui-screens.md)):

- **Version**: the schema this copy writes, `3.1`, and after it, muted, *(v0.8.0 or later)*: the version that
  raised the file's major number last, so the oldest Packing whose saved file this copy reads. It comes from
  the record in the note of `app/CHANGELOG.md`, which the tests hold to the code
  ([D-APP-49](../decisions/versions.md)); the schema from the program.
- **Migration**: the older schemas of the file this copy can migrate, oldest first, as the program says:
  `day.toml` *3.0*, which **Migrate** at the start writes again as `3.1`
  ([D-APP-51](../decisions/versions.md)); the date's other two files are written again with it. After
  each, muted, the Packing versions that saved it: *(v0.8.0)*, or a range in a test build, *(v0.8.0 –
  v0.9.0-alpha.6)*. It runs from the version that raised it (the record's line of its Y, of its X for
  `X.0`) to the build or release before the next Y's raise; the record has a line for each Y of
  `day.toml`, which the tests hold to the code. *None*,
  muted, when this copy can migrate none of the file's older schemas: `orders.csv` and
  `order-contents.toml` have had no other version in a data folder this copy reads, the three settings
  files no other, and a file of an older major is not read at all ([D-APP-34](../decisions/versions.md)).

## The version

The version of the program is `workspace.package.version` in the root `Cargo.toml`, and that is its **one
place**. The shown form is `v` + the whole version (`0.4.0` → `v0.4.0`). It appears in the window title,
the title bar of every screen and *About*, all fed from that one place.

- `app/src-tauri/tauri.conf.json` carries no `version` and no number in its window `title`; Tauri takes the
  version from `app/src-tauri/Cargo.toml`, which inherits the root's. `app/package.json`'s own
  `version` is npm's field: nothing shows it, and it is kept equal to the root's.
- The `v` + version text is made in one place in the app crate.

## The changelog

**View Changelog** opens a page of its own over Settings, *Changelog*; its close returns to Settings
([D-UI-25](../decisions/ui-screens.md)). It never opens by itself. Under the line *What changed in v0.9,
newest build first, each change under the page or output it touches.* a legend says what each tag means
(*Migration* the version before cannot open the dates it saves, *To do* a step you must take once, *New*
added, *Improved* works better, *Fixed* a fault put right, *Changed* works differently, *Removed* taken
out). Then each build of the running version's minor version is a card, newest first: its head has the
version, the date (*Tue, 8 Dec 2026*), *This version* on the running build and a red *Migration* chip on a
version the one before cannot follow. Under a marked head a red warning line with its icon says *Dates
saved by this version do not open in v0.9.0-alpha.6 or earlier.* (*in earlier versions* when the changelog
lists none before it), and under it, muted, *Copy the data folder with the version you have before you
update, and update every PC together.* A version that stops reading old data has such a line, *Data of
v0.8.0-beta.4 and older no longer opens.*, and no chip. In the card, each page or output the build changed
has a small heading (*SEARCH*, *SUMMARY PDFS*), and under it each change as a row: its kind as a coloured
tag in a column of its own (*New* green, *Improved* blue, *Fixed* the accent, *Changed* amber, *Removed*
grey), its headline in bold with an amber *To do* after it when it asks for a step, and its detail under it
in smaller muted words; a file's name is set as code. The builds of earlier minor versions are not shown: after
a release, only the release entries are. The text is `app/CHANGELOG.md`, built into the program
([D-APP-49](../decisions/versions.md)).
