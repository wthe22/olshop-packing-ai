# Decisions: app — features

D-APP-15 to D-APP-26, D-APP-30, D-APP-31 and D-APP-69. Sources, data and checks are in [app.md](app.md); accounts in [accounts.md](accounts.md). Where a record names a former
question (`Q-…`), the owner accepted its default.

## D-APP-31 — A revert can keep copies of the batch's input PDFs

**Decision.** The revert's question offers to save the batch's input PDFs or discard them (R-APP-11). *Save*
opens the Windows folder picker on every revert, and closing it reverts nothing (Q-APP-19, the owner's choice
B). The batch's stored input files (its input PDFs) are copied into a new folder
`{date} batch {n} reverted {hh.mm}` of the folder picked before the outputs are moved aside; the group PDFs,
summary PDF and account summaries are not copied. A revert that stops after the copy takes the copies away.
The copies are the owner's: nothing reads them.

**Why.** The owner's choice: the input PDFs are what the batch was made from, so keeping them keeps the batch
(the group PDFs and summaries can be made again from them). A folder of their own keeps two reverts apart.
Copied before the commit, `day.toml` is unchanged and a stop at any step leaves the batch live or reverted,
at most with a spare copy.

**Applies to.** [05 After the save](../workflow/05-after-save.md#17-revert-newest-live-batch-only),
[Day](../ui/day.md).

## D-APP-30 — Preferences beside the program; the parser and the config in the data folder

**Decision.** *(Deleting old output PDFs is in a fourth file, `app.toml` in the data folder, with the reminders,
[D-APP-74](reminders.md).)* Three files
(Q-APP-11). `packing-app.toml` beside the program holds the app's preferences, the data folder and the theme. `parser.toml` in the data folder holds how labels are read: the couriers, their
clues and `not_courier`. `config.toml` in the data folder holds the accounts and the sort rules. They replace
`couriers.toml`, `categories.toml`, `categories/`, and the earlier `packing-workflows.toml` and
`packing-settings.toml`. A saved batch keeps a snapshot of the sort rule it used. The label formats (Order ID
captions, slip headers) stay in code.

**Why.** The owner's layout. What describes the data (the accounts, the sort rules, what the app has learned
of the labels) travels with it, to another PC or shared by several; what describes one program (where its
data is, its theme) stays with the program. The parser and the config change for different reasons, so a
mistake in one never breaks the other. The snapshot keeps every batch traceable. The formats are the
platforms' facts, and a new platform needs new code and tests anyway: a format language would have no user.

**Cost accepted.** Choosing another data folder in Settings switches the accounts and the rules with it; a
folder without the files is given the bundled copies. A broken file stops every copy that uses the folder.
Two copies saving the same rule at once: the last save wins. The data folder holds two files that are not
dates, which the app reads and writes.

