# Changelog

What changed in each build, newest first. **View Changelog** in Settings › About shows the builds of the
running version's minor version (`0.9.0-alpha.1` to `0.9.x`), so after a release it shows only the
release's own entries.

How to write an entry (the tests check the form):

- Each build adds `## <version> — <date>` at the top. A release (`0.9.0`) replaces its version's alpha,
  beta and rc entries with one entry that sums up what changed since the previous release, written afresh.
- Right under the heading, before its first area, the version's marks, a line each:
  - `Migration` when the version before it cannot open what it saves (the data folder's files once this
    version wrote them, and every copy or backup of them): exactly when the build raises the X of a saved
    file's schema `X.Y`. A raise of Y is no migration: the version before still opens the date, for viewing
    only. A release is marked when any of its builds was.
  - `No longer opens <version> and older` when this version stops reading the data of an older one.
- Under it, a `### <area>` heading for each page or output the build changed, in this order: Start, Day
  screen, Reading labels, Sort screen, Group PDFs, Batch and day summary, Stats page, Summary PDFs,
  Search, Reminders, Shops, Sort rules, Parse rules, Settings, PDF viewer, Changelog, Data files, Whole app.
  (*Shops* was *Accounts* before 0.11.0-alpha.14.)
- Under an area, one `- [Kind] Headline` line per change: what the owner sees, in plain words, short,
  without a full stop. The kind is one of New (added), Improved (works better), Fixed (a fault put right),
  Changed (works differently than before) or Removed (taken out). Add `To do` (`[New, To do]`) when the
  change asks the owner for a step, once, without which something is missing or wrong; its headline names
  the step. Something that works differently or is gone is only its kind, Changed or Removed.
- The indented lines under a change are its detail: how it works or why, in a sentence or two, naming the
  buttons as the screen names them.

The X of each saved file's schema and the version that raised it last (0.8.0 for an X older than this
changelog); for `day.toml`, which **Migrate** writes, also each Y raised since and the version that
raised it, and each Y of the older X it migrates. Settings › Version support shows them. A build that raises an X or a Y changes its line here,
an X also marked `Migration`; a release names itself in place of its builds. The tests compare these lines
with the code:

- `day.toml` 4 since 0.11.0-alpha.4
- `day.toml` 3.1 since 0.9.0
- `day.toml` 3.2 since 0.10.0
- `pages.csv` 1 since 0.11.0-alpha.4
- `order-contents.csv` 1 since 0.11.0-alpha.4
- `problems.toml` 1 since 0.11.0-alpha.4
- `summary.toml` 1 since 0.11.0-alpha.4
- `checksum.toml` 1 since 0.11.0-alpha.4
- `parser.toml` 2 since 0.10.0
- `config.toml` 2 since 0.11.0-alpha.4
- `app.toml` 1 since 0.11.0-alpha.10
- `packing-app.toml` 1 since 0.8.0

## 0.11.0-beta.3 — 2026-12-23

### Day screen
- [New] Each group PDF shows its pages
  They stand after its orders, under them in a small window: what Print puts out, where a label of two pages counts two.

## 0.11.0-beta.2 — 2026-12-22

### Reading labels
- [Fixed] A label with no shop name no longer takes the receiver's words
  Its shop is the phone printed under Pengirim. A phone listed as a shop counts only for labels that print no shop name.
- [Improved] The account question shows the label, and its shop can be typed
  A shop read wrong is typed over as the label prints it. A text the labels do not print is refused, and nothing is saved.

### Shops
- [Changed] Accounts has View and Edit, as Parse rules' couriers
  View is one table of the accounts and their shops. Edit opens one account beside the list of all; Save writes that account, and Delete asks first.

## 0.11.0-beta.1 — 2026-12-21

### Batch and day summary
- [Changed] The pick summary shows its units at the right
  They stand in line with the orders of the order contents. Fewer item names need a second line.

### Stats page
- [Changed] The items show their units at the right
  The units and their share stand in line with the orders of the order contents and theirs.

### Summary PDFs
- [Changed] The pick pages show their units at the right
  In line with the orders of the order contents, in the PDFs of a batch, a day and the Stats page.

### Whole app
- [Changed] The first beta of 0.11.0
  The next builds of 0.11.0 are betas, and none of them changes how the data is saved.

## 0.11.0-alpha.14 — 2026-12-21

