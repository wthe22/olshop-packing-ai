# Decisions: the batch screens

How New batch, the boxes and the summaries look. The window and the other screens are in [ui.md](ui.md).

## D-UI-17 — No examples in a box

**Decision.** An empty input box shows its name (*Account name*) or nothing; it never shows an example
(*e.g. Toko Alfa*). A box for a date shows its form, `yyyy-mm-dd`.

**Why.** The owner's words (2026-11-27): simple and minimal.

**Applies to.** [Shops](../ui/shops.md), [New batch › The shop prompt](../ui/new-batch.md#the-shop-prompt),
[Sort rules](../ui/sort-rules.md).

## D-UI-18 — Reading stays on the file list; a stop stands under its file

**Decision.** While labels are read, New batch keeps its drop area and file list, and the progress bar
stands under the list. A stop stands under the file it is about, whose row is marked red, and the files stay
listed; a stop about no one file stands under the list. What the read found stands in two cards, problems
and warnings ([D-UI-49](#d-ui-49--the-read-never-stops-to-ask-problems-and-warnings-apart-a-problem-fixed-by-its-fix)).

**Why.** The owner's words (2026-11-27): a screen that moves away and a wall of messages with no place make
it hard to see which file is wrong and what to do.

**Applies to.** [New batch › Reading](../ui/new-batch.md#reading), [Sort](../ui/sort.md).

## D-UI-19 — A summary is read in the app, without a PDF

**Decision.** **Summary** on a batch card and **Day summary** open the [Summary](../ui/summary.md) screen:
the summary of a batch or of the date, with an account list, read from the date's files. Its **Save to PDF**
saves it ([D-UI-23](#d-ui-23--a-summary-sorts-and-is-saved-where-the-owner-chooses)). A group PDF's row on the Day screen lists its order contents (**▸**).

**Why.** The owner's words (2026-11-27): a summary should be viewable without making PDFs; and a date whose
PDFs are gone ([archive](../app/archive.md)) must still show what it holds.

**Applies to.** [Summary](../ui/summary.md), [Day](../ui/day.md).

## D-UI-20 — A screen says what the owner needs now, in a line or two

**Decision.** A question or a progress card says what will happen and how much in one or two lines (*3
dates are in the format of v0.8.0-beta.4 and older*), never a list of every item it touches; progress is one line and a
bar. A daily screen shows only what the daily work needs: storage, sizes and other upkeep live on their own
page ([Archive](../ui/archive.md)).

**Why.** The owner's words (2026-11-27): the owner does not read walls of text, nor needs a folder's size
after every operation.

**Applies to.** [Start](../ui/start.md), [Archive](../ui/archive.md),
[panel](../ui/panel.md).

## D-UI-22 — Search exports its results as CSV, one line per item

**Decision.** **Export** beside the result count saves the found orders, in the order shown, into a CSV file
the owner names (*Search 2026-12-01.csv* to begin with): UTF-8 with a byte-order mark, one line per item
line, heads in title case. The columns: Read Time (the date folder and the batch's last save), Batch,
Input Hash (the short hash of the input PDF it was read from), Input Page, Shop, Order ID, Courier,
Tracking ID, Qty, Product Name, Variant, SKU, Weight (g), Ship By, Province, City, District. The item
columns are on every line; the order's are on its first line and blank on the rest. An order of two pages
is `4..5`. No account, group, group-PDF page, Qty Total or times reprinted. It writes only the file
chosen, so it works in read-only mode too.

**Why.** The owner's choices (2026-12-01): readable in Excel with each order's facts once; the read time,
batch, input hash and page find the label it was read from. `4-5` and `4 - 5` turn into a date in Excel
and `4:5` into a time; `4..5` stays text.

**Applies to.** [Search](../ui/search.md#export).

## D-UI-23 — A summary sorts, and is saved where the owner chooses

**Decision.** On the [Summary](../ui/summary.md) screen the inputs are a table (*File*, *Pages*, *Hash*) with
each batch's ledger as a short line; the picks and the order contents are tables whose heads sort them, by
units or item, by number, items or orders, either way. **Save to PDF** asks where to save and saves the
summary there in the order shown, never into the data folder, and opens nothing. It writes only the file
chosen, so it works in read-only mode, on a date made read only and on an archived date.

**Why.** The owner's words (2026-12-01): the screen was too much like the PDF and not interactive, the
inputs looked ugly; a summary saved into a date folder bloats an archived date and nothing clears it. The
owner chose the table with the hash, a button named *Save to PDF* that only saves, the PDF following the
screen's order, and saving in read-only mode like Search's export.

**Applies to.** [Summary](../ui/summary.md), [summary PDF](../labels/summary-pdf.md),
[day summary](../labels/day-summary.md), [files](../data/files.md#the-summaries-made-on-request).

## D-UI-24 — A search comes a page at a time, shows its progress and can be cancelled

**Decision.** *(Its reprint parts are gone: [D-APP-69](app-features.md#d-app-69--no-reprints).)* The back end reads the dates of a search one at a time and hands over 100 orders, keeping the
next 100 ready; more come as the list is scrolled near its end. While it reads, a line and a bar say how
far it is (*Searching: 12 of 31 dates*), and **Cancel** stands in **Search**'s place: the cards shown stay
and no more come. Until every date is read the count line says *200 orders found so far* (*200+ orders found* until 2026-12-31, changed at the
owner's *"sure"*). **Select all** ticks
every order the search finds, those not handed over yet too; **Reprint** under it counts them over every
date and asks with the number. **Export** writes every order found, date by date. A change of a box or the
dates stops a search; a new search stops the one before.

**Why.** The owner's words (2026-12-01): a search can take very long, and the owner wants to cancel it and
see its progress. Drawing 21,710 cards held the window 31 s, and a whole year's result sent to the window
held it seconds and took 200 MB. The owner chose a search that walks the dates like an export and pauses
once a page is ready, 100 cards at a time with the next 100 ready so it never feels slow (to be adjusted
if it feels wrong on the slowest PC, a 2nd-generation i3), *100+ orders found* in place of a total not
known yet, and **Select all** as every order found: the reprint processes them and only the screen lags
behind.

**Applies to.** [Search](../ui/search.md), [reading the dates](../app/search.md#reading-the-dates).

## D-UI-25 — The changelog opens from Settings › About, only when asked

**Decision.** *About* has a row *Changelog* with **View Changelog**, which opens the changelog on a page of
its own; its close returns to Settings. The changelog never opens by itself after an update, so nothing is
stored for it.

**Why.** The owner's choice (2026-12-01): a **View Changelog** button, and no changelog shown on its own.

**Applies to.** [Settings › The changelog](../ui/settings.md#the-changelog).

## D-UI-26 — Open shows a PDF in the app, with Open to the PC's viewer

**Decision.** *(Its reprint parts are gone: [D-APP-69](app-features.md#d-app-69--no-reprints).)* **Open** on a group PDF, summary PDF or reprint (the Day screen) and on an order or a reprint
just written (Search; [D-UI-30](#d-ui-30--searchs-open-stays-on-the-group-pdf)) shows the file in the app's
own viewer, over the current screen: the web view's PDF
viewer, titled with the date and the file, as wide as the first page at its own size and a little more, and
never narrower than 44 rem: below about 620 px the web view moves **Print** from its toolbar into its ⋯ menu.
Search opens it at the order's first page. The viewer's head has **Open with default app**, which sends the
file to the PC's PDF viewer, and the close; Escape closes the viewer only.

**Why.** The owner's choice (2026-12-02): the PDF in the app, with a button to open it in the PC's own
viewer, and Search opening the order's page; then the button named *Open with default app*, not *Open*
alone, and the viewer just wide enough for the page, not the whole window; then (2026-12-04) a little wider,
since on a label's width **Print** was only under the ⋯ menu. **Print** keeps the web view's
preview over the whole window ([D-APP-26](app-features.md)): the web view gives it no size, and the owner
chose it over a print window of its own or the Windows dialog (2026-12-02). The web view's viewer gives zoom, pages and search for little
code, as its print preview does ([D-APP-26](app-features.md)); the PC's viewer cannot be told a page.

**Applies to.** [Day](../ui/day.md), [Search](../ui/search.md), [New batch](../ui/new-batch.md),
[program](../app/program.md).

## D-UI-27 — A summary of several dates, and figures on every summary

**Decision.** **Stats** in the title bar opens the [figures of several dates](../ui/range-summary.md): the
last 7 or 30 days, this month, last month, every date or a range of the owner's own, of every account or of
one. Its dates are read one at a time with their progress and **Cancel**, and only their counts are kept. It
shows the figures as tiles (orders, units, average orders per packing day; days packed until [D-UI-28](#d-ui-28--items-in-columns-one-row-a-variation-or-one-row-an-item)), the orders per day as a chart or a
table whose dates open the Day screen, the accounts and couriers side by side with their parts of the
orders, the units per item and the order contents; **Save to PDF** saves it where the owner chooses, as the
other summaries. The [Summary](../ui/summary.md) screen of a batch or a date takes the same figures in place
of its line of counts, and the same accounts and couriers side by side; its parts stay its own.

**Why.** The owner asked (2026-12-07) for a summary across days in the title bar, designed with care for its
content, layout and style and consistent with the other screens, and for the existing summary to adapt to
the new design where its contents differ rather than be replaced. The chart has one series, so it needs no
legend; the table carries the same numbers for reading and printing. Counts per date keep a year of dates
small ([D-APP-48](app.md)); the summary read last is kept while the page is open, so a sort or a save reads
no date again. It was **Summary** until the owner's words (2026-12-14): rename it to stats or statistics,
"since its not exactly a summary, more like stats".

**Applies to.** [Stats](../ui/range-summary.md), [Summary](../ui/summary.md),
[range summary PDF](../labels/range-summary.md), [window frame](../ui/README.md#window-frame).

## D-UI-28 — Items in columns, one row a variation or one row an item

**Decision.** A summary's picks show the units, the item's short name ([D-RULES-11](rules.md)) and its variation in
columns of their own, as [Search](../ui/search.md)'s items do. **Variants|Items** at the card's head shows
them one row a variation, the first view, or one row an item: its units over every variation, which open
under it and close again. The view chosen stays while the app runs, on every summary; it is kept nowhere.
One row a variation, the name heads the rows of its variations; the screen now names every row
([D-UI-31](#d-ui-31--one-row-a-variation-names-its-item-on-every-row)). An order content's items are lines as
Search's: the quantity, the name, the variation. The PDF's pick pages take the same columns, always one row
a variation, the name on every row as the screen's (D-UI-31); its order contents keep their lines. The
summary of several dates shows no days packed: not as a figure, not in its PDF's counts line.

**Why.** The owner's words (2026-12-07): the days packed are known without a summary; a name and its
variations on one line were confusing; the items should also show grouped, the same item over its variants,
with the variants opened and closed, Search taken as the reference and the layout improved where it can be.
The owner chose the PDF's columns one row a variation, the list stock is taken from, whatever the screen
shows, and the variations as the first view everywhere (2026-12-07).

**Applies to.** [Summary](../ui/summary.md), [Stats](../ui/range-summary.md),
[summary PDF](../labels/summary-pdf.md#the-pick-pages), [range summary PDF](../labels/range-summary.md).

## D-UI-29 — The Accounts page shows no dates

**Decision.** The Accounts page shows an account's name and shops only: no dates, no orders or batches per
date. An account's orders are read on the [Stats](../ui/range-summary.md) page with its account chosen.
The dates are no longer counted by shop when the data folder opens.

**Why.** The owner's words (2026-12-08): the order counts need not show on Accounts, as the summary of
several dates shows them exactly; without the counts the dates are only links to the Day screen, which the
panel has, and the owner chose to take the whole part off.

**Applies to.** [Shops](../ui/shops.md), [search › Reading the dates](../app/search.md#reading-the-dates),
[D-UI-13](ui.md), [D-APP-15](app-features.md).

## D-UI-30 — Search's Open stays on the group PDF

**Decision.** **Open** on a Search card shows the order's group PDF in the app's viewer at the order's first
page, as [D-UI-26](#d-ui-26--open-shows-a-pdf-in-the-app-with-open-to-the-pcs-viewer) has it. Build
`0.9.0-alpha.15` showed the input PDF the order was read from instead; `0.9.0-alpha.16` puts the group PDF
back.

**Why.** The owner's words (2026-12-08): first "make search open button open input pdf, not output pdf"; then,
after trying it, "i think the open should be the output, not the input. so make it open the output pdf again".

**Applies to.** [Search](../ui/search.md).

## D-UI-31 — One row a variation names its item on every row

**Decision.** A summary's picks on the screen keep the table of
[D-UI-28](#d-ui-28--items-in-columns-one-row-a-variation-or-one-row-an-item), *Units*, *Item*, *Variant*.
One row a variation, every row shows its item's name, not only the first row of an item; each variation
stays a row of its own, sorted on its own by units. One row an item: an opened item's variations stand
under its name as sub items, each in the *Item* column indented under the name, with no lines, its units
in their column. The PDF's pick pages take the same rows: every row prints its item's name, a rule
under each row, a row that does not fit starting the next page.

Since 0.11.0-beta.1 the heads are *Item*, *Variant*, *SKU* and *Units*, the units at the right end:
[Summary](../ui/summary.md) holds what is built.

**Why.** The owner's words (2026-12-09): the pick summary table in the app looks ugly, improve the layout,
in the app first and the PDF later. A build that drew each item as a line with its variations in boxes
side by side under it was harder to see than the table; it also broke the Variants view, where each
variation is to appear on its own, and made it look like an opened Items view. The owner chose the
previous layout with the names repeated instead of blank. Then: the variations view is okay, but the
items view still needs improvement, the variant text is too far from the units; a tree-like layout would
be good, the variant in the same column, indented to look like a sub item. Seeing it drawn with a line
from the item to each variation: a tree view without the line itself, keep the indentation. A card list
of the variations, the name on top and the variation under it, was tried on the owner's asking (small
cards side by side, and one card a row); the owner found it uglier than expected and kept the table.
With the screen good, the owner asked to rework the PDF to match.

**Applies to.** [Summary](../ui/summary.md), [Stats](../ui/range-summary.md),
[summary PDF](../labels/summary-pdf.md#the-pick-pages), [range summary PDF](../labels/range-summary.md).

## D-UI-32 — About shows the versions as a table, Version support

**Decision.** Settings shows the stored files' versions as olshop-manager's *About* does: a table *Version
support* under its own heading after *About*, a row a stored file, *File*, *Version* and *Migrates from*. The
version is the schema this copy writes with, muted after it, the oldest Packing whose saved file it reads
(*3.1 (v0.8.0 or later)*): the version that raised the file's major number last, as the changelog's record
names it. *Migrates from* names the older schemas of the file this copy can migrate, as the program says
(`day.toml` *3.0*, which **Migrate** writes again as `3.1`), each with the Packing versions that saved it,
from the changelog's record (*3.0 (v0.8.0)*); *None* when it can migrate none of them. *About*
keeps Version, Built and PDFium; the six rows *day.toml schema 3.1* and the like go.

**Why.** The owner's words (2026-12-10): see how the about version support is made in the olshop-manager
repo, and adjust the about page to view versions like that too. Build `0.9.0-beta.4` named only the older
majors converted, so every row said *None*; then: migration should say 3.0 if the program can actually
migrate that version, a field of what the program is capable of migrating from, and *None* meaning the
app has no migration capability for that data. Then: the migration from 3.0 does not show what version
it is on, since what version, like the one in the Version column; find out and fill it.

**Applies to.** [Settings](../ui/settings.md#version-support).

## D-UI-33 — A file taken off takes only what was about it

**Decision.** On New batch, **×** takes off a file and only what was about that file. A stopped read's
problems are each about one file's pages, so every other file keeps its own, under its row and counted
again in the line under the list; adding a file keeps them too. A problem about no one file (*All 3 orders
were already saved*) was about the whole selection read, so any change of the list takes it off, and the
next read says it again if it still holds. A repeat is about several files: its lines follow each file,
it stays while two of its copies are still listed, and the files are numbered as the list now stands, as
the next read would find them. *Same orders as file n* stays while that file is listed too. The repeats to
settle and **Continue to the plan** show only while the list is the one read, the picks being that read's
([D-UI-35](#d-ui-35--repeated-orders-are-settled-on-the-file-list)); a read that stops or is cancelled lets
the earlier read go. The line
*the same file as* goes when the listed file it names is taken off. A problem names its file by the path
it was chosen from: two files may share a name.

**Why.** The owner's words (2026-12-14): with several problems after a read, removing one of the files made
every other message disappear; "every problem that are still valid after removing a PDF from the list must
still remain visible". Then: "consider the case where problems are independent of each other (problem per
pdf) and problems that depend on other pdfs (duplicate pdfs within a batch). in any case error must be
correctly reported and dismissed."

**Applies to.** [New batch](../ui/new-batch.md).

## D-UI-34 — The Sort screen names the shops read, and each input PDF

**Decision.** Under the Sort screen's header one line names the batch's shops, A to Z (*3 shops: Toko Alfa ·
Toko Beta · Toko Gamma*), the labels that name no shop last as *No shop name*. *(Until 0.12.0-alpha.4 each
stood with the orders it saves, the most first.)* **Inputs ▸**, closed at first, opens each input PDF in
reading order with its shops, its pages and the orders it holds a label of (saved earlier or a repeat's copy
left out included), in the card and columns of the Summary screen's inputs. The shop is the one its account
lists.

**Why.** The owner's words (2026-12-14): the sort rule page when adding a batch should show the number of
shops, maybe also their names, "for easier verification that i have selected the files correctly, no
missing files"; "show some infos on PDFs read to help me check after reading but before adding batch, but
dont make it too verbose or too lacking usefulness. just enough". The shops line is the check at a glance;
the inputs, by file, stay behind a press. The counts left it at the owner's word (2026-12-24): "just display N
shops: shop names without order or whatever count that is. its confusing. also make the font bigger / normal".

**Applies to.** [Sort](../ui/sort.md).

## D-UI-35 — Repeated orders are settled on the file list

**Decision.** After **Read labels**, repeated orders stand under the New batch file list, and the batch goes
on to the Sort screen only once nothing is left open; the Repeated orders screen, its groups and its card
choices are gone.

- **A file printed again**: two files that hold the same orders, every copy printing the same, are each
  marked *Same orders as file 2*; the second's copies are repeats ([D-APP-59](app.md)). The mark goes with
  the other file.
- **Copies that print the same** keep the first copy in reading order without asking. One line counts the
  copies left out by file; **Continue to the plan** is the owner's yes.
- **An order whose copies differ** lists each copy with its file and page, courier and tracking ID, and
  nothing is picked for the owner: a copy, or **Leave out, save it later**. **Continue to the plan** waits
  for each. An order left out is stored as left out with the reason `repeat_none_kept` and is not saved; a
  later batch that reads the file with its right copy saves it, the file's other orders being already
  saved.

It replaces D-APP-22 (the screen opening on *Keep the first copies*) and D-APP-44 (*Leave out every copy*
on a group card, *none* on an order's row).

**Changed by [D-UI-49](#d-ui-49--the-read-never-stops-to-ask-problems-and-warnings-apart-a-problem-fixed-by-its-fix):**
copies that differ are a problem with its **Fix**, which **Ignore and continue** passes with the first copy kept. Files
that hold the same orders are one line of the Warnings card, and so are the copies left out of each set of files:
[Repeated orders](../ui/duplicates.md#after-the-read) holds what is built.

**Why.** The owner's words (2026-12-15): the screen's choices were unclear, and "this ui doesnt fit well"
for the two cases the owner knows: "reprint of the same batch through the platform. produces the exact same
content but with different order", and "an order's shipping method changed. so only that order is
duplicated, but knowing which one to choose is not possible without checking the platform first". "In
every case if there is a read problem, the app will stay at read screen ... only move to next view after
everything is settled". For a whole file printed again the owner chose *take one off first*; for a copy
that matches, a warning that it is left out and a confirm; for a changed order, a pick or leaving it out to
"choose later", saved in a later batch. Earlier (2026-11-29): an order in the files twice may need a look
at the platform before deciding which copy is right.

**Applies to.** [Repeated orders](../ui/duplicates.md), [New batch](../ui/new-batch.md),
[duplicates](../app/duplicates.md#choosing).

## D-UI-36 — Search starts with the last 7 days and both ID boxes

**Decision.** Search opens, and **Reset** sets it back, with the dates *Last 7 days* (today and the six
dates before it) and two boxes, *Order ID contains* and *Tracking ID contains*. A box left empty holds every
order, an order without a tracking ID too, so filling one box searches as a single box did. The boxes are
still kept while the program runs; the dates are not. It changes D-UI-16's first box and the dates that
started from the viewed day.

**Why.** The owner's words (2026-12-15): "make date search last 7 days by default on today's date, and show
order id contains and tracking id contains by default".

**Applies to.** [Search](../ui/search.md).

## D-UI-37 — Orders saved before: named, chosen, or checked

**Decision.** *(Its reprint parts are gone: [D-APP-69](app-features.md#d-app-69--no-reprints).)* Every read stays on the New batch file list with what it found, and **Continue to the plan**
goes on. An order of the batch that a live batch of the date saved:

- **printing the same** (tracking ID, courier, page count) is left out as before, and named under the list
  with its batch: *1 order already saved today, the same label: left out*, then `580… · batch 1`.
- **printing otherwise** joins **Changed orders** as *Saved in batch 1*: **Keep batch 1's copy** leaves it out, a
  copy picked saves it in this batch too. Nothing is picked for the owner.

**Check**, under the list, looks for the batch's orders on the 7 dates before and lists each with its date,
batch and *the same label* or what differs. It only warns, and the Sort screen lists it too. Its result
stays with the open batch, is never stored, and goes with a read again.

A date may hold an order once per batch: `orders.csv` `2.2`, and the verifier allows an order in two live
batches of a date only when its labels differ. Search shows both copies: the older is marked *Saved again in
batch 2* and takes no tick, and a reprint prints the newer. An older copy of the app sees such a date as
damaged.

**Changed by [D-UI-49](#d-ui-49--the-read-never-stops-to-ask-problems-and-warnings-apart-a-problem-fixed-by-its-fix):**
an order printing the same is a line of the Warnings card, one printing otherwise is among the orders whose copies differ,
a problem with its **Fix**: [Repeated orders](../ui/duplicates.md#an-order-saved-earlier-today) holds what is built.

**Why.** The owner's words (2026-12-15): an order saved in batch A that comes again "with different shipping"
would be "impossible to input" with no option; "if its within the same day, exact same orders labels will
be left out (and say which order and which batch), if different, will be offered an option to include or
exclude". For other dates: "a button to check. i need this feature but not all the time", "warning only",
over *the last 7 days*, on the file list, "then sort screen will still show the warning". On the stored
data: "allowing it is fine, since different dates can also contain same orders anyway. by allowing this i
think im shifting the concept to be more like an order print history instead".

**Applies to.** [Repeated orders](../ui/duplicates.md), [New batch](../ui/new-batch.md), [Sort](../ui/sort.md),
[Search](../ui/search.md), [`orders.csv`](../data/files.md#label-pagescsv), [Steps 7–10](../workflow/03-plan.md).

## D-UI-38 — A new courier from the logo prompt, its tracking ID a drafted regex; couriers in Settings

**Decision.** The logo prompt has **New courier**: the courier form in place of the buttons, with *Name*
and *Tracking ID*, a regex the whole tracking ID fits, drafted from the label's tracking ID (`TG\d{10}`)
with a line saying whether it fits. **Add** writes the courier into `parser.toml`, its code made from its
name, and names the logo with it. A tag asks only the name. Settings has a **Couriers** group: each courier
with its form or tags, **Change** (name and form; a form stays once there) and **Add**.

**Why.** The owner's words (2026-12-15): "at the read page, the app will ask a new logo, then there is no
option yet to define a new courier. i want a ui for creating new courier"; on the form, "its regex right?
how about making the input regex, you draft the regex then i fix it if its wrong?"; and "Also a Couriers
card in Settings".

**Applies to.** [New batch › The logo prompt](../ui/new-batch.md#the-logo-prompt),
[Settings](../ui/settings.md), [Check data](../ui/check-data.md), [parser](../rules-file/parser.md).

## D-UI-39 — A read's warnings counted by kind, the details a table per file

**Decision.** Its one card and its questions after the read are replaced by
[D-UI-49](#d-ui-49--the-read-never-stops-to-ask-problems-and-warnings-apart-a-problem-fixed-by-its-fix); the
marks on a file that cannot be read and the files with nothing on top stay. This replaces D-UI-21, whose stops are gone ([D-APP-59](app.md)). A file that cannot be read
is marked on its row as soon as it is added, a short red mark that opens what to do, and a line under the
list counts them while **Read labels** is grey. After a read, its warnings are one card, on New batch and on
the Sort screen: a line per kind with its count, and **Details**, closed, with a table per file (pages,
Order ID, and each thing wrong a line of its row). A read with nothing to warn about opens the Sort screen;
one that found something stays on the list, the files it found nothing in on top, each keeping its number.
The questions after the read show the label page beside the answers.

Since 0.11.0-alpha.6 the sort order no longer fits New batch: it put the files to look at last, and the
list now keeps the order the files were added in, each finding marked beside its files; [New
batch](../ui/new-batch.md#after-the-read) holds what is built.

**Why.** The owner's words (2026-12-15): "if no warnings or errors, go to the sort rule page. if any
warnings or errors, re-order the PDF, with the one with no problems on top, the one with problems on the
bottom"; "warning summary: … warning details per page or order id"; and "WHEN SHOWING WARNINGS OR ERROR,
NEVER SHOW A WALL OF TEXT OR MESSY TEXT. IT HAS TO BE DISPLAYED NICELY."

**Applies to.** [New batch](../ui/new-batch.md), [Sort](../ui/sort.md), [Messages](../ui/messages.md).

## D-UI-40 — Parse rules: every part of `parser.toml` in boxes, on a page of its own

**Decision.** **Parse rules** in the title bar, beside **Sort rules**, opens a page with every part of
`parser.toml` in boxes: the couriers (name, tracking ID, the caption it is read after, the words it
prints, its logos), the images that are not couriers, the Order ID forms anywhere and after a caption, the
ship-by captions and the packing-list words. Settings loses its Couriers group. A courier's logos and the
not-courier images show as a count with **Forget**: no picture is kept, and the next read asks about them
again. A courier can be deleted unless a sort rule picks it; orders saved with it then show its code. No
text view of the file: the boxes cover all of it.

Since 0.12.0-beta.1 it opens from **More** in the title bar ([window frame](../ui/README.md#window-frame)).

**Why.** The owner's words (2026-12-16): "i want a view dedicated for parser.toml related things, so the
settings page is not bloated. anyway it looks like the the ui isnt enough to edit many other parts of
parser.toml. also build ui for them"; and the owner's answers: the title bar, named *parse rules*; *Count
and Forget*; *Delete, with a guard*; *Boxes only*.

**Applies to.** [Parse rules](../ui/parse-rules.md), [Settings](../ui/settings.md),
[parser](../rules-file/parser.md).
Since [D-UI-46](#d-ui-46--parse-rules-logos-by-their-hash-while-editing-not-couriers-edited-there-too), the
not-courier images are edited one by one in **Edit**, and **Forget** is gone.

## D-UI-41 — The Plan screen is the Sort screen

**Decision.** The screen after reading, with the sort rule, the label groups and **Save batch**, is called the
Sort screen; its button on Repeated orders reads **Continue**. The code keeps its old names until it is
rewritten.

**Why.** The owner's words (2026-12-16): "dont name the page as plan, name it sort. naming it plan is so
strange, because its only plan once, reuse later".

**Applies to.** [Sort](../ui/sort.md), [Repeated orders](../ui/duplicates.md), the changelog.

## D-UI-42 — Parse rules: a tab a part, tables, forms in place, Enabled on top

**Decision.** The Parse rules page of [D-UI-40](#d-ui-40--parse-rules-every-part-of-parsertoml-in-boxes-on-a-page-of-its-own)
shows one part at a time, a tab each: Couriers, Label profiles, Order ID, Ship by, Packing list. The
couriers and the label profiles are tables with column heads and **Change**, as Cleanup and Check data; the
rule lists are their boxes, edited in place. A courier or a profile is edited in place of its table, never in
a dialog over the page, with the foot band every form has: **Delete**, *Unsaved changes*, **Cancel**,
**Save**. Whether a profile is read is a switch on top of its form, apart from what it reads, named *Enabled*
or *Disabled*.

**Why.** The owner's words (2026-12-16): "i think the couriers could just use table layout. the then label
profiles is ugly. it displays so many infos and its messy. same for order ids and ship by too. the edit
label profiles actually looks fine. but i dont like that its a dialog inside a bigger dialog. and the use
should just be enable or something. no one calls that option as "use""; then "or make the enable or
disable separate, not in the middle, but on top or something".

**Applies to.** [Parse rules](../ui/parse-rules.md).
## D-UI-43 — Label profiles compared in one table; a row opens its form beside every profile

**Decision.** The Label profiles tab of [D-UI-42](#d-ui-42--parse-rules-a-tab-a-part-tables-forms-in-place-enabled-on-top)
is one table made for comparing: each courier a bold row with **+ Add**, kept under the column heads while
its profiles scroll, its profiles indented under it with their tracking IDs (the words they are read after,
then the pattern as code, mono in a box), keywords and logo count. No courier column and no **Change**: a
row, on this tab and on Couriers, opens its form wherever it is pressed. A profile's form stands beside every
courier and profile, so another opens in one press (unsaved changes asked first); the page scrolls, the
list stays in view beside the form. Wherever a courier's profiles are listed (this table, the list beside the
form, the Couriers tab, the logo question's buttons) they stand A–Z, case ignored, numbers in number order;
`parser.toml` keeps its own order, which reading labels follows. The profile form's foot gains **Reset** (the boxes back as written, the form stays) before
**Cancel**; a list's form, which has no table to go back to, has **Reset** in place of **Cancel**. A profile
is shown elsewhere as its courier and its name, *SPX · Hemat*. It replaces the Label profiles table of
D-UI-42.

**Why.** The owner's words (2026-12-16), look 3: "show more infos there. now its tiring to check each
profile by pressing change. also test couriers with multiple label profiles. i think it will get messy real
quick." Of the arrangements drawn, the owner kept the table, "comparisons is so easy", but "display for
tracking id is bad. we would normally read it better with <caption>: <pattern>", without "courier field on
the side"; liked a tree view where "editing is just 1 click away", while "info comparing should be a higher
priority". Then: "in addition to monospace font, i would prefer it to be displayed like inline code blocks",
"no need for change button i think. just open edit view on row press", and of the three ways to edit, the
tree beside the form: "i think 1 is good. i would also like a save, discard/reset, cancel". Cards per
courier and one-row couriers were drawn and dropped. On profile names: "is the profile names sorted? it
better be", "i mean at the ui"; asked whether *Default* stands first, the owner chose plain A–Z.

**Applies to.** [Parse rules](../ui/parse-rules.md).

## D-UI-44 — Parse rules: View or Edit on top; Save stays; adding only in Edit

**Decision.** The Couriers and Label profiles tabs are viewed or edited, by **View** / **Edit** at the right of
the tabs. Viewed, the tables are text to read, select and copy, with no button: a row opens nothing, and
nothing is added there. Edited, the tab is the
form beside the list of every courier, or every courier with its profiles; **Edit** opens the first, the list
opens another. **Save** keeps the form open, drawn as written; **View** (or Esc) brings the table back, so the
forms have no **Cancel**. Adding is in **Edit** only: a courier's **+** (an icon alone, *Add a label
profile* on hover) at the right of its head in the list opens a new profile in its form, and **+ New
courier** under the list a new courier. The profiles'
table has set column shares (the name about a fifth, the tracking ID two fifths, the keywords the rest, the
logo count narrow), so the columns stand alike whatever the text. It replaces the row press, **+ Add** after
the courier's name and **Cancel** of [D-UI-43](#d-ui-43--label-profiles-compared-in-one-table-a-row-opens-its-form-beside-every-profile).

**Why.** The owner's words (2026-12-16), look 4: "the add button looks uglier than expected. the position is
not good. on save, stay on this view. add back button so i can stay in edit mode", then "or just make a button
on top for edit/view. currently when viewing, its not possible to select and copy the text because when
releasing the click, it will go to the edit view. so add button will go to edit view. maybe also show me the
add button right aligned with just a + icon", and "at the label profile view, the column size looks weird,
like its not evenly distributed". The arrangement was the agent's pick from these words; Couriers got the
same, so the two tabs work alike. The agent first also put a **+** on each courier's row of the viewed
table and **+ New courier** under the viewed Couriers table; the owner's words (2026-12-16): "why even add +
button on view mode", so the viewed tables have none.

**Applies to.** [Parse rules](../ui/parse-rules.md).

## D-UI-46 — Parse rules: logos by their hash while editing; Not couriers edited there too

**Decision.** In **Edit**, a label profile's logos are rows of **Hash** (monospaced) and **Description**, with
**×** and **+ Add**, shown even when it has none; a logo is moved by adding its hash in the other profile
and taking it out of this one. The hash is never shown in the viewed table. The images that are not
couriers are opened from *Not couriers* at the end of the list beside the profile form, set apart by a
rule, with the same rows; saved empty, every one is forgotten. The viewed tab still counts them under the
table, with no button. The bar of tabs and **View** / **Edit** stays in view while the page scrolls. It replaces the not-courier images' **Forget** of
[D-UI-40](#d-ui-40--parse-rules-every-part-of-parsertoml-in-boxes-on-a-page-of-its-own); their count
stays.

**Why.** The owner's words (2026-12-17): "there is a gap in the parser.toml editing. i cant move a known
logo between label profiles. make the hash also visible in edit mode. only in edit mode. check if there are
any other gaps in editing". The other gaps the agent found: a logo could not be added to a profile at all,
so a new profile could get none; the images that are not couriers could only be forgotten all at once, by a
button on a viewed tab, which [D-UI-44](#d-ui-44--parse-rules-view-or-edit-on-top-save-stays-adding-only-in-edit)
keeps free of buttons. Their place in the list was the agent's pick. Then: "i notice that scrolling will
making the top bar at parse rule go up. make it still stay".

**Applies to.** [Parse rules](../ui/parse-rules.md).

## D-UI-47 — The dates before: a tick before the read, and Check on the Day screen

**Decision.** Beside **Read labels**, a tick *Check the 7 dates before*, off for each new batch and each
amend: ticked, the read checks the 7 dates before after its last page. Orders found keep the batch
on New batch until **Continue**; none found, it goes on as before. The Sort screen lists what it found, or
*Saved on the 7 dates before: none*. A check that fails
keeps the read on the file list with why, and **Check** there. **Check** after a read stays. The Day
screen has **Check** in its bar, before **Day summary**, off while the date has no order: it looks for
every order the date saved on the 7 dates before and lists each under the bar as the New batch list does,
until the date or its orders change. Nothing of either is stored.

**Why.** The owner's words (2026-12-17): "where is the button to check orders from the past 7 days? when
reading orders", "the check option is supposed to be there on adding batch even before reading. then after
saving too on day screen, just a simple check button." A read with nothing to warn about went straight to
the Sort screen, so **Check** under the list was never seen. The owner chose the tick from a tick or a
button that reads then checks, and then the whole date over each batch card: "checking per day would be
better", "so no need to guess which batch". The wait for **Continue** is the owner's (2026-12-21): "if there
is any orders saved on 7 dates before, stay at read page first, then only move to next view after i press
continue". The tick stays the only look at other dates: a file that a batch of an earlier date read is not marked
when it is added, as the owner keeps it so (2026-12-24): "no need. i'd keep days separate. checking for another day
is an optional feature (check past 7 days)".

**Applies to.** [New batch](../ui/new-batch.md), [Day](../ui/day.md), [Repeated orders](../ui/duplicates.md).

## D-UI-48 — A courier's ID: set when it is made, shown after; a new courier alone on Parse rules

**Decision.** Every *New courier* form (Parse rules, the logo prompt, the read's questions) has a **Courier
ID** box under the name, mono, drafted from the name as it is typed (`J&T Express` → `j-t-express`, `-2`
past an ID taken) until the owner types one, and said wrong while it holds a sign other than a to z, 0 to 9
and `-`, or another courier has it. A written courier's ID is never changed: the Couriers table has a
**Courier ID** column, and the courier form shows it as text with why it stays. On Parse rules, **+ New
courier** asks the name and the ID only, and the courier comes with no label profile; the read's questions
still make one named *Default* from the tracking ID typed, which names the label they ask about. Found while
checking every flow of the page, and put right in the same change: the couriers stood in the file's order,
not A–Z as the page is drawn; a new label profile could not be saved until something in it was changed.

**Why.** The owner's words (2026-12-17): "when creating new courier, there is no way to set courier id",
"there is no way to see courier id", "new courier forces me to enter tracking id. it doesnt make sense. i
should be able to just create a new courier without label profile", "check again all ui flow of parse
rules". The ID box on the questions' forms too, and the ID fixed once written (saved orders and sort rules
hold it), were the agent's reading of those words.

**Applies to.** [Parse rules](../ui/parse-rules.md), [New batch › The logo prompt](../ui/new-batch.md#the-logo-prompt),
[parser](../rules-file/parser.md).

## D-UI-49 — The read never stops to ask; problems and warnings apart, a problem fixed by its Fix

**Decision.** This replaces the questions after the read ([D-APP-59](app.md)) and the one warnings card of
[D-UI-39](#d-ui-39--a-reads-warnings-counted-by-kind-the-details-a-table-per-file). **Read labels** reads
every file page by page and never stops to ask. Each file then says beside its name *OK*, *3 problems* in
red or *2 warnings* in amber (a page or an order counted once, a problem before a warning), and under the
list stand two cards, a row a kind with its count, each opening the table of its orders and pages:

- **Problems**, each with **Fix**: an unknown logo, a page with no Order ID, an unknown courier, no tracking
  ID, a shop with no account, copies that differ. **Fix** asks that row's questions one at a time, with the
  page beside them, **Skip** and **Close**; an answer goes into the batch at once, but the list stays as read
  until **Read labels**, the row saying *13 fixed*.
- **Warnings**, with nothing to fix: pages left out, packing lists, no area, values given by hand, no
  packing list, a split label, a slip total that differs, repeats left out, orders saved in an earlier batch,
  files holding the same orders. A read with warnings only waits for **Continue** too *(since
  0.12.0-alpha.4; before, it opened the Sort screen)*.

**Read labels** is always pressable and reads the files with problems first, showing them as soon as they
are read, then the rest. With problems left, **Ignore and continue** goes on to the Sort screen, where the
two cards stand as *Problems ignored* and *Warnings*.

Since 0.11.0-alpha.6 a file has the marks of its findings (*P1*, *W1*) beside its name in place of the counts, and each
line of the cards names its files; [New batch](../ui/new-batch.md#after-the-read) holds what is built.

**Why.** The owner's words (2026-12-18): "read a file. page by page, dont stop to ask", "list down all
problems below the pdf list. each pdf will just show a ok or N problems or N warnings beside it", "each
problem is grouped … [fix] … so they allow user to update parse rules and other things then retry the
read", "the read button is always pressable (recheck)", "read always re-read pdfs with problems first",
"warning and problem is different … warnings only can proceed to sort page", and the button named
*Ignore and continue* "so theres an awareness that problems are ignored". After a Fix the list waits for
**Read labels**, and the files with problems show as soon as they are read: the owner's answers. The wait on
warnings (2026-12-24): "when reading, if there are any warnings, the page will stay there and user will need to
press continue to move to the sort page. so i dont need to press back to see which pdf has problems and press
continue again".

**Applies to.** [New batch](../ui/new-batch.md), [Sort](../ui/sort.md), [02 Read](../workflow/02-read.md),
[Messages](../ui/messages.md).

## D-UI-50 — The Sort screen: a rule to pick and groups to untick, nothing else

**Decision.** For one batch the Sort screen changes two things only: the sort rule picked, with **Edit**
beside it opening that rule on Sort rules, and **Use** unticking a group. Moving a group, **Add Group**,
the file name boxes, the batch's label order with **Change**, and a group's own label order are gone; a
group PDF's name is shown as text, and a row's ▸ opens its order contents only. The shops, the input PDFs,
the problems ignored, the warnings and the dates before stay. A saved sort rule rebuilds the plan at once.
A batch saved with such changes before keeps them: its amend plans with its groups as saved.

**Why.** The owner's words (2026-12-18): "actually it used to allow custom rules for a batch but now the
editing support is very limited. and ui is sort of a heavily trimmed down version of sort rule page that is
not useful for customizing rules. basically its useless and ugly for daily use"; then the owner's choice,
*Rule pick + untick only*. **Edit** beside the rule, in place of a button under the groups, was the agent's.

**Applies to.** [Sort](../ui/sort.md), [03 Plan](../workflow/03-plan.md), [D-RULES-7 and D-RULES-9](rules.md).

## D-UI-51 — The logo question boxes its logo; the courier question names every logo's courier

**Decision.** The label page beside the logo question (New batch and Check data) has a box drawn round the
logo being asked about, so the owner sees which of the page's header images it is. When a page's logos
name two couriers, the courier question says both (*The logos say Anteraja and IDX, the tracking ID matches
IDX.*) in place of *no logo says which*, both couriers' buttons in bold, and the problems table says
*Logos Anteraja and IDX*. Neither stores anything.

**Why.** A walk from empty parse rules: a shop's strip, asked first while its courier did not exist yet,
was answered **New courier** and became that courier's logo; every later label carrying the strip and its
real courier's logo was asked *Which courier?* with *no logo says which*, which hid the cause. The owner's
answer (2026-12-18): "q1 both".

**Applies to.** [New batch](../ui/new-batch.md), [Check data](../ui/check-data.md),
[courier](../labels/courier.md).

## D-UI-52 — An answer for this batch only says Parse rules keep it

**Decision.** Under the courier question and the Order ID and tracking-ID questions, the line about the
answer reads *For this batch only. To remember it for every batch, change Parse rules.*

**Why.** An answer counts for one batch, so the next batch asks again. The owner's words (2026-12-18): "i
think there should be a text where it says to permanently remember rules, change parse rules. if not,
people might get confused why it keeps on asking". The wording is the agent's.

**Applies to.** [New batch](../ui/new-batch.md).

## D-UI-53 — Every parse rule set from the app

**Decision.** What a walk of Parse rules and the read's questions found unset or set blindly is set in the
app:

- The logo question has a button for a courier with no label profile; pressing it makes its profile
  *Default* with that logo.
- **Add pattern** and **Change pattern** have a *Text before* box: the words printed just before the ID, empty for
  anywhere. **Change pattern** names the label profile it changes, or says it makes one.
- A pattern's rows on Parse rules have an **Example ID** box that says which row fits it, never saved.
- The keywords' hint says they work only on a label with no image at its top, a shop strip counting.
- Two read warnings say a rule does not fit: an order with no ship-by date read, and a page kept with an
  order that shows no label and no items (a packing list whose heading no rule names).
- **Move to** on a logo's row gives it to another profile or to *Not couriers* at once.
- **Edit** is on with empty parse rules, the profiles' table says there is no courier yet, and *Not
  couriers* is always shown.

The second gap is closed and not built: the logo question keeps a new logo by its byte hash, so a masked
logo answered there is not kept by its appearance hash, as the one masked logo in `parser.toml` is. In the
owner's 42 dates that masked logo printed under a single byte hash, and the owner left it as it is ("sure",
2026-12-18). If one is ever drawn anew, the logo question asks once more.

**Why.** The owner's words (2026-12-18): "everything settings must be possible to fill in within the app
itself, with a sensible way, dont make it unintuitive." The nine gaps were Q-APP-33; the owner's answer:
"q4 yes". The wording, the places and the two warnings' conditions are the agent's. Every label in the
owner's data prints a ship-by date (27,046 of 27,046 orders), and neither warning fires on the last 10
dates (4,964 orders).

**Applies to.** [Parse rules](../ui/parse-rules.md), [New batch](../ui/new-batch.md),
[parser.toml](../rules-file/parser.md), [02 Read](../workflow/02-read.md),
[outcomes](../workflow/outcomes.md), [messages](../ui/messages.md).

## D-UI-54 — On New batch a read's warnings stand under their file

**Decision.** This changes where [D-UI-49](#d-ui-49--the-read-never-stops-to-ask-problems-and-warnings-apart-a-problem-fixed-by-its-fix)
puts the warnings on New batch. Under each file the read found warnings in, a line a kind: an amber ⚠ in
the file number's room, the file's own count, what it counts and ▸, which opens the table of that file's orders and pages (no File column; the
repeated copies left out open the copies' table). Holding the same orders as other files is one line,
*Same orders as file 3*, with nothing to open. Beside the name a file says *OK* or *3 problems* only. The
Warnings card is gone from New batch; the Problems card stays under the list. The Sort screen, which has no
file list, keeps its Warnings card.

**Why.** The owner's words (2026-12-19): "i think for warnings, better put in below each pdf. problem stays
below." The lines' form, the count left out beside the name and the Sort screen keeping its card are the
agent's.

Since 0.11.0-alpha.6 this no longer fits New batch: it showed which file a warning was about, and a
warning about two files now stands once on the Warnings card with both files' marks and tags; [New
batch](../ui/new-batch.md#after-the-read) holds what is built.

**Applies to.** [New batch](../ui/new-batch.md), [Messages](../ui/messages.md),
[outcomes](../workflow/outcomes.md), [Repeated orders](../ui/duplicates.md).

## D-UI-55 — The page Shops: a tab for the accounts, a tab for the item names

**Decision.** The Accounts page is **Shops**, with tabs as [Parse rules](../ui/parse-rules.md). *Accounts* is one
table of every account, its name and its shops typed in place; one **Save** writes every change together,
**Reset** puts them back, and **Delete** is asked about and done at **Save** as the others. *Item names* holds the
separators of [D-RULES-11](rules.md), one list for every shop. It replaces [D-UI-13](ui.md), one account at a
time; [D-UI-29](#d-ui-29--the-accounts-page-shows-no-dates) stands.

Since 0.11.0-beta.2 the *Accounts* tab is viewed or edited as Parse rules' couriers are: a table under **View**, and under
**Edit** one account's form beside the list. **Save** writes that account alone, and **Delete** is asked and done at once;
[Shops](../ui/shops.md#accounts) holds what is built.

**Why.** The owner's words (2026-12-21): the separators are "not really parsing, just shop naming convention";
"i think accounts ui can also be reworked/simplified for this"; "i want tabs for each scope instead of stacking
everything below. so like parse rules gets its own tabs inside it. one for accounts, one for items, for now".
D-UI-13's one account at a time held its dates and order counts, which D-UI-29 took off; what is left, a name and
one or two shops for each of 4 accounts, fits one table. The name *Shops*, the one **Save** and **Delete** waiting
for it are the agent's, accepted on the pictures.

**Applies to.** [Shops](../ui/shops.md), [accounts](../app/accounts.md), [config](../rules-file/config.md#item-names).
