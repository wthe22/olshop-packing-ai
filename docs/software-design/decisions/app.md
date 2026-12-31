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

## D-APP-4 — Order data comes from the input PDFs only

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

**Changed by [D-APP-71](date-files.md#d-app-71--a-date-is-six-files-fix-puts-values-right-and-never-what-was-printed):** a date is six files, the hashes in `checksum.toml`.

**Decision.** The three files of the owner's draft are the truth of a date, for every account, and every
decision reads them. A change writes them whole into its working folder with its outputs; renaming
the working `day.toml` over `day.toml` is the switch ([D-APP-56](date-files.md)). They hold what is true now: no history of saves,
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

**Applies to.** [02 Read](../workflow/02-read.md#3-choose-the-files), [04 Save](../workflow/04-save.md#11-begin-and-store-the-inputs).

## D-APP-11 — Outputs are written aside, verified, committed, then moved; a lost one is restored

**Decision.** *(Its reprint parts are gone: [D-APP-69](app-features.md#d-app-69--no-reprints).)* Outputs are made in the change's working folder, verified there, then the switch, then
moved into the date folder. A change that did not finish is asked about at the next start
([D-APP-56](date-files.md)). A lost output is written again from the inputs and the date's files.

**Why.** A batch is saved whole or not at all even when the app stops between two steps, and an output is
reproducible, so losing one costs nothing.

**Applies to.** [04 Save](../workflow/04-save.md), [save](../data/save.md#a-change), [search](../app/search.md#a-missing-output).

## D-APP-12 — An independent verifier checks every output

**Decision.** *(Its reprint parts are gone: [D-APP-69](app-features.md#d-app-69--no-reprints).)* Crate `packing-verify`, whose only PDF library is `lopdf` and which uses none of the crates that
read and write, checks every save, reprint, missing output written again and reading of labels again by page digest, ledger and counts. It replaces D-APP-2
(the read-back with the app's own page reader).

**Why.** Correctness first, with no single point of failure: what checks an output is never the code that made
it. On 1,309 pages, every page PDFium copied kept its `lopdf` digest and every page had a digest of its own.

**Applies to.** [verification](../app/verification.md), [architecture](../app/architecture.md#who-may-use-whom).

## D-APP-32 — One flat folder per date

**Decision.** *(Its reprint parts are gone: [D-APP-69](app-features.md#d-app-69--no-reprints).)* Every file of a date sits directly in its date folder: `day.toml`, `orders.csv`, `order-contents.toml`, the inputs, the
group PDFs, the summary PDF, the reprints and the summaries made on request (R-APP-12); there is no `input/`
and no `output/`. What a change writes waits in its working folder of the data folder until the switch
(D-APP-11, [D-APP-56](date-files.md)). The names: `{batch} Input
{pdf} {short hash}.pdf` (D-APP-10), `{batch}-{code} {name} x{count}.pdf`, `{batch} Summary.pdf`,
`Reprint {n} x{count}.pdf` (R-APP-14, R-APP-15); a summary made on request is saved where the owner chooses
([D-UI-23](ui-screens.md)). A name `day.toml` records stays as recorded. The folders of v0.7
are not read ([D-APP-46](versions.md)).

**Why.** The owner's choice: one Explorer window shows a date's whole work, a batch's files side by side by
its number. The working folder keeps a change whole.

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
read-only mode, a change that did not finish is asked about at start, never resumed on its own
([D-APP-56](date-files.md)). The program's own settings, kept in
`packing-app.toml` beside the program, still change in read-only mode: the theme, and **Change** of the
data folder, which opens the folder chosen as at start. The accounts, sort rules and logos are the data
folder's and do not change.

**Why.** The owner's rule: no surprises; a long migration must not look like a frozen program, and the
owner must be able to look at data without changing it.

**Applies to.** [data](../data/README.md), [save](../data/save.md#when-a-date-opens),
[01 Start](../workflow/01-start-and-open.md#1-start),
[Start screen](../ui/start.md#read-only).

## D-APP-47 — Read-only is offered when the data folder does not open

**Decision.** When the data folder cannot be opened as usual — it is not there, it cannot be written, or `parser.toml` or
`config.toml` does not load — the start (and a data folder chosen later) names why and offers one button,
**Open in Read-only**, or **Choose another folder** when it is not there; there is no *Try again*. Read-only is as D-APP-33 says. A screen that needs the rules
names the file that does not load. A single damaged date stays as it is: viewable, nothing written to it.

**Why.** The owner's words (2026-12-01): read-only mode stays for when some data cannot be read; trying
again is very unlikely to help, so the card offers read-only alone. A folder that is not there has no data to view:
**Choose another folder** opens it where it is now (the owner's *"yes"*, 2027-01-01).

**Applies to.** [Start](../ui/start.md#a-data-folder-that-does-not-open), [program › Start](../app/program.md#start),
[01 Start](../workflow/01-start-and-open.md#1-start).

## D-APP-48 — Years of dates never hold the window

**Decision.** The app runs on a slow PC (a 2nd-generation i3 with an SSD) for years. Work that grows with
the number of dates runs off the window's thread, and what can take seconds shows its progress: the
search ([D-UI-24](ui-screens.md)), the Archive page (*Reading dates: 120 of 365*), and its
preview. A long list is drawn in steps. Planning an archive passes over a date folder that holds
no PDF without reading its files, so *Automatic* at start costs little once the old dates are archived.
A search of every date may take long, but it shows how far it is and can be cancelled.

**Why.** The owner's words (2026-12-01): the app will be used for the long term on an old PC, and no flow
should freeze after a year of use. Measured on a year of dates (365, 257,230 orders) with the window's
CPU slowed 4×: Select all had hung, and the Archive page was blank for seconds and re-read every date.

**Applies to.** [Search](../ui/search.md), [Archive](../ui/archive.md), [archive](../app/archive.md),
[Shops](../ui/shops.md).

## D-APP-59 — One page the app cannot read never stops the batch

**Decision.** The read's rule set ([outcomes](../workflow/outcomes.md)):

- **Files.** A dropped file that is no PDF is not listed. One file is listed once. A file that does not
  start as a PDF, is locked by a password or does not open, the same bytes as a listed file under another name, and an input
  of a live batch of the date are marked and grey **Read labels** until taken off. A mistake in
  `parser.toml` or `config.toml` stops the read, naming the line, with what to do.
- **Pages.** A page that cannot be placed is left out on its own, with its reason (a packing list, not a
  label, no Order ID, another order's page), and stored with the batch (`day.toml` 3.2,
  `left_out_pages`, one migration) to show on the Day card. A label of a courier no clue names starts its
  own order. A label without a packing slip, or with it on the next page, is saved with a warning.
- **Problems**, never asked during the read ([D-UI-49](ui-screens.md)): a logo no rule knows, a label page
  with no Order ID (type it, or **Add pattern** to `[order_id] forms` in `parser.toml`), an order with no
  tracking ID (type it, change its courier's form, or **New courier**), orders whose clues name no courier
  or two (pick one, or **New courier**), a shop with no account, copies that differ. Each kind's **Fix**
  asks them one at a time with **Skip** and **Close**. A value typed or picked is for this batch only:
  kept with it for **Read labels**, asked again by an amend.
- **Warnings** are counted by kind and need no fix ([D-UI-49](ui-screens.md)). Ship-by and weight not read
  are not warned: many labels print none.
- **Every order saved earlier today** no longer stops the read: those copies are left out, and **Save
  batch** of nothing is refused.

**Why.** The owner's words (2026-12-15): "order processing is time critical and should not wait until fix
to land"; then the owner's rule set, which replaced Q-APP-29, with the answers: a duplicate file greys
**Read labels**; a bad file greys it; the pages left out are on the Day card; typed IDs are always asked;
*Skip all* passes over the rest of that kind only.

**Applies to.** [02 Read](../workflow/02-read.md), [outcomes](../workflow/outcomes.md),
[New batch](../ui/new-batch.md), [Day](../ui/day.md), [Messages](../ui/messages.md),
[files](../data/files.md), [parser](../rules-file/parser.md).

## D-APP-60 — One Instant courier; the reading rules in `parser.toml`

**Decision.**

- **Instant labels.** The pickup code is the tracking ID, read after the caption `Kode Pengambilan`
  (`tracking_caption`), and the caption names the courier. Gojek is named by the `GKS` printed on its
  label (`text`); every other instant label is **Instant**. The service tag, its question and
  `instant_tags` go. Grab stays as a courier with no clue, for older orders. Its header images are the
  buying channel's strips, never asked about; a real courier logo among them that names another courier
  asks the courier question. It replaces D-LABEL-21.
- **Rules moved into `parser.toml`**: the Order ID forms (`[order_id] forms` and `captioned`), the
  ship-by captions (`[ship_by]`) and the packing-list text (`[packing_list]`). The layout stays in the
  program: the header band, the slip table, the sender, area and weight captions.
- **The owner's own `parser.toml`** is edited by hand: **Read labels** stops and shows the lines to add
  while it still holds `instant_tags` or lacks one of the new tables. `config.toml` is not checked: a sort
  rule filtering on `gojek` and `grab` needs `instant` added by hand.
- Nothing stored changes: an instant order's pickup code was already saved as its tracking ID.

**Why.** The owner (2026-12-15): instant couriers share one layout, "a new courier \[could be\]
incorrectly detected as existing ones", so merge them into one Instant courier; "kode pengambilan is a
tracking ID, just in other form of words"; more rules belong in `parser.toml`. The owner chose to edit
the files by hand. Checked against the platform's own export (46 instant orders, 26 Oct – 8 Dec 2026):
every `GKS` label was Gojek's *Instan* service, but `Sameday` labels went out by Grab, Gojek and
Anteraja, the courier often changed after printing. Read again with the new rules, the owner's 27,054
saved copies changed only in those 28 `Sameday` labels, from Grab to Instant.

**Applies to.** [parser](../rules-file/parser.md), [courier deduction](../labels/courier.md),
[reading](../labels/reading.md), [02 Read](../workflow/02-read.md), [outcomes](../workflow/outcomes.md),
[New batch](../ui/new-batch.md), [Settings](../ui/settings.md), [Check data](../ui/check-data.md).
Couriers are named by label profiles, `text` is `keywords` and `[[ship_by]]` names its date format since D-APP-62.

## D-APP-62 — Label profiles, rules in order, ship-by formats, keywords, checked rules, `parser.toml` 2.0

**Decision.**

- **Label profiles.** `[[label_profile]]` replaces `[[courier_classifier]]`: one label layout of a
  courier, with a unique `name`, its `courier_code`, its `logos`, its `tracking_id` rules and its
  `keywords`. A courier may have several; `[[couriers]]` keeps the display names. The logo prompt's
  buttons and the Parse rules page list profiles by name.
- **One logo list.** A logo is `{ hash, description }`; its hash is matched against both the image's
  bytes and its appearance, so a masked logo is written like any other. `[not_courier] logos` are the
  same entries.
- **Rules in order.** `[[order_id]]`, `[[ship_by]]` and a profile's `tracking_id` are rules tried top to
  bottom, the first that reads a value winning: an ID rule's `pattern` anywhere on the label, or right
  after its `caption`.
- **Ship-by formats.** A `[[ship_by]]` rule names its date's `format` as strptime writes it
  (`%d/%m/%Y`) and reads the date with it directly. A format that does not read a whole date is refused.
- **Keywords.** A courier's `text` is a profile's `keywords`, *Keywords* on Parse rules.
- **Descriptions.** Every logo and rule may carry a `description`, the owner's own note.
- **Off.** `enabled = false` reads the profile as if it were not written: it names nothing, its logos are
  asked about again, and the checks for a hash or keyword given twice pass it over.
- **Checked rules.** No rule can stop the program or read something else than meant: a pattern that is
  not a regex or fits an empty text, an empty or too long caption, a profile name given twice, a
  `courier_code` that names no courier, and a hash or keyword given to two couriers' profiles that are on
  (or to one and `[not_courier]`) are refused, each at its line.
- **Schema 2.0, read in every minor.** `parser.toml` goes to 2.0, once for every change since 1.0.
  `config.toml` stays 1.x. A file of 2.x is read whatever its minor: keys and tables this copy does not
  know are passed over, and an edit keeps them where they are written. A 1.x `parser.toml` is refused, at
  start and at **Read labels**, with *Rename parser.toml to keep it as a backup: Packing writes a new one when it starts*; there are no steps to convert it.

**Why.** The owner (2026-12-16) wrote the shape out: profiles with a name, ordered `[[order_id]]` and
`[[ship_by]]`, "use format", "use description everywhere", "enabled = false as if that entry doesnt
exists for testing purposes"; ship by was "defined without its form, like order id does", and "double
parsing is not good"; *Prints* was "an unintuitive term"; "make sure invalid/badly written parse rules
cant crash the program or cause unexpected behaviors"; "bump version but only once", since the owner's
live install still runs v0.10.0-alpha.10; "make sure app can read future schemas, ignoring unknown
keys or tables as long as major version is still the same"; and for the old file, "just say rename/backup
file. no need to say move out".

**Applies to.** [parser](../rules-file/parser.md), [reading](../labels/reading.md),
[courier](../labels/courier.md), [Parse rules](../ui/parse-rules.md), [New batch](../ui/new-batch.md),
[data](../data/README.md).
Since [D-APP-64](#d-app-64--a-profile-is-named-within-its-courier-default-first-parsertoml-10-migrated), a
profile's name is unique within its courier only, and a 1.x `parser.toml` is migrated at start.

## D-APP-64 — A profile is named within its courier, *Default* first; `parser.toml` 1.0 migrated

**Decision.**

- **Named within its courier.** A label profile is found by its `courier_code` and its `name`; the name is
  unique among that courier's profiles only, case ignored, so every courier may have a *Default*. A name
  given twice to one courier is refused at its line. The logo prompt's answer names both, and its buttons
  show the courier alone when it has one profile that is on, else *SPX · Hemat*.
- ***Default* first.** The bundled `parser.toml` names every profile *Default*; *New courier* makes its
  profile *Default*; a new profile of a courier with no *Default* starts with that name. Profiles already
  in the owner's file keep their names; the owner renames them by hand.
- **Still 2.0.** Names that repeat across couriers need no new schema: `parser.toml` stays 2.0, and a
  2.0 copy from before this one refuses such a file at the second name's line until it is updated.
- **1.0 migrated.** A `parser.toml` of schema 1.x is no longer refused. At start the migration question of
  [D-APP-33](#d-app-33--migrations-ask-first-read-only-writes-nothing) names it with the dates: **Migrate** keeps the old file beside
  it as `parser 1.0.toml` (another free name when that one is taken; never overwritten) and writes the 2.0
  file; **Open in Read-only** reads it converted in memory and writes nothing. Each courier clue becomes a
  profile *Default* with its logos (logos and shapes alike), tracking ID, caption and words as keywords, a
  logo's description taken from the bundled file when it has the hash; an older file's `instant_tags` are
  replaced as v0.10.0-alpha.13 asked by hand (the Instant courier and the bundled Gojek and Instant
  profiles); the Order ID forms and captions, the ship-by captions (each in the bundled format when the
  bundled file has the caption, else in both `%d/%m/%Y` and `%d-%m-%Y`, as 1.0 read them) and the
  packing-list words are carried over, the bundled rules standing in for those an older file lacks. A file
  whose conversion fails a check is left as it is and named with why.

**Why.** The owner (2026-12-16): "i also would like to name the label profile "Default" for all of them.
there's no point in using label profile name if everything it does is say the courier name." Asked how to
let names repeat, the owner chose to stay on 2.0: "prod is still at 1.0". Asked about the profiles already
named after their courier: "No, leave them". Then: "the app needs to be able to migrate from v1.0 to v2.0.
this migration feature is necessary"; asked whether to keep the old file, "Keep it".

**Applies to.** [parser](../rules-file/parser.md), [courier](../labels/courier.md),
[Parse rules](../ui/parse-rules.md), [start](../ui/start.md), [New batch](../ui/new-batch.md).

## D-APP-65 — A label the profiles that are on cannot name is tried with those that are off

**Decision.** While a label profile is off, the logo prompt, the courier question and the tracking-ID
question of a read offer **Try disabled profiles**: each profile that is off is tried alone, as if it were on, on the
labels the question asks about. None fitting is said and the question stays. Those that fit are shown in
the answers' place with **Use**, **Enable** and **Back**. **Use** gives those orders the courier and the
tracking ID it reads for this batch only, as a value typed is, and on the logo prompt passes the image over
as **I don't know** does; **Enable** switches the profile on in `parser.toml` and reads the batch again;
**Back** returns to the question to answer by hand. The Order ID question has none: a profile reads no
Order ID.

**Why.** The owner (2026-12-17): "i think i mistakenly assign a logo to a courier, which im not sure yet. i
want to separate by creating a new profile with its own tracking ID and logo, but still kept under that
courier until proven wrong, or just disable it first until found", and "when reading pdfs if any all enabled
profile cannot match a page/label, offer to match from disabled profiles too for that one only. if a match
is found, confirm use, or cancel (go back to the first dialog, which will allow manual input) and also offer
to enable that label profile". The owner's *cancel* is **Back**, as every other question's way back is
named; *Use* is for this batch only, as every answer of the read questions is. Both were the agent's picks.

**Applies to.** [New batch](../ui/new-batch.md#try-disabled-profiles), [courier](../labels/courier.md).

## D-APP-70 — A logo's picture is stored and shown

**Decision.** Each logo the parse rules keep has its picture stored, so Parse rules shows the logo itself,
not only its hash, and **Move to** puts a logo answered wrongly right ([D-UI-53](ui-screens.md)). The
courier question shows the logo by a box round it on the label page, drawn from where the read found it,
so it needs no picture file. Where and how the pictures are kept is drawn in their schema review, built only
after the owner's yes.

**Why.** Q-APP-32 asked how to undo a logo answered wrongly when its hash says nothing: **Change** in the
courier question with nothing stored, or the pictures stored. The owner asked to see both drawn ("q3 try to
draw the ui first. i want to see"), asked their size (0.2 to 22 KB in the PDF; 3 to 20 KB as a 240-px
picture, about 150 to 250 KB for the 12 logos kept), and chose: "saving icons is way nicer tho. its
superior in many ways". In the schema's first review the owner chose one logo row per hash, as today ("i
think each with its own hash"), and an older logo's picture taken at the next read that carries it ("sure.
next read"). In the second review: a Check of a date takes a missing picture too, the one thing Check
writes ("take for now, we can adjust it in the future if not needed anymore"), and the courier question
shows the logo by a box on the page, not by a stored picture ("if drawing the box is always possible then
good"). The draft: [logo-pictures-draft.md](../../reviews/logo-pictures-draft.md).

**Applies to.** [parser.toml](../rules-file/parser.md), [Parse rules](../ui/parse-rules.md),
[New batch](../ui/new-batch.md).