### Reminders
- [Changed] The reminders are a list instead of cards
  Two rows each: the order with where its label is, then its notes and the time it was found.
- [Improved] Notes are typed right in the list
- [Changed] × is now Delete

### Shops
- [Changed] The Accounts page is now Shops, with two tabs
  Accounts, and Item names.
- [Changed] Every account is in one table, its name and shops typed in place
  One Save writes every change together, and Reset puts them back. A shop can go to another account in one Save.
- [Changed] A deleted account is gone only at Save, which asks first
- [New] The separators an item's name is cut at can be set, in Item names
  Item names were always cut at |. They are now cut at " | " with its spaces, and more can be added, such as
  " / ". The spaces count, so 1/2 stays whole. One list for every shop, kept in config.toml.

## 0.11.0-alpha.13 — 2026-12-21

### Day screen
- [Changed] A group PDF's order contents open as the Summary's table
  In a frame of its own a small step under the group, with each content's number, variant and SKU. The row says
  its orders first again, then its contents.

### Sort screen
- [Changed] A group's order contents open as the Summary's table
  In a frame of its own a small step under the group, with each content's number, variant and SKU. The columns
  are back in their old order: orders, contents, file name.

### Batch and day summary
- [New] Each item's SKU, in the order contents and in the pick summary
- [Improved] An order content with no items says No packing list

### Stats page
- [New] Each item's SKU, in the items and in the order contents

### Summary PDFs
- [New] Each item's SKU, in the order contents and in the pick summary
  In the PDFs of a batch, a day and the Stats page.
- [Fixed] An order content with no items no longer runs into the one under it
  It says No packing list.

## 0.11.0-alpha.12 — 2026-12-21

### Day screen
- [Fixed] A group PDF's order contents line up with the row above them
  The item names stand under the group's name, the quantities under its code and the orders under its orders,
  in a small window too.
- [Changed] A row says its contents first, then its orders in bold
  So the order contents under it have more room, and fewer item names need a second line.
- [Changed] The order contents no longer have the grey of a header

### Sort screen
- [Fixed] A group's order contents line up with the group above them
  The item names stand under the group names, the quantities under the codes, and the orders under Orders,
  in a small window too.
- [Changed] The order contents use the whole width of the table
  The columns are now File name, Contents, Orders, and the variations stand under the file names, so a long
  item name rarely needs a second line.
- [Changed] The order contents no longer have the grey of the table's header
  The group's row is bold instead, so it stands out from its contents.

## 0.11.0-alpha.11 — 2026-12-21

### Day screen
- [Improved] A reminder names its page as Search does: page 5, pages 5–6

### Reminders
- [New] Each reminder shows when it was made
  Reminders made with 0.11.0-alpha.10 show none.
- [New] Created, Order ID and Label sort the list
  Press a head again to turn the order around. The ones not found stand first until you press one.
- [New] Open shows the label's PDF at its page, as on Search
- [Changed] A reminder looks for its order for 7 days
  From the day you add it until 7 days after. An order saved before or later says Not found, and its
  reminder is not shown on the Sort and Day screens. Reminders made with
  0.11.0-alpha.10 still look on every date.
- [Improved] The page looks like Search: a card for each reminder, its notes under it
  The place of the label is under Label, without the word Found, and its page stays when the PDF was
  deleted.

## 0.11.0-alpha.10 — 2026-12-21

### Day screen
- [New] A reminder stands under the group PDF its label is in
  With its notes; its page opens the PDF there.

### Sort screen
- [New] After a read, the reminders of the batch's orders stand on top
  Each with its group and its notes. They do not hold the read.

### Reminders
- [New] The Reminders page keeps orders to look out for, each with its notes
  For an order whose label is not printed yet. Each says Not found, or Found with the date, the group and
  the page, which open it. After a revert or an amend it is looked for again. A reminder stays until you
  delete it.

### Settings
- [Changed, To do] Turn Delete output PDFs on again if you use it
  Only when an earlier 0.11 alpha has opened this data folder. The setting now lives in `app.toml` and is
  not taken over from there: until it is turned on again nothing is deleted, and Settings names the old
  line in `config.toml`, which is kept and not used. Migrate takes it over from a data folder of 0.10.

### Data files
- [New] `app.toml` in the data folder keeps what the app writes by itself
  The reminders and what Delete output PDFs is set to. Every PC on the data folder shares it.

## 0.11.0-alpha.9 — 2026-12-21

