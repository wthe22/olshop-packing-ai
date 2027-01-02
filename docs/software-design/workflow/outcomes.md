# What stops, what is left out, what is saved

Every rule a batch meets, from the files chosen to after the save, in one list
([D-APP-59](../decisions/app.md)). The detail of each rule is in the step it links to. A version in
brackets marks a rule that changed since alpha.9.

The words: a **block** marks its file and greys **Read labels** until the file is taken off; a **problem**
is counted on the Problems card with **Fix**, which asks its questions one at a time, and **Ignore and
continue** goes on without it; a **warning** is counted on the Warnings card, on New batch and on the Sort
screen, needs no fix, and the batch is saved; **left out** is not saved and is listed on the Day card under **Left
out ▸**; **refused** changes nothing.

## Choosing the files ([step 3](02-read.md#3-choose-the-files))

| Case | What happens |
|---|---|
| A dropped file that is not a `.pdf` | Not listed; a line names it (alpha.12) |
| The same path as a listed file, or the same name and bytes from another folder (an amend's own files, chosen again) | Listed once, nothing said |
| The same bytes as a listed file, under another name | Listed and marked *Same file as file 1*: a block (alpha.12) |
| A file read by a saved batch of the date (not the amend's own) | Marked *Used in batch 2*: a block (alpha.12) |
| A file that does not start as a PDF, one locked by a password, one that does not open | Marked *Not a PDF*, *Password protected* or *Damaged PDF* as soon as it is added, with what to do: a block (alpha.12) |
| A mistake in `parser.toml` or `config.toml` | A card names the file, its line and the mistake, with **Show**; every read stops until it is fixed |
| A `parser.toml` with `instant_tags`, or without `[order_id] captioned`, `[ship_by] captions` or `[packing_list] text` | A card *parser.toml needs new lines* with the lines to add; every read stops until the owner saves them ([D-APP-60](../decisions/app.md)) |

## Reading the pages ([steps 4–5](02-read.md#5-copies-and-orders))

| Case | What happens |
|---|---|
| A page printing a `[packing_list] text` (*Packing List*) | Left out, a warning (alpha.12) |
| A page with no label part and no label before it | Left out as *Not a label*, a warning (alpha.12) |
| A label page with no Order ID | A problem; ignored, left out as *No Order ID* (alpha.12) |
| A page after a label that names another order | Left out as *Another order's page*, a warning (alpha.12) |
| A label of a courier no clue names (a new courier) | A new order when it has an Order ID and a label part (tracking ID, header image, area or sender); its courier a problem (alpha.12) |
| A label without a packing slip | Saved with no items, so it goes to the rest group; a warning (alpha.12) |
| A label whose packing slip is on the next page | Read as one order; a warning (alpha.12) |
| Two files with the same orders | A warning, *All 6 orders repeated: the copies in file 2 left out*; the second copies are repeats (alpha.12) |

## Problems ([step 6](02-read.md#6-checks-problems-and-warnings))

Never asked during the read ([D-UI-49](../decisions/ui-screens.md)): each kind is a row of the Problems
card, in this order, and its **Fix** asks one question at a time, with **Skip** and **Close** (Esc).

| Case | What its Fix asks |
|---|---|
| A header image never seen | *Which courier uses this logo?*: a courier, **New courier**, *Not a courier*, *I don't know*. The answer goes into `parser.toml` |
| A real courier logo on an instant label that names another courier | *Which courier uses this logo?*, answered the same way ([D-APP-60](../decisions/app.md)) |
| A label page with no Order ID (alpha.12) | *What is the Order ID of this page?*: type it (this batch only), or **Add pattern**: a regex that matches every Order ID, saved in `parser.toml` for every read |
| An order with no tracking ID read (alpha.12) | *What is the tracking ID of order …?*: type it (this batch only), or **Add pattern** to the order's courier, or **New courier** when it has none |
| Orders whose logo and tracking ID name different couriers, or none (alpha.12) | *Which courier are these labels for?*, with what the clues say: a courier (this batch only), or **New courier** |
| A shop name no account lists | *Which account are these orders for?*: an account or a new account; ignored, saved under **No account**, the shop as read (alpha.10) |
| An order whose copies differ | The pick of the copy to save, or *Leave out, save it later*; ignored, the first copy is kept |

A value typed or chosen is kept with the batch: **Read labels** uses it; an amend asks again. A fix shows on
the list at the next **Read labels**, which reads the files with problems first.

## Done reading

As [New batch › After the read](../ui/new-batch.md#after-the-read) shows it: with nothing found, the Sort
screen opens. With a problem, a warning or orders found by *Check the 7 dates before*, the file list stays
until **Ignore and continue** or **Continue** (warnings since 0.12.0-alpha.4), each file with the marks of its
findings or *OK*, and under the list the Problems and Warnings cards; a line a kind:

| Kind | The row |
|---|---|
| Pages left out | *2 pages left out*, *1 packing list page left out* |
| A page kept with an order that shows no label and no items | *1 label with an unknown page after it* |
| No area read | *4 labels with no delivery area* |
| No ship-by date read | *2 labels with no ship-by date* |
| Values typed or chosen | *3 labels with values entered by hand* |
| No packing list | *1 label with no packing list* |
| The packing list on the next page | *1 label with the packing list on the next page* |
| `Qty Total` differs from the item lines | *1 label whose packing list total does not add up* |
| Repeated copies | *2 orders repeated: the copies in file 6 left out*, one line per set of files |
| Saved earlier today, the same label | *12 orders saved in batch 1, left out* |
| Two files with the same orders | *All 6 orders repeated: the copies in file 5 left out* |

A row opens its table, closed at first: the Order ID, the file, the pages (under *Pages*, in the same place
in every table), and what more is known; a kind a parse rule puts right says where under its table.

## Each order's fields ([step 6](02-read.md#6-checks-problems-and-warnings))

| Case | What happens |
|---|---|
| No tracking ID read | A problem while it has none; none for an instant label, whose pickup code stands in |
| Courier unknown | A problem; ignored, sorted as usual, but a filter on courier will not find it |
| `Qty Total` differs from the item lines | A warning: check the slip when packing |
| No sender on the label | Saved under **No account** |
| No area read | A warning |
| No ship-by date read | A warning: every label prints one, so none read means no `[[ship_by]]` rule matches it ([D-UI-53](../decisions/ui-screens.md)); a filter on it will not find the order |
| Weight not read | Left empty, no warning (an instant label prints none); a filter on it will not find the order |
| A page after the label with no label part and no items (a packing list whose heading no rule names) | Kept with the order as before, and a warning naming the page |

## Each Order ID ([steps 7–8](03-plan.md#7-orders-already-saved), [Repeated orders](../ui/duplicates.md))

| Case | What happens |
|---|---|
| One copy, not saved today | Saved |
| Several copies, all printing the same | The first in reading order is saved, the rest left out; a warning counts the orders, a line for each set of files |
| Several copies that differ | A problem, *2 orders whose copies differ*: its **Fix** picks the copy to save, or **Leave out, save it later**; ignored, the first copy is saved |
| Saved earlier today, the same label (tracking ID, courier, page count) | Left out, named with its batch (alpha.9). A batch of nothing else is refused at **Save batch**: *Every order is left out, so there is nothing to save* (alpha.12) |
| Saved earlier today, another label | The same problem, *Saved in batch 1*: **Keep batch 1's copy** leaves it out, a copy picked is saved again in this batch (alpha.9) |
| Picks that would leave the batch empty | Refused |
| A label of two orders | Saved as one label with both Order IDs; found by either ([D-LABEL-37](../decisions/label.md)) |
| The second order of such a label also has a label of its own, in the batch or in another live batch of the date | The checker names it at **Save batch**: **Save anyway** (both labels are printed) or **Cancel** |
| Saved on the 7 dates before | Saved. **Check** under the file list warns with its file, pages, dates and label; found by the read's own check, the batch waits for **Continue**; the Sort screen lists it too; never stored |

An amend leaves its own batch out of *saved earlier today*.

## The plan ([steps 9–10](03-plan.md#9-the-plan))

| Case | What happens |
|---|---|
| An order no group takes | The rest group takes it: no order is lost |
| An unknown field under a group's filter | The filter does not take it; it falls to a later group or the rest |
| A group PDF name the owner typed that Windows refuses, or used twice | Refused at **Save batch** |

## Saving ([steps 11–15](04-save.md#13-verify))

| Case | What happens |
|---|---|
| The checker finds an error (a page doubled, missing, swapped or foreign; an order in two groups; an order twice in a batch, or in two batches of the date with the same label) | **Save anyway** (the card then says *Saved with 2 errors*) or **Cancel** |
| An order with no account | Saved under **No account** (alpha.10) |
| Pages left out | Kept as their rows in `label-pages.csv`, in no group, their reason in `problems.toml`; listed on the Day card by file and page, to print by hand from the input PDF (alpha.12) |
| An input file changed or gone since the read | The save stops, nothing saved: read the labels again ([step 11](04-save.md#11-begin-and-store-the-inputs)) |
| Another copy of the app saved or reverted a batch of the date meanwhile | Refused: read the labels again |
| An amend or a revert whose batch is no longer the newest, or was amended by another copy of the app after it was read or shown | Refused |
| A change of a date whose files a newer version of the app saved, in a format this copy reads in part (a higher `Y`) | Refused: update the app. The date still shows |
| The disk fails partway | Nothing half-saved: the change is resumed or discarded whole ([failure model](04-save.md#failure-model-in-one-table)) |

## Reminders ([Reminders](../ui/reminders.md))

| Case | What happens |
|---|---|
| A read holds the order of a reminder, and the reminder is for its date | Shown on top of the Sort screen; the read goes on |
| The order is saved in a batch, whichever way (a save, an amend, a **Fix**, an interrupted change finished) | The reminder is found on that date |
| The order is saved before the reminder was added, or more than 7 days after | *Not found*; the Sort and Day screens do not show it |
| Its copy is left out | Nothing changes: a copy left out is not printed |
| Its batch is reverted, or amended without it | Looked for on the other dates it is for, the newest first; none: *Not found* |
| The found date cannot be written | The batch is saved, and the reason is said |
| An Order ID already in the list is added | Nothing is written, the cursor goes to its notes |
| `app.toml` is of a newer format | Refused on the Reminders page; the Sort and Day screens show none |

## After the save ([steps 16–21](05-after-save.md))

| Case | What happens |
|---|---|
| A page typed to [reprint](../ui/reprint.md) that the PDF does not have, that is in the list already, or that is no page | Refused: nothing is added or printed (0.12.0-alpha.1) |
| The pages copied for a reprint are not the group PDF's | Refused: nothing is printed (0.12.0-alpha.1) |
| An order saved in two batches of a date | Search shows both; the older says *Saved again in batch 2*; the day summary counts it once, from batch 2 |
| A date file changed outside the program, or `summary.toml` or `checksum.toml` missing | A warning; the date is used as it is, and the next change writes the file again (0.11.0-alpha.4) |
| `label-pages.csv`, `order-contents.csv` or `problems.toml` missing | Refused: every change of the date, until the file is back; the Day screen names it (0.11.0-alpha.4) |
| **Fix**: a page that reads as another order or as no label now, or whose new Order ID another order of the date holds | Stays as saved, a warning on Check data's list; the rest of the date is fixed (0.11.0-alpha.4) |
| **Fix**: an input missing or of another page count | Refused, the file named; nothing is written (0.11.0-alpha.4) |
