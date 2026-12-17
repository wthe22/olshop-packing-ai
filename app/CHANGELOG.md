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
  Search, Accounts, Sort rules, Parse rules, Settings, PDF viewer, Changelog, Data files, Whole app.
- Under an area, one `- [Kind] Headline` line per change: what the owner sees, in plain words, short,
  without a full stop. The kind is one of New (added), Improved (works better), Fixed (a fault put right),
  Changed (works differently than before) or Removed (taken out). Add `To do` (`[New, To do]`) when the
  change asks the owner for a step, once, without which something is missing or wrong; its headline names
  the step. Something that works differently or is gone is only its kind, Changed or Removed.
- The indented lines under a change are its detail: how it works or why, in a sentence or two, naming the
  buttons as the screen names them.

The X of each saved file's schema and the version that raised it last (0.8.0 for an X older than this
changelog); for `day.toml`, which **Migrate** writes, also each Y raised since and the version that
raised it. Settings › Version support shows them. A build that raises an X or a Y changes its line here,
an X also marked `Migration`; a release names itself in place of its builds. The tests compare these lines
with the code:

- `day.toml` 3 since 0.8.0
- `day.toml` 3.1 since 0.9.0
- `day.toml` 3.2 since 0.10.0-alpha.12
- `orders.csv` 2 since 0.8.0
- `order-contents.toml` 1 since 0.8.0
- `parser.toml` 2 since 0.10.0-alpha.16
- `config.toml` 1 since 0.8.0
- `packing-app.toml` 1 since 0.8.0

## 0.10.0-beta.4 — 2026-12-17

### Day screen
- [Changed] A file changed outside Packing is used as it is, with a warning
  The yellow card says orders.csv was changed outside the program: it is used as it is; every change to the date goes ahead, and the next save writes the file again, so the card goes. Accept is gone. A file that does not agree with day.toml is still named as damage, and a missing one still takes no change until Read labels again.
- [Changed] A changed input PDF is used as it is, with a warning
  Amend, reprint, Read labels again and a missing group PDF use it; only a missing input stops them.

### Data files
- [Changed] A day.toml edited by hand is read as it is, with a warning
  Its seal may be wrong or missing: the Day screen says day.toml was changed outside the program: it is used as it is, and the next save seals it again.
- [Changed] A hash_sha256 in day.toml that is not a SHA-256 is read
  Any text but an empty one: a hand-made date opens, and its input is warned about as changed.

## 0.10.0-beta.3 — 2026-12-17

### Reading labels
- [New] New courier asks the courier's ID too
  On the logo, courier and tracking ID questions. The ID is drafted from the name; it is how saved orders and sort rules name the courier, and it cannot change once saved.

### Parse rules
- [New] Each courier's ID: set on a new courier, shown after
  Couriers has a Courier ID column, and a courier's form shows its ID. New courier drafts one from the name; it can be typed over, and one already used or with signs other than a to z, 0 to 9 and - is refused.
- [Changed] New courier asks only the name and the ID, and makes no label profile
  The courier's label profiles are added after, with + on its line under Label profiles.
- [Fixed] Couriers are listed A to Z
- [Fixed] A new label profile saves as it opens
  Save was off until something was changed, so a new profile kept as it was could not be saved.

## 0.10.0-beta.2 — 2026-12-17

### Day screen
- [New] Check looks for the date's orders on the 7 dates before
  In the bar, before Day summary. It lists each order found with its date, batch and whether the label is the same; it only warns and keeps nothing.

### Reading labels
- [New] Check the 7 dates before, a tick beside Read labels
  Ticked, the read looks for the batch's orders on the 7 dates before once its questions are answered; the Sort screen lists what it found, or none. Off for each new batch.
- [New] Try disabled: a label none names is tried with profiles that are off
  On the logo, courier and tracking ID questions, while a profile is off. Each profile that fits shows with Use, naming those orders for this batch only, and Enable, which switches it on and reads again; Back returns to the answers.