### Day screen
- [Improved] A group's contents are a table: quantity, name, variation, orders

### Reading labels
- [New] Orders saved on the 7 dates before show their file and pages
  The line under the files names the files that hold them, and its table has each order's file and pages,
  page by page; the pages open the file there. The Sort screen and the Day screen's Check show them too.
- [Changed] Found orders keep the batch on New batch until Continue
  With Check the 7 dates before ticked, a read that finds orders saved before waits for Continue. When it
  finds none, the Sort screen opens as before.

### Sort screen
- [Improved] A group's contents are a table, as on Stats and Search
  Each item has its quantity, name and variation in columns of their own, and each content its orders
  under the group's.

### Settings
- [Changed] Delete output PDFs starts at 31 days
  It stays off until it is turned on. A number already saved stays as it is.

## 0.11.0-alpha.8 — 2026-12-21

### Reading labels
- [New] Open shows an input PDF in the app's viewer
  Open on a file's row shows it at its first page, at any time, even while the labels are read. In a
  finding's table the pages open the file at that page. Open with default app opens it in the PC's viewer.

### PDF viewer
- [Improved] A label page opens at its own width, also from a downloaded label file

## 0.11.0-alpha.7 — 2026-12-21

### Reading labels
- [Changed] A warning stands on one line for all its files
  Such as W1 4 orders with no packing list, naming every file that has it; its table lists them file by
  file. A problem stays one line per file. The Sort screen shows the same lines.
- [Changed] A file taken off leaves the batch; the rest can still be fixed
  Each line then says what is left of it, and a copy kept in that file moves to the next file. No file is
  read again.
- [Changed] Fix and Check still work after a file is added
  Only going on waits for Read labels, with a line under the list saying so.
- [Improved] A solved line's mark is easier to see in the dark look

### Stats page
- [New] Each item and each order content shows its share
  Items show each row's share of all units packed, Order contents each content's share of all orders,
  such as 12.4%.

### Summary PDFs
- [New] The Stats PDF shows the shares too

### Data files
- [Changed] A date's summary file no longer copies the items of each order content
  Stats reads them from the date's order contents file. A date saved by an earlier alpha keeps them until
  its next change.

## 0.11.0-alpha.6 — 2026-12-20

### Reading labels
- [Changed] Each finding is marked beside its files
  Problems are P1, P2 …, warnings W1, W2 …, beside each file they are about; the Problems and Warnings
  cards under the list name the files of each line. A click on a mark goes to its line.
- [Changed] Repeated orders say which files share them
  One line per set of files, such as 2 orders repeated: the copies in file 3 left out.
- [Changed] The files stay in the order they were added
- [Changed] Fix asks about its own line's files only
- [Changed] Taking a file off or adding one takes nothing away
  What the file solved is struck through and greyed; an added file says Not read; Read labels goes on.

## 0.11.0-alpha.5 — 2026-12-19

### Reading labels
- [Changed] Warnings stand under their file
  Under each file, a line per warning with ⚠ and that file's count; ▸ opens that file's orders. Beside the
  name a file says OK or its problems only. The Problems card stays under the list; the Sort screen keeps
  its Warnings card.

## 0.11.0-alpha.4 — 2026-12-19

Migration

### Start
- [Changed] Migrate writes each date as six files
  `day.toml` keeps what was done; each page of each input PDF has its row in `pages.csv`; things to take
  note of are in `problems.toml`; the counts in `summary.toml`. Every value saved or typed is kept. The
  stored input PDFs are read once for what older dates never held.
- [Changed] Migrate also writes the sort rules in the new format
  What they do stays the same. The old file is kept as config 1.0.toml.

### Day screen
- [Removed] Read labels again
- [Changed] A date missing one of its files cannot be changed until the file is back
  The date's card names the file. A missing `summary.toml` or `checksum.toml` is only a warning: the next
  change writes it again.

### Stats page
- [Improved] Summary of several dates reads each date's `summary.toml` alone
  The figures are the same; a year of dates reads faster.

### Settings
- [Changed] Check data's Fix never moves what was printed
  Fix writes the values the labels give into each saved page; the batch, group, output page and every
  PDF stay. A page that reads as another order stays as saved. Only a missing input PDF, or one with
  another number of pages, stops it.
- [Removed] The sort rules' section of Check data
  Every sort rule has its label order now.

