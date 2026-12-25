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
  screen, Reprint, Reading labels, Sort screen, Group PDFs, Batch and day summary, Stats page, Summary PDFs,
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

- `day.toml` 4 since 0.11.0
- `day.toml` 3.1 since 0.9.0
- `day.toml` 3.2 since 0.10.0
- `pages.csv` 1 since 0.11.0
- `order-contents.csv` 1 since 0.11.0
- `problems.toml` 1 since 0.11.0
- `summary.toml` 1 since 0.11.0
- `checksum.toml` 1 since 0.11.0
- `parser.toml` 2 since 0.10.0
- `config.toml` 2 since 0.11.0
- `app.toml` 1 since 0.11.0
- `packing-app.toml` 1 since 0.8.0

## 0.12.0-alpha.7 — 2026-12-25

### Reminders

- [New] A found order shows its items, shop, courier and Printed tick
  Its tracking number and date to ship by too. Press 1 item to open the items, folded at first.
- [New] Several reminders are deleted at once
  Tick them, or the tick in the heads for all, then Delete at the right of the heads. Shift ticks the ones between.
- [Changed] An order found and not printed stands first, then the ones not found
  A reminder past its 7 days says Stopped looking.
- [Improved] Each group and page on one line, and the heads stay in view

## 0.12.0-alpha.6 — 2026-12-25

### Day screen
- [New] A past date opens read only
  + New batch, Amend, Revert and the Printed ticks wait until Read only, at the foot of the page, is switched
  off. Print still prints, without noting Sent; a PDF that is not in the folder is not made again.
- [Changed] A new batch on a past date is no longer asked about
  Switching Read only off is the answer.

### Reprint
- [Changed] A past date that is read only lists no PDF that is not in the folder

### Settings
- [Improved] Cleanup keeps its column heads in view while the dates scroll

### Whole app
- [Changed] The panel says Past dates, not Past days

## 0.12.0-alpha.5 — 2026-12-24

### Reading labels
- [Fixed] A new batch always goes into the date on the screen
  After Open in Search or Reminders on another date, New batch read for that date and saved the batch into it, while
  the screen said today.
- [Fixed] A PDF added while labels are read is no longer left out unseen
  The batch stays on the file list, which says that the file is not read.
- [Fixed] Opening another date stops the read, and asks first
  Files chosen and not read yet are asked about too, and so is closing the window while a batch is prepared.

### Whole app
- [Improved] A past day is told from today at a glance
  In the side panel today stands on its own over the past days, orange when it is open; any other open date is grey.
  Beside the date in a title stands today, yesterday or 2 days ago, with a warning icon while a batch is made there.
- [Fixed] Left open past midnight, yesterday is no longer called today
  A new batch went into yesterday without a question until the program was started again.
- [Improved] The date and the buttons at the top stay in view while you scroll
  On the Day, New batch, Sort and Summary screens.
- [Improved] An error stays in view until you close it or do something else
  It stands over the title bar. It stood at the top of the page, out of sight once scrolled and behind Search. An old one no longer stays.
- [Fixed] Closing Sort rules, Parse rules or Shops asks about unsaved changes
- [Fixed] A Printed tick that could not be saved does not stay
- [Improved] Amend says to throw away the labels already printed
- [Fixed] "Nothing saved on this date yet" is grey again, not red

## 0.12.0-alpha.4 — 2026-12-24

### Day screen
- [Removed] The number of group PDFs beside the date
- [Improved] In the window as it opens, group names stay on one line

### Reprint
- [New] The date in its title is marked when it is today

### Reading labels
- [Changed] A read with warnings waits for Continue
  You see which PDF they are about before the Sort screen opens. A read that found nothing goes on by itself.
- [Fixed] In a small window marks and file names are no longer cut off

### Sort screen
- [Changed] The shops stand by name, A to Z, without counts and in the normal size

### Whole app
- [Improved] Warnings have a warning icon, and Enter answers them with Cancel
  Before a batch is added to a day that is not today, and before anything is deleted or thrown away. Problems,
  Warnings, a missing file and a changed date file have the icon too.
- [Changed] Adding a batch to another day asks "Are you sure? … is not today."

## 0.12.0-alpha.3 — 2026-12-24

