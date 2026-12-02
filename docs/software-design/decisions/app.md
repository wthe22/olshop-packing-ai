# Decisions: app — sources, data and checks

D-APP-1 to D-APP-12, D-APP-32, D-APP-33 and D-APP-39. The app's features are in [app-features.md](app-features.md).

## D-APP-1 — PDFium reads, copies and writes the PDFs

**Decision.** PDFium reads the text of a page with its positions, copies pages unchanged into the group PDFs
and writes the summary PDF. It does not check them (D-APP-12).

**Why.** On the sample downloads it read the Order ID on every page and gave the same slip lines as an
independent reading; copied pages render with no pixel difference; reading 601 pages takes 1.6 s. Its
written files embed whole fonts (about 1.4 MB); they print the same, and the size is accepted.

**Applies to.** [architecture](../app/architecture.md), [summary PDF](../labels/summary-pdf.md).

## D-APP-3 — Data carries an X.Y schema version; no migration

**Decision.** Every TOML file and `orders.csv` carry `schema` as an `X.Y` version, starting at
`1.0`. The schema version is not the app version: app `v0.2` writes `1.0`, and a schema change raises the app
version. A copy reads every version of its own major and passes over what it does not know (D-APP-34).
Data of an older major is not read and not changed (D-APP-27: nor deleted; a separate
script copies v0.4 dates once), except by a migration the owner starts (D-APP-33). A schema is raised once
for each release the owner's data moves to, never for a development step between two (R-APP-18):
`day.toml` is `3.1`, `orders.csv` `2.1` and `order-contents.toml` `1.1` (D-APP-35, [D-APP-46](versions.md)).

**Why.** The owner's choice: the data is a working set, and the labels can be read again.