### Data files
- [Changed] A date is six files in place of three
  `day.toml`, `pages.csv`, `order-contents.csv`, `problems.toml`, `summary.toml` and `checksum.toml`;
  `orders.csv` and `order-contents.toml` are gone. A batch saved anyway keeps the verifier's findings in
  `problems.toml`.
- [Changed] `config.toml` names the sort rules as the dates do
  `sort_rules`, `groups` and `order_by`; every rule has its `order_by`.
- [Improved] `problems.toml` keeps the three courier problems apart
  An unknown logo, couriers that disagree and an unknown courier: `unknown_logo`, `courier_conflict`
  and `unknown_courier`.

## 0.11.0-alpha.3 — 2026-12-18

### Reading labels
- [New] A Read after box in Add form and Change form
  The words printed just before the ID; left empty, the ID is found anywhere on the label. It is saved with
  the form, and Save first checks that it reads the ID on this label: if not, it writes nothing and says
  whether the words are missing or no ID follows them.
- [Improved] Add form and Change form say where Save writes
  "Save writes it into Parse rules: Order ID", or names the label profile, such as "J&T Express · Default".
- [Improved] A courier with no label profile has its button in the logo question
  Pressing it makes the courier's profile Default, with that logo.
- [New] Two warnings when a parse rule does not fit
  Orders with no ship-by date read, and orders kept with a page that is no label, such as a packing list
  whose heading Parse rules do not name. Each says what to add in Parse rules.
- [Improved] The pages stand under Pages, in the same place in every warning's table

### Parse rules
- [New] Move to on each logo
  Gives the logo to another courier, or to Not couriers, at once, so a logo answered wrongly is put right
  in one choice.
- [New] An Example ID box under the patterns
  Paste an ID from a label to see which pattern fits it: its box is shaded green. It is never saved.
- [Improved] A description too long for its box ends in …, shown whole on hover
- [Fixed] Edit works on empty parse rules
  It opens a new courier, or Not couriers. The profiles' table says there is no courier yet, with a link to
  Couriers, and Not couriers is always shown.
- [Improved] The keywords' hint says when they count
  Only on a label with no image at its top; a shop strip counts as one.

## 0.11.0-alpha.2 — 2026-12-18

### Day screen
- [Removed] The Reprints card
  A label is printed again from Search instead.

### Reading labels
- [Improved] The logo question boxes the logo it asks about
  On the label page beside it, so it is clear which picture of the page's top is meant.
- [Improved] Two logos that disagree are both named
  The courier question says "The logos say Anteraja and IDX", and the table says the same, so a logo
  answered wrongly before shows.
- [Improved] A batch-only answer says Parse rules keep it
  Under the courier, Order ID and tracking-ID questions, so it is clear why the next batch asks again.
- [Fixed] The repeated copies' table lists every copy its count counts
  An order whose copies differ is in it too, its first copy kept until it is picked.

### Search
- [Removed] Ticks, Select all and Reprint
  To print a label again, open its order and press Print in the viewer. Nothing records it, and
  an undo or amend no longer looks for reprints.

## 0.11.0-alpha.1 — 2026-12-18

### Reading labels
- [Changed] The read never stops to ask
  Read labels reads every file to the end. Each file then says OK, its problems or its warnings beside its
  name, and under the list the Problems and Warnings cards count each kind; a row opens the table of its
  orders and pages.
- [New] Fix beside each problem
  It asks that problem's questions one at a time, the label page beside them, with Skip and Close. An
  answer counts at once; the list shows it at the next Read labels, which reads the files with problems
  first and shows them as soon as they are read.
- [Changed] With warnings alone the Sort screen opens
  Repeated copies, orders saved in an earlier batch, no packing list and the like need no fix. With
  problems left, Ignore and continue goes on with them as they were read.
- [Removed] Skip all and Abort on the read's questions
- [Changed] The logo question laid out as the other questions
  The label page on the left, the couriers on lines of their own and I don't know, the count and Close
  at the foot, so a long list of couriers fits without scrolling.
- [Fixed] A logo found only after an answer shows its picture
  It showed only its code before.
- [Improved] Add form and Change form drafted from the ID typed
  The line under the form says whether that ID fits. A courier's form the ID does not fit is kept, the
  new one added after a |, and the draft counts the part that differs from one ID to the next.
- [Improved] Change form offered when the logo names the courier
  On an order whose tracking ID fits no form, the form to change is the courier's the logo says.
- [Fixed] A short tracking-ID form no longer reads a piece of another number
  Such as the Order ID, or the end of a tracking ID run into the next word.