- [Improved] The courier question: New courier on a line of its own
  Under the couriers' buttons, with Try disabled, so a long list of couriers never puts it among them.

### Batch and day summary
- [New] Each input shows its orders, its pages left out, and its warnings
  Inputs has the columns Orders and Left out. Under a file that has any, a line says how many errors and warnings name it (1 error · 29 warnings); a press on it opens them. The totals stand in the columns, in a Total row and on each batch's line of the day summary, in place of the line of pages read; a batch's line also says how many errors and warnings its files have. Warnings lists those that name no file, then how many errors and how many warnings stand under Inputs, a line each.

### Summary PDFs
- [New] Each input shows its orders, its pages left out, and its warnings
  Under each file, a line of its orders, its pages left out and how many errors and warnings name it (each only when there are any), then each of them. A shop's name no longer breaks over two lines. A file with many goes on over the page under its name, and on the day summary a long batch too, under its name again, no longer leaving a page half empty.
- [Fixed] Why pages were left out names only the kinds there are
  (1 repeat, 2 not read), no longer (1 repeats, 0 saved earlier).

### Parse rules
- [New] A logo is added or moved by its hash
  In Edit, a profile's logos show their hash and description, with + Add and ×. To move one, add its hash in the other profile and take it out of this one.
- [Improved] Not couriers are edited one by one
  In Edit, Not couriers at the end of the list shows each image by its hash, to describe, add or take out.
- [Removed] Forget under the viewed label profiles
- [Improved] The tabs stay at the top while the page scrolls
- [Improved] A long name in the list beside a form wraps, so two alike stay apart

## 0.10.0-beta.1 — 2026-12-17

### Whole app
- [Changed] The first beta of 0.10.0
  The program is the same as 0.10.0-alpha.20; only its version changed, to v0.10.0-beta.1. The next builds of 0.10.0 are betas.

## 0.10.0-alpha.20 — 2026-12-16

### Settings
- [Fixed] Version support: the old Parse rules format runs from v0.8.0
  `parser.toml` 1.0 was saved by v0.8.0 to v0.10.0-alpha.15; the row showed v0.10.0-alpha.16 to v0.10.0-alpha.15.

### Changelog
- [Fixed] The words of the 0.10 builds show without star marks

### Whole app
- [Improved] On a big screen each screen keeps its rows together
  The day, the new batch, the plan and the day summary stand in a centred column; Search, Stats, Accounts, Settings, Cleanup, Check data and the changelog are centred panels as wide as their content. A smaller window looks as before.

## 0.10.0-alpha.19 — 2026-12-16

### Sort rules
- [Improved] A group's ↑, ↓ and delete stand right after Boxes and Text
  As the label order's rows have theirs, so on a big screen they stay by the group; a name has room for 40 letters.
- [Improved] On a big screen the panel fits its rule
  Centred, with Save under the rule, not across the window.

### Parse rules
- [New] View and Edit at the right of the tabs
  Viewed, the couriers and profiles are tables whose text can be selected and copied. Edited, each has its form beside the list of them.
- [Changed] Save keeps the form open; View goes back
  There is no Cancel; Esc goes back too, asking first when something is not saved.
- [Changed] Adding is in Edit: a courier's + in the list adds a profile
- [Improved] The profiles' columns keep even widths
  A long pattern or many keywords no longer push the other columns aside.
- [Improved] On a big screen the panel fits its tables and forms
  The list beside a form fits the window, with + New courier always in view; name, logo and keyword boxes keep a reading width.

## 0.10.0-alpha.18 — 2026-12-16

### Start
- [New] Parse rules of an older format are migrated
  Migrate keeps the old file as `parser 1.0.toml` and writes the new one, each courier's logos and tracking ID in a label profile named Default.

### Reading labels
- [Changed] Logo buttons show SPX · Hemat when a courier has two profiles
  A courier with one profile shows its name alone.