### Reprint
- [Improved] The page shown is as large as the window allows, maximized or not
  It stands in the middle over the whole height, a slim list of PDFs before it, the search and the pages to reprint
  after it. Nothing scrolls but a very long list.
- [New] Go to a page by its number
  Type it between ‹ and ›; Add puts the page shown in the list.
- [New] 7- is page 7 to the end, and -3 is pages 1 to 3
- [Fixed] The names in its list stay on one line
  The page counts beside them stand clear of the scroll bar.

## 0.12.0-alpha.2 — 2026-12-24

### Day screen
- [Removed] The pages of each group PDF
  Reprint shows them, at the right of each PDF in its list.
- [Improved] In a small window the group names have more room
- [Fixed] The counts of a PDF with a Sent mark line up with the others

## 0.12.0-alpha.1 — 2026-12-24

### Day screen
- [Fixed] The counts of a missing group PDF line up with the others

### Reprint
- [New] Print again the pages that did not print properly
  Press Reprint on the Day screen, pick the group PDF and type its pages or ranges, like 7, 9, 11-12. Print
  prints them all as one; take each off with × once it came out right, and press Print again for the rest.
  Nothing is recorded: Sent and Printed stay as they are.
- [New] Find a page there by its Order ID or tracking ID, and look at it first
  The last digits are enough. The page is shown with its IDs; ‹ and › show the one before and after, and Add
  puts it in the list.

## 0.11.0 — 2026-12-24

Migration

### Start
- [Changed, To do] Migrate your dates and sort rules when asked
  The first start lists the dates saved by 0.10 or before and the sort rules of the older format. Migrate
  writes each date as six files, its stored input PDFs read once for what older dates never held; every value
  saved or typed is kept. The sort rules do the same as before, their old file kept as `config 1.0.toml`.
  Packing v0.10 cannot read either, so copy the data folder first and update every PC together.

### Day screen
- [New] Each group PDF shows its pages
  What Print puts out, a label of two pages counted as two.
- [New] A reminder stands under the group PDF its label is in
  With its notes; its page opens the PDF there.
- [Changed] A group PDF's order contents open as the Summary's table
  In a frame of its own under the group, with each content's number, variant and SKU.
- [Improved] Check names the file and pages of each order it finds
  For the date's orders saved on the 7 dates before too.
- [Changed] A date missing one of its files cannot be changed until it is back
  The date's card names the file. A missing `summary.toml` or `checksum.toml` is only a warning: the next
  change writes it again.
- [Removed] The Reprints card
  A label is printed again from Search: open its order and press Print in the viewer.
- [Removed] Read labels again

### Reading labels
- [Changed] The read never stops to ask
  Read labels reads every file to the end. With nothing found, or warnings alone, the Sort screen opens.
  With a problem left the batch stays on the file list: fix it, or Ignore and continue goes on with it as
  it was read.
- [New] Problems and warnings are marked beside their files
  Problems are P1, P2 …, warnings W1, W2 …, a line each under the list with the files it is about; a line
  opens the table of its orders and pages. A warning is one line for all its files, and repeated orders say
  which files share them.
- [New] Fix beside each problem
  It asks that line's questions one at a time, the label page beside them, with Skip and Close; Skip all and
  Abort are gone. The list shows the answers at the next Read labels.
- [Changed] A file taken off leaves the batch, and the rest can still be fixed
  Each line says what is left of it, a solved one struck through, and no file is read again. A file added
  says Not read: Read labels goes on.
- [New] Open shows an input PDF in the app's viewer
  On a file's row, at any time, even while the labels are read. In a line's table the pages open the file at
  that page.
- [Changed] Orders found on the 7 dates before keep the batch until Continue
  With Check the 7 dates before ticked. The line names the files that hold them, and its table has each
  order's file and pages.
- [Improved] The account question shows the label, and its shop can be typed
  A shop read wrong is typed over as the label prints it. A text the labels do not print is refused.
- [Fixed] A label with no shop name no longer takes the receiver's words
  Its shop is the phone printed under Pengirim. A phone listed as a shop counts only for labels that print no
  shop name.
- [Improved] The logo question boxes the logo it asks about
  Two logos that disagree are both named, and a courier with no label profile has its button too.
- [Improved] Add form and Change form draft from the ID typed, and say more
  They say whether that ID fits and where Save writes. Change form is offered when the logo names the courier.