### Sort screen
- [Changed] Only the sort rule and the Use tick change a batch here
  Edit beside the rule opens it on Sort rules, where groups, filters and label orders are changed, and a
  save there rebuilds the plan at once. A group's file name is shown as it will be saved, and each
  group stands on one line, its filter left to Sort rules.
- [Removed] Moving, adding and renaming groups for one batch
  The label orders too: all of these are changed on Sort rules.
- [Changed] Problems ignored and Warnings under the groups
  The same rows as after the read, without Fix; each opens its table.

## 0.10.0 — 2026-12-18

Migration

### Start
- [Changed, To do] Migrate your dates and parse rules when asked
  The first start lists the dates saved by 0.9 and the parse rules of the older format. Migrate adds the
  pages left out of each batch (none for a date saved before) and writes the parse rules as label profiles:
  the old file stays as `parser 1.0.toml`, each courier's logos and tracking ID in a profile named Default.
  Packing v0.9 cannot read the new parse rules, so update every PC together.
- [New] A change that did not finish is asked about at start
  When Packing stopped in the middle of a save, a revert, a reprint or any other change, the next start
  says what it was doing. Resume finishes it and checks it again; Discard puts the date back as it was.

### Day screen
- [New] Check looks for the date's orders on the 7 dates before
  Under the cards. What it finds is one line, an order counted once, with how many were saved the same on
  every date and how many differ; it opens a table, an order a row, with its dates and its label. It only
  warns and keeps nothing.
- [New] Each batch lists its copies and pages left out
  2 copies left out opens a table of each order's copy left out and the copy kept, then the pages in no
  copy and why, to print by hand from the input PDF. Its warnings and the input PDFs missing or changed
  open under it the same way, each under a small head.
- [Changed] Each output PDF row shows what the folder holds
  In the folder: Print and Open. Gone, its input PDFs there: both greyed, and pressing makes it again from
  its own orders' input PDFs. Gone, an input PDF it is made from gone: missing. The date's PDFs deleted:
  PDF deleted.
- [Changed] Revert takes the batch's input PDFs out of the date
  Their numbers are free again, and an amend numbers its input PDFs as if the batch were reverted first. A
  batch whose orders a reprint holds cannot be reverted, nor amended to leave those orders out.
- [Changed] A file changed outside Packing is used as it is, with a warning
  The yellow card says orders.csv was changed outside the program: it is used as it is; every change to
  the date goes ahead, and the next save writes the file again. Accept is gone. A changed input PDF is used
  as it is too; only a missing file or input stops a change.
- [Removed] Check data button
  Check data is a page of its own, in Settings.

### Reading labels
- [Changed] A page the app cannot read no longer stops the batch
  It is asked about, or left out with a warning: a packing list page, a page that is no label, a label
  with no Order ID. A label without a packing slip saves with no items.
- [New] Questions for what a label does not print
  A page with no Order ID, an order with no tracking ID, orders whose courier is unclear: type the value for
  this batch, or teach the app a form. Skip, Skip all or Abort.
- [New] A file that cannot be read is marked as soon as it is added
  Not a PDF, Password protected, Damaged PDF, the same file twice, two files with the same orders, or a
  file a saved batch read. Read labels stays grey until it is taken off.
- [New] A Warnings card counts what the read found
  Details opens a table of each file's pages and orders. The Sort screen shows the same card.
- [Changed] Every read stays on the file list, where repeated orders are settled
  Copies that print the same are kept once without asking, and a line counts those left out. An order
  printed again with another courier or tracking ID lists each copy: pick the one to save, or Leave out,
  save it later. The Repeated orders screen is gone; Continue goes on to the Sort screen.
- [New] An order saved earlier today with another label can be saved again
  It waits under Changed orders: Keep batch 1's leaves it out, or pick the new copy. One that prints the
  same is left out, named with its batch.
- [New] Check the 7 dates before, on the file list or before the read
  Check, or the tick beside Read labels, looks for the batch's orders on the 7 dates before, as on the
  Day screen; the Sort screen shows what it found too.
- [New] New courier on the logo, courier and tracking ID questions
  It asks the courier's name and ID; Add names the logo with it.
- [New] Try disabled: a label none names is tried with profiles that are off
  Each profile that fits shows with Use, for this batch only, and Enable, which switches it on and reads
  again.