**Applies to.** [data](../data/README.md#types-versions-and-names), [conventions](../conventions.md).

## D-APP-4 — Order data comes from the label PDFs only

**Decision.** The platform's order export is not read, by the app or by any rule. Every order field comes from
the label and its packing slip; `orders.csv` is written by the app.

**Why.** The owner's choice: the export is not part of this project any more.

**Applies to.** [reading](../labels/reading.md), [filter language](../rules-file/conditions.md).

## D-APP-6 — The courier list is part of the parser file

**Decision.** The courier list and the clues that name each courier are in `parser.toml` ([D-APP-30](app-features.md)).
This replaces D-LABEL-1 (a `couriers.toml` of its own).

**Why.** The owner's choice: the couriers are part of how labels are read, with the logos and shapes the
app learns.

**Applies to.** [parser file](../rules-file/parser.md), [courier deduction](../labels/courier.md).

## D-APP-39 — A date's truth is day.toml, orders.csv and order-contents.toml

**Decision.** The three files of the owner's draft are the truth of a date, for every account, and every
decision reads them. A change writes them whole into `.partial/` with its outputs; renaming
`.partial/day.toml` over `day.toml` is the commit. They hold what is true now: no history of saves,
amends, reverts or marks is kept. `day.toml` holds the SHA-256 of the other two and of itself. It replaces
D-APP-7 (the journal) and D-APP-38 (the screens read the views).

**Why.** The owner's words (2026-11-27): the owner's design never had a journal; the only goal is that
every value is traceable to its source, the label page it was read from, not a history of every action.
The journal was an agent's reading of "ACID without a database" and added most of the data's complexity.
A rename commits as atomically as an append.

**Applies to.** [files](../data/files.md), [save](../data/save.md).

## D-APP-9 — Copies of the app share a data folder; one writes at a time

**Decision.** Several copies of the app may use one data folder at once. The data folder's `.lock` is held
with `File::try_lock` only for a write; another copy's write waits for it. A write reads the date's files
again under the lock before it decides. Each copy looks for
the others' writes each time the window gets the focus and shows them.

**Why.** The owner wants several people to work on one data folder at the same time. Two writers of one
date would overwrite each other's changes; one at a time, each deciding on the files as they are on disk,
cannot.

**Applies to.** [data › One writer](../data/README.md#one-writer), [program › Several copies](../app/program.md#several-copies).

## D-APP-10 — Inputs are stored once, by content

**Decision.** An input is kept in its date folder as `{batch} Input {pdf} {short hash}.pdf` —
`2 Input 03 61459e8a8203.pdf`: the batch whose record names it, the word *Input*, its `PdfID` on the date in
two digits, and the first 12 characters of its SHA-256 (R-APP-13). The same bytes named by a second batch are
stored again under that batch's number. `day.toml` keeps its original name, size and page count. One file
chosen twice is one input. An input whose hash no longer matches is reported, never used.

**Why.** Two downloads with one name cannot overwrite each other, the same bytes are never read twice, and an
amend, a reprint or a restore reads exactly the bytes that were verified. Sorted by name, as Explorer lists
them, a batch's inputs stand beside its outputs in the order they were first read, and the short hash is the one the summary
PDF prints beside each input.

**Applies to.** [02 Read](../workflow/02-read.md#3-choose-the-files), [04 Save](../workflow/04-save.md#11-store-the-inputs).

## D-APP-11 — Outputs are written aside, verified, committed, then moved; a lost one is restored

**Decision.** Outputs are written to `.partial/` of the date folder, verified there, then the commit,
then moved into the date folder. On open, `.partial/` goes back when it still holds `day.toml`, else forward. A lost
output is written again from the inputs and the date's files.

**Why.** A batch is saved whole or not at all even when the app stops between two steps, and an output is
reproducible, so losing one costs nothing.

**Applies to.** [04 Save](../workflow/04-save.md), [save](../data/save.md#when-a-date-opens), [reprint](../app/reprint.md#a-missing-output).

## D-APP-12 — An independent verifier checks every output

**Decision.** Crate `packing-verify`, whose only PDF library is `lopdf` and which uses none of the crates that
read and write, checks every save, reprint, missing output written again and reading of labels again by page digest, ledger and counts. It replaces D-APP-2
(the read-back with the app's own page reader).

**Why.** Correctness first, with no single point of failure: what checks an output is never the code that made
it. On 1,309 pages, every page PDFium copied kept its `lopdf` digest and every page had a digest of its own.

**Applies to.** [verification](../app/verification.md), [architecture](../app/architecture.md#who-may-use-whom).

## D-APP-32 — One flat folder per date

**Decision.** Every file of a date sits directly in its date folder: `day.toml`, `orders.csv`, `order-contents.toml`, the inputs, the
group PDFs, the summary PDF, the reprints and the summaries made on request (R-APP-12); there is no `input/`
and no `output/`. What an operation writes waits in `.partial/` of the date folder until its commit
(D-APP-11); an input is copied to `{name}.partial` beside its name and renamed. The names: `{batch} Input
{pdf} {short hash}.pdf` (D-APP-10), `{batch}-{code} {name} x{count}.pdf`, `{batch} Summary.pdf`,
`Reprint {n} x{count}.pdf` (R-APP-14, R-APP-15); a summary made on request is saved where the owner chooses
([D-UI-23](ui-screens.md)). A name `day.toml` records stays as recorded. The folders of v0.7
are not read ([D-APP-46](versions.md)).

**Why.** The owner's choice: one Explorer window shows a date's whole work, a batch's files side by side by
its number. `.partial/` keeps a save whole as before.

**Applies to.** [data](../data/README.md), [save](../data/save.md#when-a-date-opens),
[04 Save](../workflow/04-save.md), [05 After the save](../workflow/05-after-save.md),
[accounts › Data of older versions](../app/accounts.md#data-of-older-versions).

## D-APP-33 — Migrations ask first; read-only writes nothing

**Decision.** The app never migrates data on its own. A migration is a new version of a stored file (one
of an older `schema`) or data filled in from the stored PDFs. This version's only one is `day.toml` `3.0` to
`3.1`, which the window asks about at start ([D-APP-51](versions.md)). **Read-only** is offered when the data folder does not open
([D-APP-47](#d-app-47--read-only-is-offered-when-the-data-folder-does-not-open)), and writes
nothing at all in the data folder: no lock file, no rules file from the bundled copy, no recovery of a
stopped save, no batch, revert, amend, reprint, mark, reading labels again or summary; the screens do not
offer them, and the back end refuses every write. It lasts until the program starts again. Outside
read-only mode, recovery that changes no file's version stays automatic: settling `.partial/`
([save › When a date opens](../data/save.md#when-a-date-opens)). The program's own settings, kept in
`packing-app.toml` beside the program, still change in read-only mode: the theme, and **Change** of the
data folder, which opens the folder chosen as at start. The accounts, sort rules and logos are the data
folder's and do not change.

**Why.** The owner's rule: no surprises; a long migration must not look like a frozen program, and the
owner must be able to look at data without changing it.

**Applies to.** [data](../data/README.md), [save](../data/save.md#when-a-date-opens),
[01 Start](../workflow/01-start-and-open.md#1-start),
[Start screen](../ui/start.md#read-only).

## D-APP-47 — Read-only is offered when the data folder does not open

**Decision.** When the data folder cannot be opened as usual — it cannot be written, or `parser.toml` or
`config.toml` does not load — the start (and a data folder chosen later) names why and offers one button,
**Open read-only**; there is no *Try again*. Read-only is as D-APP-33 says. A screen that needs the rules
names the file that does not load. A single damaged date stays as it is: viewable, nothing written to it.

**Why.** The owner's words (2026-12-01): read-only mode stays for when some data cannot be read; trying
again is very unlikely to help, so the card offers read-only alone.

**Applies to.** [Start](../ui/start.md#a-data-folder-that-does-not-open), [program › Start](../app/program.md#start),
[01 Start](../workflow/01-start-and-open.md#1-start).

## D-APP-48 — Years of dates never hold the window

**Decision.** The app runs on a slow PC (a 2nd-generation i3 with an SSD) for years. Work that grows with
the number of dates runs off the window's thread, and what can take seconds shows its progress: the
search ([D-UI-24](ui-screens.md)), the Archive page (*Reading dates: 120 of 365*), its preview and an
account's dates. A long list is drawn in steps. Planning an archive passes over a date folder that holds
no PDF without reading its files, so *Automatic* at start costs little once the old dates are archived.
A search of every date may take long, but it shows how far it is and can be cancelled.

**Why.** The owner's words (2026-12-01): the app will be used for the long term on an old PC, and no flow
should freeze after a year of use. Measured on a year of dates (365, 257,230 orders) with the window's
CPU slowed 4×: Select all had hung, and the Archive page was blank for seconds and re-read every date.

**Applies to.** [Search](../ui/search.md), [Archive](../ui/archive.md), [archive](../app/archive.md),
[Accounts](../ui/accounts.md).