### Parse rules
- [Improved] Label profiles are compared in one table
  Each courier with its profiles under it: tracking IDs as No. Resi: and the pattern, keywords and logos side by side.
- [Changed] A row opens its form; there is no Change
- [Improved] A courier's profiles stand A–Z
  In the table, beside the form, on Couriers and on the logo buttons; `parser.toml` keeps its order.
- [Improved] A profile's form has every profile beside it
  Another one opens in one press; unsaved changes are asked about first.
- [New] Reset puts a form back as saved
  On a profile's and a courier's form, and in place of Cancel on Order ID, Ship by and Packing list.
- [Changed] A courier's first profile is named Default
  Names need to differ only within one courier. Profiles already named after their courier keep their names.

## 0.10.0-alpha.17 — 2026-12-16

### Parse rules
- [Changed] A tab for each part of the rules
  Couriers, Label profiles, Order ID, Ship by and Packing list, one at a time.
- [Improved] Couriers and label profiles are tables
  A courier's row shows its label profiles; the profiles stand by courier, a disabled one greyed.
- [Changed] A courier or a profile is edited in place of its table, not in a dialog
  Save stays grey until something changes; leaving a tab with changes asks first.
- [Changed] Use is now an Enabled switch on top of the profile

### Settings
- [Improved] Check data's Check all carries on where Stop left off
- [Fixed] Name on Check data no longer checks dates on its own
  The date says 1 courier logo named: check again until its Check or Check all.

## 0.10.0-alpha.16 — 2026-12-16

Migration

### Start
- [Changed, To do] Rename parser.toml to keep it as a backup
  The start and Read labels ask for it once: Packing then writes a new one. Logos named before are
  asked about again.

### Reading labels
- [Improved] Product names and buyer messages no longer change how labels read
  Packing List, instant or a SKU like GKS-01 in a product row is passed over.
- [Changed] The logo question's buttons are the label profiles

### Parse rules
- [New] Label profiles: a courier's label layouts, each with its own clues
  Off reads labels as if the profile were not there, and its logos are asked about again.
- [New] Order ID and ship-by rules are tried in order; rows move up and down
- [New] Each rule and logo can have a description
- [Changed] A courier's form holds only its name
  Its tracking IDs and keywords are in its label profiles. Delete takes its profiles out too.
- [Changed] A logo is forgotten on its own, with its × in its profile
- [Changed] Prints is now Keywords

### Data files
- [Changed] `parser.toml` 2.0: label profiles, rules in order, ship-by formats
  A ship-by rule names its format as `%d/%m/%Y`. A rule written wrong is refused at its line. A newer
  2.x file is read, its new keys passed over and kept.

## 0.10.0-alpha.15 — 2026-12-16

### Settings
- [Improved] Check data puts right an Order ID an older version read wrong
  Each order is paired with its label by its page: a wrong Order ID shows as Order ID: … → …, and
  Fix writes the label's.
- [New] Check data lists the pages that read differently now
  A page left out before that reads as an order now, to print by hand, or a saved order whose page reads
  as no order. Fix leaves them as they are.

## 0.10.0-alpha.14 — 2026-12-16

### Sort screen
- [Changed] The Plan screen is now called Sort
  Its button on Repeated orders reads Continue.

### Parse rules
- [New] Parse rules in the title bar: how labels are read, in boxes
  The couriers, the Order ID, the ship-by date and the packing list, each with Change.
- [New] A courier's caption and the words it prints can be changed
- [New] A courier's logos can be forgotten, and a courier deleted
  Forget takes its logos out: the next read asks about them again. Delete is grey while a sort rule
  picks the courier.
- [New] The images that are not couriers can be forgotten

### Settings
- [Changed] Couriers moved to Parse rules

## 0.10.0-alpha.13 — 2026-12-16

### Reading labels
- [Changed, To do] Add the new lines to parser.toml
  Read labels stops and shows the lines to add: delete the gojek and grab `instant_tags`, add the
  Instant courier, `[order_id]`, `[ship_by]` and `[packing_list]`. Show opens the file.