- [Changed] An instant label is Gojek or Instant
  Its pickup code is its tracking ID. GKS on the label means Gojek; every other instant label is Instant.
  The question about an instant label's tag word is gone.
- [New] JNE labels are known, and a shop question can be skipped
  A new data folder knows JNE by its logo and its tracking ID. A JNE label finds its shop in its account.
  Skip saves the orders under No account.
- [Improved] Product names and buyer messages no longer change how labels read
- [Improved] The logo question shows the label page and the label profiles
- [Improved] Each file in the list shows its number
  The lines about repeats and problems name files by these numbers, and follow them when one is taken off.
- [Fixed] A word cut across two lines no longer reads with a space inside

### Sort screen
- [Changed] The Plan screen is now called Sort
- [New] The shops read, each with its orders
  One line under the header; 4 input PDFs opens each input PDF with its shops, pages and orders. A shop
  missing means its download is not in the batch.
- [New] The copies left out and the orders found on the 7 dates before
  Last, under the groups, each a line that opens its table; Change beside the copies left out returns to
  the file list. Save batch stays in view at the window's bottom.

### Batch and day summary
- [New] Each input shows its orders, its pages left out, and its warnings
  Inputs has the columns Orders and Left out. A line under a file says how many errors and warnings name
  it, and opens them. The totals stand in a Total row and on each batch's line of the day summary.

### Stats page
- [Changed] Summary in the title bar is now Stats
  The page and its PDF are named Stats. A batch's Summary and Day summary stay as they were.

### Summary PDFs
- [Changed] Saving a batch writes no summary PDF
  The Summary screen makes the summary from the saved orders; Save to PDF saves it where you choose.
- [New, To do] Remove old summary PDFs with a tool
  Run `tools/delete-summary-pdfs.py <data folder>` to list them, then add `--delete`. Close Packing first.
- [New] Each input shows its orders, its pages left out, and its warnings
  As on the screen. A shop's name no longer breaks over two lines, and a long list goes on over the page.
- [Improved] The figures count the pages not read, by the kinds there are

### Search
- [Changed] Search starts with the last 7 days, with both ID boxes
  Reset sets the dates back to it too. Fill either box; one left empty does not narrow the search.
- [Changed] An order saved again shows both copies
  The older one says Saved again in batch 2 and has no tick; a reprint prints the newer.
- [Improved] Open shows the label PDF when the group PDF was removed

### Sort rules
- [New] Read order: no label order, the labels print as they were read
  A new rule starts with it. Packing v0.9 cannot open a date or sort rules saved with it.
- [Removed] Use legacy order button
- [Changed, To do] Add Instant where a filter names Gojek and Grab
  Instant labels are no longer Grab, so such a filter no longer catches them.
- [Improved] A group's buttons stand by the group on a big screen
  The panel fits its rule, with Save under it; a name has room for 40 letters.

### Parse rules
- [New] Parse rules in the title bar: how labels are read
  Tabs for Couriers, Label profiles, Order ID, Ship by and Packing list, each a table to view and copy;
  Edit opens each one's form beside the list. Couriers moved here from Settings.
- [New] Label profiles: a courier's label layouts, each with its own clues
  Compared in one table, each with an Enabled switch; a courier's first is named Default. Off reads labels
  as if the profile were not there.
- [New] Each courier's ID, set on a new courier and shown after
  New courier drafts it from the name; it cannot change once saved. New courier makes no label profile:
  add one with its + under Label profiles.
- [New] Logos and the images that are not couriers, by their hash
  In Edit, each shows its hash and description, to add, move or take out.
- [New] Order ID and ship-by rules are tried in order, each with a description
- [New] Reset puts a form back as saved

### Settings
- [New, To do] Check your dates against their labels, and fix what differs
  Settings › Check data › View, then Check or Check all. Each date that differs lists the field, the saved
  value and the label's, Order IDs read wrong and pages that read differently now. Fix or Fix all writes
  those dates again from their labels, each order kept in its group, on its pages.
- [New, To do] Write the old label order into older dates and sort rules
  Check data lists each batch and sort rule saved before v0.10 with no label order; Fix writes it in.
- [New, To do] Name unknown courier logos from Check data
  A date with a logo the rules do not know shows Name. Its orders keep their courier until then.
- [Changed] The Archive page is now Cleanup, with two buttons
  Delete Output PDFs keeps the input PDFs; Delete All PDFs deletes every PDF the records name. Each asks
  first what goes, what stays and what no longer works.
