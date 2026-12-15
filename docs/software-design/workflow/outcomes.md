# What stops, what is left out, what is saved

Every rule a batch meets, from the files chosen to after the save, in one list: what the app does today, and
what [Q-APP-29](../questions/app.md) proposes where it would change it. The detail of each rule is in the
step it links to. A version in brackets marks a rule that changed since alpha.9.

The words: a **stop** shows under its file and nothing goes on until the file is fixed or taken off; a
**question** is asked once and always has a way past; a **warning** is listed and the batch is saved; **left
out** is not saved and is listed on the Day card; **refused** changes nothing.

## Choosing the files ([step 3](02-read.md#3-choose-the-files))

| Case | Today | Proposed |
|---|---|---|
| A file that is not a `.pdf` | Not added | — |
| The same path or the same bytes as a listed file | Listed once, a line naming the other | — |
| A file read by a saved batch of the date | *used in batch 2*; it can be read, its orders are found as already saved | — |
| A file that does not open as a PDF | Marked *Not a readable PDF* as soon as it is added. **Read labels** still reads the other files, so all their problems show too, then stops before the Plan screen; with no other file it stops at once | — |

## Reading the pages ([steps 4–5](02-read.md#5-copies-and-orders))

| Case | Today | Proposed |
|---|---|---|
| A page headed *Packing List* | Stop: *Packing list, not a label* | Left out on its own, with a warning |
| A label page with no Order ID | Stop: *No Order ID* | A few such pages: left out on their own, with a warning, listed under **Left out ▸** to print by hand. Most of a file: a stop as today |
| A page with no label and no label before it | Stop: *Page without a label* | As *No Order ID* |
| A page after a label that names another order | Stop: *Order mixed up* | With label fields of its own: a new order. Otherwise as *No Order ID* |
| A label whose tracking ID fits no courier and that has no header image (a new courier) | Taken as the page before's next page, so mostly one of the three stops above | A new order when it has its own Order ID and label fields (address, weight, ship-by); its courier unknown, with a warning |
| A label without a packing slip | Stop: *No packing slip* | A few labels: a warning; saved with no items, so they go to the rest group. Most of a file (downloaded without slips): a stop as today |
| Two files with the same orders, every copy the same | Stop on both: *Same 200 orders as file 2*; take one off | — |

## Questions after the read ([step 6](02-read.md#6-checks-and-the-logo-prompt))

| Case | Today | Proposed |
|---|---|---|
| A header image never seen | *Which courier is this logo?*: a courier, **New courier** (alpha.11), *Not a courier*, *I don't know*, **Skip all**. The answer goes into `parser.toml`; *I don't know* leaves those orders' courier unknown | — |
| An instant label's tag no courier holds | *Which courier serves instant labels tagged …?*, answered the same way | — |
| A shop name no account lists | *Which account are these orders for?*: an account, a new account, or **Skip** (alpha.10): those orders are saved under **No account**, their shop as read | — |
| `parser.toml` does not load (a mistake in a hand edit) | Every read stops, naming its line and column | The read uses the bundled `parser.toml` and a red line names the mistake; the owner's own couriers are unknown and logo answers are not saved until it is fixed |
| `config.toml` does not load | Every read stops, naming its line and column | — |

## Each order's fields ([step 6](02-read.md#6-checks-and-the-logo-prompt))

| Case | Today | Proposed |
|---|---|---|
| The logo and the tracking ID's form name different couriers, or none | Courier unknown: a warning; sorted normally, only a filter on `courier` cannot see it | — |
| No tracking ID read | A warning; none for an instant label, whose pickup code stands in | — |
| `Qty Total` differs from the item lines | A warning: check the slip when packing | — |
| No sender on the label | Saved under **No account** | — |
| Ship-by, area or weight not read | Left empty, no warning; a filter on it cannot see the order | — |

## Each Order ID ([steps 7–8](03-plan.md#7-orders-already-saved), [Repeated orders](../ui/duplicates.md))

| Case | Today | Proposed |
|---|---|---|
| One copy, not saved today | Saved | — |
| Several copies, all printing the same | The first in reading order is saved, the rest left out; a line counts them by file | — |
| Several copies that differ | *Changed orders*: pick the copy to save, or **Leave out, save it later**. **Continue to the plan** waits for each pick | — |
| Saved earlier today, the same label (tracking ID, courier, page count) | Left out, named with its batch (alpha.9). A batch of nothing else stops: *All 12 orders were already saved today* | — |
| Saved earlier today, another label | *Changed orders*, *Saved in batch 1*: **Keep batch 1's** leaves it out, a copy picked is saved again in this batch (alpha.9) | — |
| Picks that would leave the batch empty | Refused | — |
| Saved on the 7 dates before | Saved. **Check** under the file list warns with the date, batch and label; the Plan screen lists it too; never stored (alpha.9) | — |

An amend leaves its own batch out of *saved earlier today*.

## The plan ([steps 9–10](03-plan.md#9-the-plan))

| Case | Today | Proposed |
|---|---|---|
| An order no group takes | The rest group takes it: no order is lost | — |
| An unknown field under a group's filter | The filter does not take it; it falls to a later group or the rest | — |
| A group PDF name the owner typed that Windows refuses, or used twice | Refused at **Save batch** | — |

## Saving ([steps 11–15](04-save.md#13-verify))

| Case | Today | Proposed |
|---|---|---|
| The checker finds an error (a page doubled, missing, swapped or foreign; an order in two groups; an order twice in a batch, or in two batches of the date with the same label) | **Save anyway** (the card then says *Saved with 2 errors*) or **Cancel** | — |
| An order with no account | Saved under **No account** (alpha.10; it was refused) | — |
| An input file changed or gone since the read | The save stops, nothing saved: read the labels again ([step 11](04-save.md#11-begin-and-store-the-inputs)) | — |
| Another copy of the app saved or reverted a batch of the date meanwhile | Refused: read the labels again | — |
| An amend whose batch is no longer the newest, or that would take out an order a reprint holds | Refused | — |
| The disk fails partway | Nothing half-saved: the change is resumed or discarded whole ([failure model](04-save.md#failure-model-in-one-table)) | — |

## After the save ([steps 16–21](05-after-save.md))

| Case | Today | Proposed |
|---|---|---|
| An order saved in two batches of a date | Search shows both; the older says *Saved again in batch 2* and has no tick; a reprint prints the newer (alpha.9) | — |
| A reprint whose input PDF is missing or changed | Refused: it cannot be printed again | — |
| **Read labels again** of a batch that no longer reads the same | Refused, saying why; nothing is written | — |