**Applies to.** [rules files](../rules-file/README.md), [data](../data/README.md#the-files).

## D-APP-69 — No reprints

**Decision.** *(What stays gone is printing found orders again and recording it. [Reprint](../ui/reprint.md)
answers another need, the pages a printer spoiled, and keeps nothing.)* The app keeps no reprints. Search has no ticks, **Select all**, **Reprint** or *Reprinted*
mark; the Day screen has no *Reprints* card; an undo or an amend no longer looks for reprints. A label is
printed again by **Open** on its order in Search, which shows its group PDF at its page, and **Print** in the
viewer; nothing records it. The `reprints` list older versions wrote into `day.toml` is read by nothing and
written back as it is until the date files' migration takes it out
([draft](../../reviews/day-toml-draft.md)); a reprint PDF still in a date folder is an *other* file to
Cleanup.

**Why.** The owner (2026-12-18): "i dont need the reprint feature. i can just directly print it after
searching and opening it. i dont need to keep track of it. so remove all reprint related features and codes.
if i need to keep track of it, probably the reminder feature can handle that job." The owner's data holds
three reprints, on three dates, and none of their PDFs.

**Replaces.** D-APP-14, which made one verified PDF of the ticked orders' pages and recorded it in today's
`day.toml`; and the reprint parts of D-APP-11, D-APP-12, D-APP-15, D-APP-18, D-APP-26, D-APP-29, D-APP-32,
D-APP-54, D-APP-55, D-APP-56, D-LABEL-20, D-UI-16, D-UI-24, D-UI-26 and D-UI-37.

**Applies to.** [Search](../ui/search.md), [search and a missing output](../app/search.md),
[Day](../ui/day.md), [files](../data/files.md).

## D-APP-15 — Search reads the dates from disk; only each date's summary is kept

**Decision.** *(Its reprint parts are gone: [D-APP-69](#d-app-69--no-reprints).)* No index of the orders is kept. A date's summary, its number of orders, its live inputs and
its reprints, comes from its `day.toml` alone, read the first time it is needed and kept while the file is
unchanged: when the data folder opens, only the dates of this month and of the open date's month; another
month's when the panel unfolds it, or when the Archive page, Search's *Reprinted* mark or a reprint needs
its dates. Search and a reprint's orders read the dates' files when asked, one date at a time; Search hands
the window 100 orders and keeps the next 100 ready. Every decision still reads the date's files.

**Why.** The owner's words (2026-12-01): the owner reads one date at a time, and an index of every order of
every date is a mistake. On a year of dates (257,230 orders) it held about 300 MB from the start, growing
with every month, on an old PC. The owner's words, the same day: the dates are read at start, so keep each
account's number of orders in memory rather than read them each time. Those counts went with the
Accounts screen's dates ([D-UI-29](ui-screens.md)). The owner's words (2026-12-09): to start faster, read
only the current month's label data at start and the rest on demand, remembered so nothing is parsed
twice. A year of dates took 0.4 s to read on the development PC, several times that on the owner's; a
month takes about 30 ms.

**Applies to.** [search › Reading the dates](../app/search.md#reading-the-dates).

## D-APP-16 — One summary PDF per batch, and no output options

**Decision.** *(Changed by [D-APP-55](date-files.md): a batch no longer writes a summary PDF; the Summary screen makes it from the records.)* Each batch writes `{batch} Summary.pdf`: facts, groups with their order contents, picks
([D-LABEL-16](summaries.md)). The packing-list
scopes and layouts, and their setting, are gone.

**Why.** The owner asked for few options with sensible defaults; the pick layout was the one in use.

**Applies to.** [summary PDF](../labels/summary-pdf.md), [Sort](../ui/sort.md), [Settings](../ui/settings.md).

## D-APP-18 — A finding of the verifier stops the save

**Decision.** *(Its reprint parts are gone: [D-APP-69](#d-app-69--no-reprints).)* An error, or a warning alone, stops the save (Q-APP-1). **Save anyway** commits the batch with the
findings in `day.toml`; a reprint or a restore has no *anyway*.

**Why.** A finding is never a message that scrolls away, and the batch keeps what was accepted.

**Applies to.** [verification](../app/verification.md#two-severities-never-one-list), [Sort](../ui/sort.md#saving).

## D-APP-19 — An amend may add any file and take files off

**Decision.** An amend's file list adds any PDF on the PC (Q-APP-2); a file taken off leaves its orders unsaved,
for a later batch (Q-APP-3).

**Why.** An amend is the newest batch done again; orders left unsaved are lost nowhere, since their labels are
read again.

**Applies to.** [05 After the save](../workflow/05-after-save.md#18-amend-newest-live-batch-only), [New batch](../ui/new-batch.md#the-amends-file-list).

## D-APP-20 — An item is its product name, variation and Seller SKU

**Decision.** Name, variation and Seller SKU identify an item (Q-APP-8): the order content of a group PDF and the units of
the pick pages. The same name and variation with another Seller SKU is another item.

**Why.** The platform's `SKU ID` is not on the input PDFs, and one item can come with or without a Seller SKU.

**Applies to.** [groups](../labels/groups.md#a-group-pdf), [03 Plan](../workflow/03-plan.md#10-order-contents-and-file-names), [conventions](../conventions.md).

## D-APP-21 — The ship-by deadline is a date

**Decision.** An order keeps `ship_by_date: Date`; the clock time of `In transit by` is not kept, and the filter
field `ship_by` compares dates. The owner's draft wrote this in place of Q-APP-9's default (one field with an
optional time).

**Why.** The owner's draft. Every label style prints a date; a time is printed by some only.

**Applies to.** [reading](../labels/reading.md#per-order-data), [filter language](../rules-file/conditions.md).

## D-APP-23 — At most one copy of a repeated order stays

**Decision.** At most one copy of each repeated order is written; there is no *keep both* (Q-APP-7). The
owner may leave every copy out ([D-UI-35](ui-screens.md)).

**Why.** A repeat is one order to pack once; a second label is printed by a reprint.

**Applies to.** [duplicates](../app/duplicates.md#choosing).

## D-APP-26 — Print in the app; a group PDF is marked Sent, then Printed

**Decision.** *(Its reprint parts are gone: [D-APP-69](#d-app-69--no-reprints).)* **Print** opens the web view's print preview of a group PDF or a reprint (the one Chrome shows)
over the app's window. For a group PDF, opening the preview marks it **Sent** (`press_print_time`, shown as *Sent hh:mm*);
the mark's ✕ clears it. The **Printed** tick stays the owner's mark that the labels came out, and can
be ticked with or without *Sent*. **Open** stays, and marks nothing.

**Why.** The owner's words (2026-11-05): the app remembers that a print was sent, and *Printed* is the
second check that it really came out; a print that failed or was cancelled is taken back, and a small amend
whose labels were all printed is ticked at once. The preview does not tell the app whether Print or Cancel
was pressed, so *Sent* is set as it opens. The web view's own preview gives Chrome's options for little
code; the app's own print dialog would take weeks for fewer. The PDF is printed from a hidden frame of the
app's own page: a PDF opened as a page of its own prints the viewer's empty page, one blank sheet.

**Applies to.** [Day](../ui/day.md), [05 After the save](../workflow/05-after-save.md#16-print-sent-and-printed),
[files](../data/files.md), [program](../app/program.md).