- [Changed] Old dates lose only their output PDFs on their own
  Delete output PDFs of dates older than starts at 30 days and stays off until you turn it on.

### Data files
- [New] `day.toml` keeps each batch's pages left out
  Schema 3.2. Migrate writes a date saved before as 3.2; v0.9 still opens it for viewing.
- [Changed] `parser.toml` 2.0: label profiles, the reading rules in order
  It holds the Order ID, ship-by and packing-list rules the program held before. A rule written wrong is
  refused at its line.
- [Changed] `orders.csv` 2.2: a date may hold an order once per batch
- [Changed] Each change is carried out in a folder of its own until it is done
  `working\` in the data folder holds it; the date folder changes only at the end.
- [Changed] The days before old output PDFs are deleted are kept in `config.toml`
  As `delete_output_pdfs_after_days`, so every PC on the data folder does the same.
- [Changed] A `day.toml` edited by hand is read as it is, with a warning
  Its seal may be wrong or missing, and a `hash_sha256` need not be a SHA-256; the next save seals it again.

### Whole app
- [Improved] On a big screen each screen keeps its rows together
  The day, the new batch, the plan and the day summary stand in a centred column; the other pages are
  centred panels as wide as their content.
- [Improved] Lists that could run long fold into one line that opens
  Warnings, copies left out and the orders found on the 7 dates before show their count, closed at first;
  a list of many things opens as a table, a long file name cut in the middle, whole on hover.

## 0.9.0 — 2026-12-10

### Start
- [New, To do] Migrate your dates when asked
  The first start lists the dates saved by 0.8 and asks to migrate them. Migrate adds the shop names
  of each input PDF; Open read-only looks without changing anything.
- [Improved] Starts faster with many months of dates
  Only this month's dates are read at start, an older month when you open it.

### Day screen
- [New] Open shows a PDF inside the app
  Group PDFs, summary PDFs and reprints open in the app's own viewer.

### Sort screen
- [New] Change the label order for one batch
  The label order stands above the groups. A change applies to this batch only.

### Group PDFs
- [New] Labels are sorted by the label order
  Each group PDF follows its group's label order, or its sort rule's. A rule without one sorts as
  in 0.8.

### Batch and day summary
- [Improved] Totals as figures, accounts and couriers side by side
  Orders, units and group PDFs at the top; each account and courier with its share.
- [Improved] Items in columns: Units, Item and Variant
  Variants shows a row per variant. Items shows a row per item; click it to see its variants.
- [New] Shops of each input PDF
  The Inputs table has a Shops column.
- [New] How the labels are sorted
  The sort rule and each group show their label order.
- [Fixed] Counts and long codes read right
  "1 order · 1 unit", and a long group code no longer runs into its name.

### Stats page
- [New] Summary of several dates
  Summary in the title bar adds up any dates, for all accounts or one: totals, orders per day as a
  chart, accounts, couriers and items. Save to PDF saves it.

### Summary PDFs
- [Improved] The pick pages are a table as on the screen
  Units, Item and Variant in columns, the item's name on every row.
- [New] Shops of each input PDF, and how the labels are sorted
  As on the screen.
- [Fixed] Counts read right
  "1 order · 1 unit", and a long group code no longer runs into its text.

### Search
- [Improved] Open shows the order's label in the app
  The group PDF opens at the order's page.
- [Changed] Reprint marks count only reprints from the order's date on
  Reprints made before an order was saved again no longer count.

### Accounts
- [Removed] The dates and their order counts
  Accounts shows each account's name and shops. To see an account's orders, use Summary.

### Sort rules
- [New] Label order: how labels are sorted inside each group PDF
  Sort by a field, then by more fields. A group can have its own. Use legacy order fills in the
  order of 0.8.

### Settings
- [New] View Changelog
  What changed in each build, newest first.
- [Improved] Version support
  Each stored file's version, and the older ones this version can migrate, with the versions that saved
  them.

### PDF viewer
- [New] A PDF viewer inside the app
  Zoom, pages, search and print. Open with default app opens the PC's viewer.

### Data files
- [New] `day.toml` keeps the shop names of each input PDF
  Schema 3.1. Dates of 3.0 get them when migrated.
- [New] Label orders are kept in `config.toml` and `day.toml`
  Files without one read as before.

### Whole app
- [Fixed] Buttons that cannot be pressed look greyed out