- [Changed] An instant label is Gojek or Instant
  Its pickup code is its tracking ID. GKS on the label means Gojek; every other instant label is
  Instant, as its courier often changes after printing.
- [Removed] The question about an instant label's tag word

### Sort rules
- [Changed, To do] Add Instant where a filter names Gojek and Grab
  Instant labels are no longer Grab, so such a filter no longer catches them.

### Settings
- [Changed] Couriers shows Read after Kode Pengambilan under Gojek and Instant

### Data files
- [Changed] `parser.toml` holds the Order ID, ship-by and packing-list rules
  The program held them before. `instant_tags` is no longer read.

## 0.10.0-alpha.12 — 2026-12-15

### Day screen
- [New] Left out ▸ lists the pages left out
  By file and page, to print by hand from the input PDF.

### Reading labels
- [Changed] A page the app cannot read no longer stops the batch
  It is asked about, or left out with a warning: a packing list page, a page that is no label, a label
  with no Order ID. A label without a packing slip saves with no items.
- [New] Questions for what a label does not print
  A page with no Order ID, an order with no tracking ID, orders whose courier is unclear: type the value
  for this batch, or teach the app a form. Skip, Skip all or Abort.
- [New] A file that cannot be read is marked as soon as it is added
  Not a PDF, Password protected, Damaged PDF, the same file twice, or a file a saved batch read.
  Read labels stays grey until it is taken off.
- [New] A Warnings card counts what the read found
  Details opens a table of each file's pages and orders. With nothing to warn about, the Sort screen
  opens at once; otherwise the files with something found move to the bottom.
- [Improved] A mistake in `parser.toml` names its line, with Show

### Sort screen
- [Changed] The warnings are the same card as on New batch

### Summary PDFs
- [Improved] The figures count the pages not read

### Data files
- [New] `day.toml` keeps each batch's pages left out
  Schema 3.2. A date saved before has none, and Migrate writes it as 3.2.
- [New] `parser.toml` can hold Order ID forms
  Add form on the Order ID question writes them under `[order_id]`.

## 0.10.0-alpha.11 — 2026-12-15

### Reading labels
- [New] New courier on the logo question
  Type its name; the tracking ID box is filled from the label as a regex, with a line saying whether it
  fits. Add names the logo with it. Check data's Name has it too.

### Settings
- [New] A Couriers group
  Each courier with its tracking ID form. Change renames it or puts its form right; Add makes one.

## 0.10.0-alpha.10 — 2026-12-15

### Reading labels
- [Fixed] A JNE label finds its shop in its account
  The shop question no longer asks about a shop an account already lists.
- [New] Skip on the shop question
  Its orders save under No account, the shop as the label prints it. Listing that shop in an account later
  moves them there.
- [New] A new data folder knows JNE labels
  By its logo and its tracking ID, `TG` and 10 digits. A data folder made before keeps its own `parser.toml`.

## 0.10.0-alpha.9 — 2026-12-15

### Reading labels
- [Changed] Every read stays on the file list
  Continue to the plan goes on, so what the read found can be looked at first.
- [Improved] Orders already saved today are named with their batch
  They print the same, so they are left out as before.
- [New] An order saved earlier today with another label can be saved again
  It waits under Changed orders: Keep batch 1's leaves it out, or pick the new copy.
- [New] Check looks for the batch's orders on the 7 dates before
  Each is listed with its date, batch and whether the label is the same. It only warns.

### Sort screen
- [New] The orders Check found are listed above the warnings

### Search
- [Changed] An order saved again shows both copies
  The older one says Saved again in batch 2 and has no tick; a reprint prints the newer.

### Data files
- [Changed] `orders.csv` 2.2: a date may hold an order once per batch
  Alpha.8 and older see a date with an order saved again as damaged.

## 0.10.0-alpha.8 — 2026-12-15

