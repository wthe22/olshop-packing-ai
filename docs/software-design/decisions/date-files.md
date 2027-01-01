# Decisions: a date's files

When a date's files are changed, missing or older than this version. The files themselves are
[D-APP-39](app.md); the step that puts their values right is [21 Check and Fix](../workflow/05-after-save.md#21-check-and-fix).

## D-APP-76 — `summary.toml` counts labels, and the orders combined into another's label

**Decision.** (v0.13.) `label_count` takes the place of `order_count` everywhere in `summary.toml`. An input and a shop also have
`combined_count`, the orders on their labels beyond the first of each: 1 for a label of two orders, 2 for one of three, 0 for none.
Their orders are the two added. The file is 1.1, no date is migrated, and a file of 1.0 reads as labels with none combined. The
program reads its version from now on, and counts the date from its other files when the X is not its own.

**Why.** The owner (2027-01-01): "at input, and header of each batch, also say how many orders"; then, of the label count
beside it, "its better to say combined. seeing orders and labels having the same number is such a noise. so if there are 2 orders in
1 label, combined = 1, if no then 0"; and "for safety to prevent misinterpretation from previous versions. maybe it needs a schema
version bump". The number alone does not protect: 0.11 and 0.12 never look at it in this file. The old name does: without an
`order_count` they cannot read the file, and count the date from its other files. Tried with 0.12's own code on a date of 27 labels
and 28 orders, one of them combined: with the name kept and counting orders, its Stats said 28 where its own pages have 27. The
bump is a Y, as no field changes its meaning ([D-APP-34](versions.md)).

**Applies to.** [files](../data/files.md#summarytoml), [Summary](../ui/summary.md), [Stats](../ui/range-summary.md), [summary
PDF](../labels/summary-pdf.md), [day summary](../labels/day-summary.md).

## D-APP-72 — `summary.toml` keeps no items; they are read from `order-contents.csv`

**Decision.** (v0.11, in alpha; `summary.toml` stays 1.0.)
1. An order content in `summary.toml` keeps its number, its orders and its first output page; its items are
   no longer copied there. The Summary screen, its PDF and Stats read a content's items from the date's
   `order-contents.csv` by its number. Every count stays as it was.
2. The picking list stays in `summary.toml` as it is, until the owner decides
   ([Q-APP-34](../questions/app.md)).
3. No new schema number and no migration ([D-APP-67](versions.md)): a `summary.toml` written by alpha.4 to
   alpha.6 still holds the items; they are passed over, and the next change of its date writes the file
   without them.

**Why.** On the busiest migrated date the copied items were 1,351 of `summary.toml`'s 4,011 lines. The
owner's words (2026-12-20): "summary.toml becomes too bloated with order contents and picking list. i think
it should read from order-contents.csv"; then "probably just remove order contents for now for cheap fix.
picking list will not be touched for now", and "what i mean is just schema change. nothing to do with how
app counts. just how it reads (from where)". Built without a draft at the owner's "cheap fix": it only
takes a copy out.

**Applies to.** [files](../data/files.md#summarytoml), [Stats](../ui/range-summary.md),
[Summary](../ui/summary.md). It changes D-APP-71 point 1 (`summary.toml` holds every count, not the items).

## D-APP-71 — A date is six files; Fix puts values right and never what was printed

**Decision.** (v0.11, the date files' migration to `day.toml` 4.0.)
1. A date is `day.toml` (what the owner did), `pages.csv` (a row for each page of each input),
   `order-contents.csv`, `problems.toml` (what to take note of, by type and page), `summary.toml` (every count,
   kept for speed and rebuilt by every change) and `checksum.toml` (the SHA-256 of `pages.csv`,
   `order-contents.csv` and `problems.toml`) ([files](../data/files.md)).
2. A change writes the files that differ from the date's, a missing one included, and always `day.toml`,
   last: its rename is the switch, as today. A mark writes `day.toml` alone.
3. Check reads the stored inputs again with today's `parser.toml` and lists what reads otherwise. Fix writes
   into each row of a copy that reads as the same copy and part the values found; a value not found keeps the
   saved one, a typed one too; a row that reads otherwise, or whose new Order ID another order of the date
   holds, stays as saved. Batch, group, output page, part and every PDF stay. Only a missing input, an input
   of another page count, or a missing `pages.csv`, `order-contents.csv` or `problems.toml` stops it.
4. A typed value is the row's value; the owner's answers are kept in `problems.toml` for reference only. A
   page holds one label at most.
5. `pages.csv`, `order-contents.csv` or `problems.toml` missing: named, and every change of the date is
   refused until it is back. **Read labels again** on the Day screen is gone.
6. `config.toml` 2.0 takes the snapshot's names: `label_sort_rules` → `sort_rules`, `label_groups` →
   `groups`, `label_order` → `order_by`, and every sort rule has its `order_by`. A `config.toml` of 1.0 is
   read as 2.0 in memory, its edits refused, and migrated with the dates at the start's **Migrate**, after
   `parser.toml`, the old file kept as `config 1.0.toml`; a rule with no order gets the legacy order.

**Why.** The owner's draft and words (2026-12-17, 2026-12-18) in
[day-toml-draft.md](../../reviews/day-toml-draft.md): "day.toml: what i do", "pages.csv: like orders.csv",
"problems: anything to take note of", "checksum: since you always say accidental excel editing is dangerous";
"q1 no, q2 keep, q3 stop"; "i always use a6 size exports. always max 1 per page"; "for now just build it
first". Point 6 is the owner's choice of 2026-12-17, in the same draft.

**Applies to.** [files](../data/files.md), [save](../data/save.md), [21](../workflow/05-after-save.md#21-check-and-fix),
[Check data](../ui/check-data.md), [Day](../ui/day.md), [config](../rules-file/config.md#versions),
[start](../ui/start.md#older-dates). It changes D-APP-39 (three files), D-APP-40 (a missing file read
again), D-APP-51 (dates of 3.x and rules files of 1.x asked about too), D-APP-55 point 6 (`summary_pdf_path`
gone), D-APP-61's last sentence (an Order ID held twice no longer refuses a Fix), D-APP-68 point 1 (the
hashes in `checksum.toml`) and D-RULES-10 (the migrations write the legacy order).

## D-APP-68 — A hash that does not match only warns

**Changed by [D-APP-71](#d-app-71--a-date-is-six-files-fix-puts-values-right-and-never-what-was-printed):** point 1's hashes are in `checksum.toml`.

**Decision.** A date's hashes warn and never block:

1. `orders.csv` or `order-contents.toml` whose SHA-256 `day.toml` does not hold is read as it is, named
   on the Day screen (*was changed outside Packing: it is used as it is*), and every write goes ahead;
   the next save writes its hash. **Accept** is gone. One that is not UTF-8 text or does not agree with
   `day.toml` is damage, as any file that does not read; a missing one still takes no write.
2. An input whose bytes are not its `hash_sha256` is used as it is by an amend, a reprint, Read labels
   again and a missing output, with a warning; the verifier's V2 warns. A missing input still stops them.
3. A `hash_sha256` that is not a SHA-256, any text but an empty one, is read; its input is warned about as
   changed.
4. A `day.toml` whose seal does not hold, or that has none, is read as it is and named on the same card
   (*day.toml was changed outside Packing: it is used as it is*); the next save seals it again. One
   that does not read is still damage.

**Why.** The owner's words (2026-12-17): "dont enforce hash match, just warn. i cannot create dummy data
set because of this", then "i mean data file like day.toml or something", and all three when asked.

**Applies to.** [save › When a date opens](../data/save.md#when-a-date-opens), [Day](../ui/day.md),
[files](../data/files.md), [verification](../app/verification.md), [search](../app/search.md). It changes
D-APP-40: its **Accept** is gone.

## D-APP-40 — A changed or missing file: Accept, Read only or Read labels again

**Changed by [D-APP-71](#d-app-71--a-date-is-six-files-fix-puts-values-right-and-never-what-was-printed):** a missing file is not read again; every change is refused until it is back.

**Changed by [D-APP-68](#d-app-68--a-hash-that-does-not-match-only-warns):** a changed file is read as it
is, with no **Accept**.

**Decision.** `orders.csv` or `order-contents.toml` whose hash `day.toml` does not hold, or that is missing
while `day.toml` is there, is named on the Day screen. **Accept** (a changed file only) takes it as it is when
it is UTF-8 text, reads and agrees with the other two, for as long as the file stays as accepted (changed
again, it is asked about again); **Read only** writes nothing to the date until the program starts
again; **Read labels again** writes both files again from the stored inputs of the live batches. It replaces
D-APP-38's Rebuild and Ignore.

**Why.** The owner's answer to Q-APP-25 (2026-11-27): B, and read again when a file is missing too. With no
journal, the stored input PDFs are the second copy: an Order ID Excel broke is read again from its label.

**Applies to.** [save › When a date opens](../data/save.md#when-a-date-opens), [Day](../ui/day.md).

## D-APP-57 — Old dates lose only their output PDFs on their own, by a number in the data folder

**Decision.**
1. Settings' row reads *Delete output PDFs of dates older than [31] days*, *Off* to begin with. When on,
   each start deletes the known output PDFs of the dates older than the number; their input PDFs and orders
   stay, so **Open** and **Print** make an output PDF again. Turning it on, or a changed number, asks the
   Cleanup page's output-PDFs question when it would delete any now.
2. Under it: *Runs each time Packing starts. Deleted PDFs will be created again when you open or print them.*
3. The number is `delete_output_pdfs_after_days` of the data folder's `app.toml`, at least 1; missing:
   off ([D-APP-74](reminders.md)). `archive_after_days` of `packing-app.toml` is gone (it was never set).
4. A setting that touches the data goes into `app.toml`; one that only touches the program (where its
   data folder is, the theme) into `packing-app.toml`.

**Why.** The owner (2026-12-15): "i want this to be adjusted to delete output PDFs only instead. then show
a better info below it. by default, 30 days"; "it should be put at config.toml. rename the key too, since
its not archive anymore"; "data related settings should go to config. app related (not touching data)
should go to app". The number was in `config.toml` until the owner moved it (2026-12-21,
[D-APP-74](reminders.md)). *By default, 30 days* is built as the number the box starts with; the setting stays off
until turned on, so nothing is deleted before the owner chooses it. The owner (2026-12-21): "make the
default delete output pdf to 31 days, still off by default": the box starts with 31, and a
number saved before stays. A cleanup setting changes the data, so it
travels with the data folder, as the rules do ([D-APP-30](app-features.md)).

**Changes.** [D-APP-55](#d-app-55--cleanup-known-pdfs-only-two-buttons-no-summary-pdf-at-save)'s Settings
row and its all-PDFs question; [D-APP-54](#d-app-54--archive-may-delete-the-output-pdfs-only-the-records-stay-the-truth)'s
and [D-APP-43](#d-app-43--archive-deletes-a-dates-pdfs-and-keeps-its-data-one-page-holds-it)'s *Automatic*.

**Applies to.** [Settings](../ui/settings.md), [cleanup](../app/archive.md#cleaning-up),
[Cleanup](../ui/archive.md), [data](../data/README.md#apptoml),
[data](../data/README.md#the-files).

## D-APP-56 — Each change in a working folder of its own; one that did not finish is always asked about

**Decision.** *(Its reprint parts are gone: [D-APP-69](app-features.md#d-app-69--no-reprints).)*
1. Every change of a date is carried out in `working\{date}_{batch}\` of the data folder
   (`working\{date}\` for a change of no batch), never in the date folder. One change a date at a time.
2. `operation.toml` is written first, whole, and never changed: everything the change needs, so that it
   alone can carry the change out. `progress.txt` gets a line a step, in codes a program reads; its
   `operation_written` line, with the SHA-256, proves `operation.toml` whole.
3. The date's three files are kept in `replaced\` before the switch, so a change can be taken back after it.
4. A change that did not finish is told of at every start and at once after an error that leaves one, so two never wait.
   **View** opens the operation's own screen, which asks *Try again?*; one that is saved already is finished without a
   question; one Packing did not leave so is warned of as tampering and goes to Check data (the owner, 2026-12-30: "better to
   bring user to the ui itself, replay the ui, then resume from there"). Trying again checks everything again: the inputs by SHA-256, the
   PDFs made again and checked before the switch; after it, a made PDF moves in only when its checked
   SHA-256 holds.
5. An undo takes its batch's input PDFs out of the date folder, and out of `day.toml` the inputs no other
   live batch uses, so their numbers are free again. An amend numbers its inputs as if its batch were undone
   first.
6. An undo, and an amend that leaves out an order, is refused while a reprint holds an order of the batch;
   the message names the reprint.

It replaces the `.partial/` folder of D-APP-11 and D-APP-32, settled on open.

**Why.** The owner (2026-12-11): a folder for each change right under the data folder; `operation.toml`
written once as the source of truth, `progress.txt` in codes; a resume that finds anything half done or
damaged, so that the data is never inconsistent and no single file is a point of failure. Always to ask was changed for a
change that is saved already: *Try again?* would be wrong of it, and **No** would delete a saved batch.
An undo leaves no gap in the input numbers. A reprint's orders must stay where its record says.

**Applies to.** [save](../data/save.md#a-change), [04 Save](../workflow/04-save.md),
[05 After the save](../workflow/05-after-save.md#17-revert-newest-live-batch-only),
[start](../ui/start.md#a-change-that-did-not-finish), [data](../data/README.md#the-files).

## D-APP-55 — Cleanup: known PDFs only, two buttons, no summary PDF at save

**Changed by [D-APP-71](#d-app-71--a-date-is-six-files-fix-puts-values-right-and-never-what-was-printed):** point 6's `summary_pdf_path` is gone.

**Decision.** *(Its reprint parts are gone: [D-APP-69](app-features.md#d-app-69--no-reprints).)* *(Settings' row and its question are changed by [D-APP-57](#d-app-57--old-dates-lose-only-their-output-pdfs-on-their-own-by-a-number-in-the-data-folder).)*
1. The Archive page is **Cleanup** (panel button *Cleanup*, trash icon). The word archive is gone from the
   screens: a date whose PDFs were all deleted says *All PDFs deleted*; one whose output PDFs were deleted,
   *Output PDFs deleted* (Cleanup page). Settings reads *Delete all PDFs of dates older than [60] days*, hint
   *Their orders stay*. Code names and `archive_after_days` stay; nothing stored changes.
2. The page has one row of column heads: Date, Orders, Inputs, Outputs, Data, Other, Total, then a state
   column. Inputs and Outputs show the size with the PDF count small under it. The foot names the dates
   ticked, their span and the size, and has **Delete Output PDFs** and **Delete All PDFs**; the *All PDFs* ·
   *Output PDFs only* choice is gone. A date with any known PDF has a tick; **Delete Output PDFs** acts on the
   ticked dates that hold a known output PDF.
3. Each button asks first: *Permanently delete all PDFs of 3 dates?* or *… output PDFs of 3 dates?*, a box
   with the dates and *78 PDFs, 42 MB*, a line of what still works, a note of what no longer works, **Delete**
   and **Cancel**. Settings' number asks the all-PDFs question when it would delete dates now.
4. Dates that are not next to each other show as spans (*24–26 Nov, 28 Nov, 1–3 Dec 2026*); a span breaks only
   where a date that holds those PDFs is left unticked. More than three spans: the first and last date and
   how many (*2 Sep – 26 Nov 2026 (40 of 58 dates)*). The foot says the same.
5. A cleanup deletes only known PDFs: the date's input PDFs (the stored inputs its records name by number and
   fingerprint, live or not) and its output PDFs (the live batches' group PDFs and the reprints). Every other
   file stays and counts under *Other*.
6. Saving a batch writes no summary PDF and the verifier checks none at save; the Summary screen makes the
   summary from the records, and **Save to PDF** saves where the owner chooses (checked, V6). `day.toml` keeps
   `summary_pdf_path`: empty for new batches, the old name kept on older ones and ignored. **Open** and
   **Print** never write a summary PDF. A summary PDF in a date folder is an *other* file. The one-time
   `tools/delete-summary-pdfs.py <data folder> [--delete]` removes old ones: a dry run by default; only the
   batch summaries `day.toml` names, and the day summaries and one-account summaries older versions wrote
   (`Day Summary.pdf`, `Day Summary - {account}.pdf`, `{batch} Summary - {account}.pdf`); never changes
   `day.toml`; Packing closed.
7. The Day screen shows one row per output PDF: in the folder, **Print** and **Open**; gone with every input
   PDF it is made from there, both greyed, pressing makes it again; gone with an input PDF it is made from
   gone or changed, *⚠ missing* and no button; gone and the date holds no input PDF, *PDF deleted* and no
   button. A group PDF is made again from only the input PDFs its own orders come from. The grey line
   *Output PDFs removed* and the date's *outputs removed* state are gone. A reprint row not in the folder is
   greyed (its input PDFs, on other dates, are looked at only when pressed); on a cleaned-up date, *PDF
   deleted*.
   A cleaned-up date is told by the folder, nothing stored: no live input PDF left, *All PDFs deleted*; input
   PDFs there but no known output PDF, *Output PDFs deleted*.

**Why.** The owner (2026-12-11): "using slider for this job is totally unnecessary"; on dates that are not
next to each other: "what if the dates are discontinuous?"; "just delete known PDF files, and the app shows
input/output for only known files. the rest goes to others. so we dont cause unexpected behavior"; "stop
writing summary PDFs"; "summary is always generated from data. summary pdf in folder is not a thing anymore,
should be considered as 'other files' or foreign object"; on the Day screen, a button "only appears if there
is something actionable". The owner chose layout A for the page.

**Changes.** [D-APP-54](#d-app-54--archive-may-delete-the-output-pdfs-only-the-records-stay-the-truth)'s foot
choice and Day line; [D-APP-16](app-features.md)'s summary PDF at save.

**Applies to.** [cleanup](../app/archive.md), [Cleanup](../ui/archive.md), [Day](../ui/day.md),
[panel](../ui/panel.md), [Search](../ui/search.md), [Settings](../ui/settings.md),
[summary PDF](../labels/summary-pdf.md), [verification](../app/verification.md),
[search](../app/search.md#a-missing-output).

## D-APP-54 — Archive may delete the output PDFs only; the records stay the truth

**Decision.** *(Its reprint parts are gone: [D-APP-69](app-features.md#d-app-69--no-reprints).)* *(The foot choice and the Day line are changed by [D-APP-55](#d-app-55--cleanup-known-pdfs-only-two-buttons-no-summary-pdf-at-save); *Automatic* by [D-APP-57](#d-app-57--old-dates-lose-only-their-output-pdfs-on-their-own-by-a-number-in-the-data-folder).)* The Archive page's foot has a choice beside **Archive**: *All PDFs* · *Output PDFs only*.
*Output PDFs only* deletes every PDF of the ticked dates but their input PDFs: the group PDFs, summary PDFs,
reprints and day summaries. *Automatic* always deletes every PDF. Nothing is stored to say so: a date that
is not archived and holds none of its live batches' outputs shows that its output PDFs were removed, and no
**⚠ missing** marks. **Open** and **Print** write a group PDF, summary PDF or reprint again from the label
PDFs and check it, as for a missing output. Search's **Open** on an order whose group PDF is not there shows
its input PDF at the order's first page. Reading labels again (Check data, **Fix**) checks the records
against the input PDFs and compares only the group PDFs still in the date folder.

**Why.** The owner (2026-12-11): "also for archive i think i need to add a way only to delete output pdfs.
and also this will affect some workflow like search, where output pdf is shown. if this happens, show input
pdf instead"; the answers: every output, the choice in the foot, a removed output written again when asked.
On Check data: "the main purpose of check / fix data is to fix records like orders.toml and
order-content.csv. output pdf is not important and can be reconstructed from day.toml at any time."

**Applies to.** [archive](../app/archive.md), [Archive](../ui/archive.md), [Day](../ui/day.md),
[Search](../ui/search.md), [search › A missing output](../app/search.md#a-missing-output),
[verification](../app/verification.md#what-it-checks-at-a-fix).

## D-APP-63 — Check all carries on after Stop; Name checks no date

**Decision.** Check data's button over the dates is **Check all**. After **Stop** it carries on where it
stopped: it reads only the dates not checked yet, the one stopped and those with a logo named since, and
the others keep what they gave; with none left it checks every date again. **Name** writes the answers and
checks no date: each date that carries an answered logo says so (*1 courier logo named: check again*) until
the owner checks it. No date is read that the owner did not press **Check**, **Check all** or **Fix** for.
It changes [D-APP-53](#d-app-53--check-data-never-gives-up-each-order-is-corrected-where-it-was-printed)'s
page, where naming checked the dates again.

**Why.** The owner's words (2026-12-16): "when i press stop, make a button to continue checking where i
left off. the button should just be named check all to prevent misunderstanding. then after i press name on
a date, it unexpectedly proceed to auto check the others. this unexpected auto check has happened before, it
should be fixed and never happen again."

**Applies to.** [Check data](../ui/check-data.md).

## D-APP-61 — Check data pairs each order with its label by its page

**Changed by [D-APP-71](#d-app-71--a-date-is-six-files-fix-puts-values-right-and-never-what-was-printed):** an Order ID put right that another order holds stays as saved; it no longer refuses the Fix.

**Decision.** Check data and its **Fix** pair each saved order with its label by the page it starts on
(its input PDF, by its bytes, and the page), not by its Order ID. An Order ID an older build read wrong
is then one more field that differs (*Order ID: X → Y*), and **Fix** writes the label's, the order staying
in its group, on its pages and in its printing order. A page that reads otherwise than it was saved is
listed under its date and stays as saved: a page that starts no saved order but reads as one now
(*in no group PDF*, or *printed with* the order whose pages hold it), and a saved order whose page reads
as no order of its own now (a packing list, no label, part of another order, …). Neither stops a date or
counts as something to fix. An Order ID put right that another order of the date already holds is
refused by the check after the read, which writes nothing.

**Why.** The owner (2026-12-16): "the check should allow fixing any records that the previous app doenst
parse correctly. just in case."; then "sure, close the gaps", the gaps being an Order ID read wrong, which
Check did not see, and a page left out before that reads now.

**Applies to.** [Check data](../ui/check-data.md),
[21 Read labels again](../workflow/05-after-save.md#21-check-and-fix).

## D-APP-53 — Check data never gives up: each order is corrected where it was printed

**Decision.** Reading a date again on Check data, and its **Fix**, never stop at what the rules do not know.
Each saved order keeps its group, pages and printing order and takes every other field from its label. A
courier logo or tag the rules do not know is listed under its date and asked about with **Name**, as reading
labels asks (the same prompt); until it is named its orders keep their saved courier. A shop no account lists
keeps the saved one. The page also lists each saved value that opens but does not make sense (stray spaces,
a courier not in the rules, a shop in no account, no items, quantity 0, pages outside the input PDF,
weight 0 g), by order; and a date of an older format, which **Fix** writes as this version does. A value the
labels give is put right by **Fix**; the others are only listed. The logo prompt, everywhere, shows the label
page the logo or tag is on.

**Why.** The owner (2026-12-10): "why stop at unknown courier? it doent make sense to simply give up. i
clearly want every data to be consistent"; the check against the latest format on this page; "when asking
about a logo, can the pdf page also be shown?".

**Applies to.** [Check data](../ui/check-data.md), [the logo prompt](../ui/new-batch.md#the-logo-prompt),
[21 Read labels again](../workflow/05-after-save.md#21-check-and-fix).

## D-APP-52 — Check data is a page of its own: what differs from the labels, and Fix

**Decision.** **Check data** is a page opened from Settings, not a button of the Day screen. **Check** reads
every date's stored input PDFs again, newest first, writes nothing but a missing logo picture (below), and
names each field of a saved order
that its label gives otherwise, with both values. **Fix** on a date and **Fix all** read the dates' labels
again ([21](../workflow/05-after-save.md#21-check-and-fix)), asked first. Nothing is stored about a check.
Once the logos' pictures are built, a Check takes a kept logo's missing picture ([D-APP-70](app.md)).
It replaces D-APP-41, whose button named only empty cells.

**Why.** The owner (2026-12-10): the Check button was unclear in what it does and how it helps; older dates
can hold what an older reader got wrong (a variant with a space inside a word, a tracking ID missing its
last letter), and the owner wants to see what differs and re-read: "just add a new page dedicated to check
data integrity so the uis are clean. check data, see whats different, then add option to
reconstruct/reread data. per date or all at once any is fine."

**Applies to.** [Check data](../ui/check-data.md), [Settings](../ui/settings.md),
[21 Read labels again](../workflow/05-after-save.md#21-check-and-fix).

## D-APP-43 — Archive deletes a date's PDFs and keeps its data; one page holds it

**Decision.** **Archive** deletes every PDF of a date folder and keeps its data files. A date is archived when
none of its live batches' inputs is there; nothing is stored to say so. Everything about archiving and
storage is on one [Archive](../ui/archive.md) page, opened from Settings: each date's size, ticks for one date
or a range (Shift+click), and *Automatic* for dates older than a number of days (`archive_after_days` of
`packing-app.toml`, off unless the owner sets it). The daily screens show only that a date is archived: a
muted panel row, one line on its Day screen, *archived* on its orders in Search. Today is never archived.
It replaces D-APP-42 (archive and sizes on the panel and in Settings).

**Why.** The owner's words (2026-11-27): an old date needs its orders and summaries, not its PDFs; the size of
each folder is not needed after every operation, so storage belongs on a page of its own, not spread over
the daily screens.

**Applies to.** [archive](../app/archive.md), [Archive page](../ui/archive.md), [panel](../ui/panel.md),
[Day](../ui/day.md).
