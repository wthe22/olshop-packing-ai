# Repeated orders: how they are found and resolved

The screens are in [Repeated orders](../ui/duplicates.md). This file is the algorithm; the workflow's
steps 5 and 8 ([02 Read](../workflow/02-read.md#5-copies-and-orders),
[03 Plan](../workflow/03-plan.md#8-repeats)) use it.

| Word | Meaning |
|---|---|
| **Copy** | One appearance of an order's label in the inputs: its label page and the continuation pages right after it. A copy is `(PdfID, page_start, page_end)` |
| **Repeat** | An order with two or more copies in the batch |
| **Group** | A set of inputs that repeat each other ([Repeats](#3-repeats-and-what-they-hold)); not a label group |
| **Left out** | A copy that is read but written into no group PDF |

## 1. Copies

The reader ([reading](../labels/reading.md)) walks the pages of each input in reading order and gives
every page its Order ID and whether it carries a **label part** — a tracking ID, or an image in the header
band (a courier's logo or a channel strip). A slip's continuation page carries neither
([business process 02](../../business-process/02-data-sources.md)) ([D-LABEL-12](../decisions/label.md)).

- A page with an Order ID **and** a label part **starts a copy** of that order.
- A page with no label part **continues** the copy of the page right before it, in the same input. Its
  Order ID, when it has one, must be one of that copy's: [a label of two orders](../labels/reading.md#a-label-of-two-orders) has
  two. Copies are of the same order by their main one.
- A first page of an input that would continue a copy, or a continuation page whose Order ID is another
  order's, stops the batch with the input and the page: a copy's pages are always together. The reader goes
  on past such a page (and the pages that continue it), so the stop names every page that cannot be placed,
  in every input, at once.

So a second copy right after the first (`A A`) is a repeat, and every page belongs to exactly one copy
(I1, [workflow](../workflow/README.md#what-must-always-hold)).

## 2. Orders already saved

An order saved in a live batch of this date, of any account, loses **all** its copies, each listed as left
out with the reason `saved_earlier` and the batch that saved it. A repeat of such an order is not asked
about.

## 3. Repeats and what they hold

For every order with two or more copies the app compares the copies page by page with the **page
fingerprint** ([reading](../labels/reading.md#page-fingerprint)): the copies are **the same** when every
page matches, else the order **differs**, and the app names the first difference it can (tracking ID, the
number of item lines, the page count). The file list shows, by file, how many of its orders are also in
which other files, and the copies left out of the orders that print the same.

## Files printed again

Two inputs hold **the same orders** when each holds the same Order IDs and every copy of those orders
prints the same: a download printed again. The read stops with a problem on each of them that names the
others ([New batch](../ui/new-batch.md)); one is taken off before the batch goes on
([D-UI-35](../decisions/ui-screens.md)).

## Choosing

| Repeat | The copy kept |
|---|---|
| **Every copy prints the same** | The first in reading order, without asking; the others are left out |
| **The copies differ** | The one the owner picks; nothing is picked for the owner, and the batch goes on to the plan only once each such order has a pick ([D-UI-35](../decisions/ui-screens.md)) |
| **Left out** (picked) | None: every copy is left out and the order is not saved, so a later batch that reads its right copy saves it |
| **Saved earlier today**, every copy the same as saved | None: each copy is left out as `saved_earlier`, named with its batch |
| **Saved earlier today**, a copy printing otherwise | Nothing until the owner picks: **Keep batch 1's copy** (every copy left out as `saved_earlier`) or a copy, saved in this batch too ([D-UI-37](../decisions/ui-screens.md)) |

At most one copy of each repeated order stays in a batch; the app never writes two and never merges them
([D-APP-23](../decisions/app-features.md)). A pick that leaves out every order of the batch is refused. An
order saved earlier is compared on its tracking ID, courier and page count, which the date's `label-pages.csv`
holds.

A pick names its copy by file and page, so it stays that copy's when an Order ID given later makes another page an
order. **Amend**, **View** and Check data keep the copy each order of the batch was saved with, also an order
picked over the one an earlier batch of the date saved.

## What the plan receives, and what is stored

Each order with **one** copy's pages and **one** copy's item lines; the `Qty Total` check runs on that
copy. The plan, the order contents and the numbers see the orders as if the repeats had never been in the
inputs.

Every copy left out keeps its rows in `label-pages.csv`, in no group, with its Order ID; its reason is a problem
of its first page in `problems.toml` ([files](../data/files.md#problemstoml)): `repeat` (a copy of the batch
is printed), `changed_copies` (no copy is) or `saved_earlier` (another batch of the date printed it).
The Day card lists them (**Left out ▸**), the verifier counts them in the ledger
([verification](verification.md)), and an amend preselects each repeat's kept copy, so the owner's choices
come back.