### Search
- [Changed] Search starts with the last 7 days
  Reset sets the dates back to it too. The viewed day is still in the Dates list.
- [Changed] Order ID and Tracking ID boxes are both there from the start
  Fill either one; a box left empty does not narrow the search.

## 0.10.0-alpha.7 — 2026-12-15

### Settings
- [Changed] Old dates lose only their output PDFs on their own
  Delete output PDFs of dates older than starts at 30 days and stays off until you turn it on. Each start
  deletes those output PDFs; the input PDFs and orders stay, so Open and Print make them again.
- [Improved] The line under it says when it runs and what stays

### Data files
- [Changed] That number is kept in the data folder's `config.toml`
  As `delete_output_pdfs_after_days`, so every PC on the data folder does the same. `packing-app.toml`
  keeps only what touches the program: the data folder and the theme.

## 0.10.0-alpha.6 — 2026-12-15

### Reading labels
- [Changed] Repeated orders are settled on the file list
  After Read labels the batch stays on the file list until nothing is left open, then Continue to
  the plan. The Repeated orders screen and its choices are gone.
- [New] A file printed again stops the read
  Two files with the same orders are both marked "Same 12 orders as file 2": take one off and read again.
- [Changed] Copies that print the same are kept once without asking
  A line under the list counts the copies left out, by file.
- [New] A changed order waits for your pick
  An order printed again with another courier or tracking ID lists each copy. Pick the one to save, or
  Leave out, save it later and read its right file as a later batch.
- [Improved] Each file in the list shows its number
  The lines about repeats and problems name files by these numbers.

## 0.10.0-alpha.5 — 2026-12-14

### Sort screen
- [New] The shops read, each with its orders
  One line under the header: "3 shops: Toko Alfa 150 · Toko Beta 56 · Toko Gamma 50". A shop missing
  means its download is not in the batch. Inputs ▸ lists each input PDF with its shops, pages and
  orders.

### Stats page
- [Changed] Its PDF is named Stats
  The header reads "Stats · All accounts · …", and the file offered is "… Stats.pdf".

## 0.10.0-alpha.4 — 2026-12-14

### Reading labels
- [Fixed] Taking a file off keeps the other files' problems
  After a read that stopped, × takes off only that file's problems; the others stay on their files
  and the line under the list counts them again. Adding a file keeps them too.
- [Fixed] Repeated orders stay on the right files
  Their G1 marks follow each file when one is taken off or added. A repeat stays while two of its
  copies are still listed, and the files are numbered as the list now stands. Review the repeats
  shows only for the files that were read.
- [Fixed] Same file as goes when that file is taken off

### Stats page
- [Changed] Summary in the title bar is now Stats
  The page it opens is titled Stats. A batch's Summary and Day summary stay as they were.

## 0.10.0-alpha.3 — 2026-12-11

### Start
- [New] A change that did not finish is asked about at start
  When Packing stopped in the middle of a save, a revert, a reprint or any other change, the next start
  says what it was doing. Resume finishes it and checks it again; Discard puts the date back as
  it was.

### Day screen
- [Changed] Revert takes the batch's input PDFs out of the date
  Their numbers are free again, so the next batch's input PDFs follow on with no gap. Save still
  copies them into a folder you choose first.
- [Changed] An amend numbers its input PDFs as if the batch were reverted first
- [Changed] A batch whose orders a reprint holds cannot be reverted
  Nor amended to leave those orders out: the message names the reprint.

