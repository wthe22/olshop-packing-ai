# Settings

One page over the current screen, full width: three groups of rows, each row the setting at the left (its
name and a line under it) and its control at the right.

```
┌ Settings ──────────────────────────────────────────────────────────────────────────── [×] ┐
│ APPEARANCE                                                                                │
│ ┌───────────────────────────────────────────────────────────────────────────────────────┐ │
│ │ Theme                                                    [☀ Light][☾ Dark][▭ System] │ │
│ │ Light, dark, or the same as Windows.                                                  │ │
│ └───────────────────────────────────────────────────────────────────────────────────────┘ │
│ DATA                                                                                      │
│ │ Data folder  C:Packingpacking-data                             [Open] [Change]     │ │
│ │ Archive dates older than [ 60 ] days                          [Off] [On]       │ │
│ ABOUT                                                                                     │
│ │ ◈ Packing v0.9.0-alpha.11 — Sorts the day's label PDFs into group PDFs to print      │ │
│ │ Version v0.9.0-alpha.11 · PDFium chromium/7881 · day.toml schema 3.1 · …, one row each  │ │
│ │ Changelog                                                       [View Changelog]      │ │
└───────────────────────────────────────────────────────────────────────────────────────────┘
```

| Group | Row | Control |
|---|---|---|
| Appearance | Theme | **Light**, **Dark** or **System** (Windows' own, the default), side by side; the chosen one raised ([D-UI-8](../decisions/ui.md)) |
| Data | Data folder | The folder of `packing-app.toml` + **Open** + **Change** |
| Data | *Archive dates older than [60] days* | *Off* to begin with. **On** keeps the number (at least 1), asks first when it would archive any date now ([Archive](archive.md)'s question), archives those, and writes `archive_after_days` into `packing-app.toml`; **Off** removes it. A changed number is written when the box loses focus, asking first the same way. Read-only: not changeable |
| Data | *Kept, not read*, only when there is one: each key of `packing-app.toml`, `parser.toml` or `config.toml` this version does not know, with its file and line, in a file of this version or older ([D-APP-34](../decisions/versions.md)); read each time Settings opens | — |
| About | The program's name, version and what it does; then Version (`v0.9.0-alpha.11`), Built (the time the program was compiled, `2026-10-30 09:15`), PDFium, and the schema this copy writes of each stored file, one row each: *day.toml schema* `3.1`, *orders.csv schema* `2.1`, *order-contents.toml schema* `1.1`, *parser.toml schema* `1.0`, *config.toml schema* `1.0`, *packing-app.toml schema* `1.0` ([data](../data/README.md#types-versions-and-names)) | — |
| About | *Changelog*, *What changed in each build since the last minor version.* | **View Changelog** opens [the changelog](#the-changelog) |

There are no other settings: every other choice has one fixed default, shown where it acts
([D-APP-16](../decisions/app-features.md)). There is no log file: a date's files hold what was saved
([D-UI-2](../decisions/ui.md)). The accounts and their shops are on the [Accounts](accounts.md) screen.

**Theme** is shown at once and written into `packing-app.toml`; the OS title bar follows it.

**Change** chooses another folder and asks "Use `<folder>` for the data from now on? The data in
`<old folder>` stays where it is." It writes `packing-app.toml` (a path inside the program's folder is
written relative to it) and opens the folder as at start
([program › Start](../app/program.md#start)). A draft being prepared asks first. Nothing is moved.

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
([D-UI-25](../decisions/ui-screens.md)). It never opens by itself. Under the line *The builds of v0.9,
newest first.* each build of the running version's minor version is a group: its version and date as the
group's head (`v0.9.0-alpha.4 2026-12-02`) with the build's tags, each once with how many of its changes
carry it (*Improved* *UI 2*), then one row per change, its tags after its words. A tag says what a change is
(*New*, *Improved*, *Bug fix*), where (*UI*, *Backend*, *Data*), and *Breaking* when the owner must do
something or works differently; *Breaking* is red, *New* green, *Data* amber, the rest the quiet chip. The
builds of earlier minor versions are not shown. The text is `app/CHANGELOG.md`, built into the program
([D-APP-49](../decisions/versions.md)).