- [New] A Read after box in Add form and Change form
  The words printed just before the ID. Save first checks that the form reads the ID on this label.
- [New] Two warnings when a parse rule does not fit
  Orders with no ship-by date read, and orders kept with a page that is no label. Each says what to add in
  Parse rules.
- [Improved] An answer for this batch only says that Parse rules keep it
- [Fixed] A short tracking-ID form no longer reads a piece of another number
- [Fixed] A logo found only after an answer shows its picture

### Sort screen
- [Changed] Only the sort rule and the Use tick change a batch here
  Edit beside the rule opens it on Sort rules, where groups, filters and label orders are changed; a save
  there rebuilds the plan at once. A group's file name is shown as it will be saved.
- [Removed] Moving, adding and renaming groups for one batch, and its label order
- [New] The reminders of the batch's orders stand on top
  Each with its group and its notes.
- [Changed] A group's order contents open as the Summary's table
  In a frame of its own under the group, with each content's number, variant and SKU.
- [Changed] Problems ignored and Warnings stand under the groups
  The same lines as after the read, without Fix.

### Batch and day summary
- [New] Each item's SKU, in the order contents and in the pick summary
- [Changed] The pick summary shows its units at the right
  In line with the orders of the order contents, so fewer item names need a second line.
- [Improved] An order content with no items says No packing list

### Stats page
- [New] Each item and each order content shows its share
  Items each row's share of all units packed, Order contents each content's share of all orders, such as
  12.4%.
- [New] Each item's SKU, in the items and in the order contents
- [Changed] The items show their units at the right

### Summary PDFs
- [New] Each item's SKU, and the shares in the Stats PDF
- [Changed] The pick pages show their units at the right
- [Fixed] An order content with no items no longer runs into the one under it
  It says No packing list.

### Search
- [Removed] Ticks, Select all and Reprint
  To print a label again, open its order and press Print in the viewer. Nothing records it, and a revert or
  an amend no longer looks for reprints.

### Reminders
- [New] The Reminders page keeps orders to look out for, each with its notes
  For an order whose label is not printed yet. Each says Not found, or when its label was saved, in which
  group and on which page; Open shows it. A reminder looks for its order from the day you add it until 7 days
  after, and stays until you delete it.

### Shops
- [Changed] The Accounts page is now Shops, with two tabs
  Accounts, and Item names.
- [Changed] Accounts has View and Edit, as Parse rules' couriers
  View is one table of the accounts and their shops. Edit opens one account beside the list of all; Save
  writes that account, and Delete asks first.
- [New] The separators an item's name is cut at can be set, in Item names
  Item names were always cut at |. They are now cut at " | " with its spaces, and more can be added, such as
  " / ". One list for every shop, kept in `config.toml`.

### Parse rules
- [New] Move to on each logo
  Gives the logo to another courier, or to Not couriers, at once.
- [New] An Example ID box under the patterns
  Paste an ID from a label to see which pattern fits it. It is never saved.
- [Improved] The keywords' hint says when they count
- [Improved] A description too long for its box ends in …, shown whole on hover
- [Fixed] Edit works on empty parse rules

### Settings
- [Changed] Check data's Fix never moves what was printed
  It writes the values the labels give into each saved page; the batch, group, output page and every PDF
  stay. A page that reads as another order stays as saved. Only a missing input PDF, or one with another
  number of pages, stops it.
- [Removed] The sort rules' section of Check data
- [Changed] Delete output PDFs starts at 31 days
  It stays off until you turn it on. A number already saved stays as it is.

### PDF viewer
- [Improved] A label page opens at its own width, also from a downloaded label file

### Data files
- [Changed] A date is six files in place of three
  `day.toml` keeps what was done, `pages.csv` a row for each page, `order-contents.csv` the items,
  `problems.toml` things to take note of, `summary.toml` the counts and `checksum.toml` the fingerprints.
  `orders.csv` and `order-contents.toml` are gone.
- [Changed] `config.toml` 2.0 names the sort rules as the dates do
  `sort_rules`, `groups` and `order_by`; every rule has its `order_by`.
- [New] `app.toml` in the data folder keeps what the app writes by itself
  The reminders and what Delete output PDFs is set to, which Migrate takes over. Every PC on the data folder
  shares it.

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