### Data files
- [Changed] Each change is carried out in a folder of its own until it is done
  `working\` in the data folder holds the change, its `operation.toml` written once with everything it
  needs and its `progress.txt` a line a step. The date folder changes only at the end.

## 0.10.0-alpha.2 — 2026-12-11

### Day screen
- [Changed] Each output PDF row shows what the folder holds
  In the folder: Print and Open. Gone, its input PDFs there: both greyed, and pressing makes it again.
  Gone, an input PDF it is made from gone or changed: ⚠ missing. Gone, the date's PDFs deleted: PDF deleted.
- [Improved] A group PDF is made again from its own orders' input PDFs
- [Removed] The grey line Output PDFs removed

### Summary PDFs
- [Changed] Saving a batch writes no summary PDF
  The Summary screen makes the summary from the saved orders; Save to PDF saves it where you choose. A
  summary PDF in a date folder is an other file.
- [New, To do] Remove old summary PDFs with a tool
  Run `tools/delete-summary-pdfs.py <data folder>` to list them, then add `--delete`. Close Packing first.

### Settings
- [Changed] The Archive page is now Cleanup, with two buttons
  Delete Output PDFs keeps the input PDFs; Delete All PDFs deletes every PDF. Each asks first what goes,
  what stays and what no longer works. The choice beside Archive is gone. Settings reads Delete all PDFs
  of dates older than 60 days; their orders stay.
- [Changed] Cleanup's columns sit in one row
  Date, Orders, Inputs, Outputs, Data, Other, Total and a state: All PDFs deleted or Output PDFs deleted.
  Inputs and Outputs show the size with the PDF count under it.
- [Improved] Dates that are not next to each other show as spans
  The foot and the question say 24–26 Nov, 28 Nov, 1–3 Dec 2026; many spans give the first and last date
  and how many.
- [Changed] Cleanup deletes only the PDFs the records name
  Every other file stays and counts under Other.

## 0.10.0-alpha.1 — 2026-12-10

### Day screen
- [Removed] Check data button
  Check data is now a page of its own, in Settings.
- [New] A date whose output PDFs were removed says so
  Open and Print write a group PDF, summary or reprint again from the label PDFs.

### Reading labels
- [Fixed] A word cut across two lines no longer reads with a space inside
  A variant printed as `Chrome,Yamah` and `a` on the next line reads `Chrome,Yamaha`.
- [Improved] The logo question shows the label page the logo is on

### Search
- [Improved] Open shows the label PDF when the group PDF was removed

### Sort rules
- [New] Read order: no label order, the labels print as they were read
  Remove every row of a label order; Sort by adds one back. A new rule starts with Read order. Packing
  v0.9 cannot open a date or sort rules saved with it, so update every PC together.
- [Removed] Use legacy order button

### Settings
- [New, To do] Check your dates against their labels, and fix what differs
  Settings › Check data › View, then Check. Each date that differs lists the field, the saved value and
  the label's. Fix or Fix all writes those dates again from their labels.
- [New, To do] Write the old label order into older dates and sort rules
  Check data lists each batch and sort rule saved before v0.10 with no label order. They still print in
  the old order; Fix writes it in, so every file says its order.
- [New, To do] Name unknown courier logos from Check data
  A date with a logo the rules do not know shows Name. Its orders keep their courier until then.
- [New] Check data lists saved values that look wrong
  Stray spaces, a courier not in the rules, a shop in no account, quantity 0 and the like, by order.
- [New] Fix writes an older-format date as this version does
- [New] Check one date from its row
  Each date has its own Check; the rest keep their results.
- [Improved] Stop ends the date being read at once
  It also stops the check that runs after Name.
- [Improved] A check shows which label PDF and page it is on
  "PDF 2 of 5, page 3 of 24", the PDFs counted over the whole date. Read labels again on the Day screen
  says the same.
- [Improved] The sort rules have their own section above the dates
- [New] Archive can delete the output PDFs only
  On the Archive page, choose Output PDFs only beside Archive. The label PDFs stay, so every output can
  be written again.
- [Improved] The Archive page counts each date's input and output PDFs
  Its size is split into inputs, outputs, data, others and total. A folded month adds up its dates.
- [Improved] Check data no longer needs the group PDFs
  A date whose output PDFs were removed is checked and fixed against its labels.
- [Improved] Fix never gives up on a date
  Each order stays in its group, on its pages, in its printing order; only its fields are corrected.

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
