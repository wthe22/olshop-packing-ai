# Repeated orders

A batch can hold the same order more than once. The owner knows two causes: a download **printed again**
(the seller centre prints the same orders again in another order, so the file's bytes differ), and an
order **changed after printing** (its shipping changed, so it is printed again with another courier and
tracking ID). How the copies are found is in [duplicates](../app/duplicates.md), with the words *copy* and
*repeat*. Both are settled on the [New batch](new-batch.md) file list after **Read labels**, before the
[Sort](sort.md): the batch goes on only once nothing is left open ([D-UI-35](../decisions/ui-screens.md)).
Only the label files of the batch being prepared are looked at: a saved batch cannot hold a repeat, because
the verifier proves it ([D-UI-6](../decisions/ui.md)). An order a batch of the date saved, and those of the 7
dates before, are under the same list ([D-UI-37](../decisions/ui-screens.md)).

## A file printed again

Two files that hold the same orders, every copy printing the same, are read like any repeat
([D-APP-59](../decisions/app.md)): the first file's copies are kept, the second's left out. Each file is
marked *Same orders as file 2*, and the Warnings card counts *2 files hold the same orders*. The owner may
take one off and read again. Taking one off takes the other's mark too, as the mark is about the pair. The
same bytes under two paths are a block instead: *Same file as file 1* ([New batch](new-batch.md)).

## After the read

A file that holds the same orders as another is marked *Same orders as file `<n>`* and has no *also in* line.

```
┌────────────────────────────────────────────────────────────────────────────────────────┐
│  New batch 3                                                            [Cancel]       │
│  1  10-07_09-02-10_Shipping label+Packing slip_1.pdf  12 orders also in file 2         │
│                                                        200 pages  downloaded 09:02 [×] │
│  2  10-07_14-30-05_Shipping label+Packing slip_1.pdf  12 orders also in file 1         │
│                                                         60 pages  downloaded 14:30 [×] │
│  11 copies left out ▸                                                                  │
│  ┌ Changed orders ──────────────────────────────────────────────────────────────────┐  │
│  │ Printed again with something else, as after a change of shipping. Check the      │  │
│  │ order in the seller centre and pick the copy to save, or leave it out and save   │  │
│  │ it in a later batch.                                                             │  │
│  │ 580000000000000042   Differs: the tracking ID                                    │  │
│  │   ( ) File 1 p. 5     J&T Express   JY0000001234                                 │  │
│  │   ( ) File 2 p. 3     SPX           SPXID000000000042                            │  │
│  │   ( ) Leave out, save it later                                                   │  │
│  │ 580000000000000043   Saved in batch 1   Differs: the courier                     │  │
│  │   ( ) Keep batch 1's  J&T Express   JY0000001235                                 │  │
│  │   ( ) File 2 p. 9     SPX           SPXID000000000043                            │  │
│  └──────────────────────────────────────────────────────────────────────────────────┘  │
│  1 order already saved today, the same label: left out                                 │
│  • 580000000000000044 · batch 1                                                        │
│  Saved on the 7 dates before: not checked [Check]                                      │
│  Selected: 2 files · 260 pages                                                         │
│                             Pick a copy of each changed order.              [Continue] │
└────────────────────────────────────────────────────────────────────────────────────────┘
```

- **Each file** that holds a repeat says how many of its orders are also in which other files, or *twice in
  this file*; the files are numbered as listed.
- **Copies that print the same** are kept once, the first in reading order, without asking. One line under
  the list counts the copies left out, *11 copies left out ▸*, closed at first, as on the Sort screen; it
  opens each copy with its file and page and the copy that stays. **Continue** is the owner's yes to it.
- **Changed orders**: an order whose copies differ (the tracking ID, the item lines, the pages) lists each
  copy with its file and page, courier and tracking ID. Nothing is picked for the owner: the owner checks
  the order in the seller centre and picks the copy to save, or **Leave out, save it later**. At most one
  copy is saved ([D-APP-23](../decisions/app-features.md)). **Continue** waits until each changed
  order has its pick, and says so beside it. A pick that would leave out every order of the batch is
  refused, its message above the card.
- **An order saved earlier today** ([below](#an-order-saved-earlier-today)) is named, or waits in Changed
  orders with **Keep batch 1's**.
- **Check** looks at the 7 dates before ([below](#check-the-dates-before)).
- **An order left out** is not saved. Once it is checked, the file that holds its right copy is read as a
  later batch: the other orders of that file are already saved, so only that order goes in. Until then the
  Day card's **`<n>` left out ▸** names it.
- **Every read** stays here, with or without a repeat: **Continue** goes on.
- **A file taken off or added** hides the repeats and **Continue**: **Read labels** reads the list
  again, and the picks go with the old read. The file lines follow their files meanwhile, a repeat staying
  while two of its copies are listed.
- **Back** on the Sort screen, or **Change** beside its copies left out, returns here with the picks kept.

## An order saved earlier today

An order that a live batch of the date saved (of any account; an amend leaves out its own batch):

- **Its copies print the same** as the saved one (tracking ID, courier, page count): every copy is left out
  with the reason `saved_earlier` and that batch. The Warnings card counts them, *12 orders already saved
  in batch 1, left out*, and **Details** names each with its pages; a file whose every order was saved is
  marked *Used in batch 1*. **Save batch** of nothing else is refused: *No order is left to save.*
- **A copy prints otherwise** (as after a change of shipping): the order joins **Changed orders**, marked
  *Saved in batch 1* and what differs. **Keep batch 1's**, with that batch's courier and tracking ID, leaves
  every copy out; a copy picked is saved in this batch too, and the date then holds the order twice, once
  per batch, as its print history ([D-UI-37](../decisions/ui-screens.md)). Nothing is picked for the owner.

## Check: the dates before

*Saved on the 7 dates before: not checked* **Check** stands under the list after every read; with the tick
*Check the 7 dates before* beside **Read labels**, the read checks them itself once its questions are
answered ([D-UI-47](../decisions/ui-screens.md)), and the Sort screen says *none* when nothing was found.
The Day screen's **Check**, under its cards, does the same for every order the date saved. **Check** looks
for the batch's orders (each kept order, and each changed order) on the 7 dates before the batch's date and
folds what it found into one line, *2 orders saved on the 7 dates before ▸*, an order counted once however
many dates saved it, closed at first. It opens a table, its head *Saved on the 7 dates before* and *1 the same
label · 1 differs*:

```
Order                Saved on               Differs
580000000000000042   Mon, 14 Dec, batch 2   Nothing: the same label
                     Fri, 11 Dec, batch 1   Tracking ID
580000000000000057   Sun, 13 Dec, batch 1   Courier
```

One row an order, every date and batch that saved it in its *Saved on* cell, newest first, with what its
label there differs in: *Tracking ID*, *Courier*, *Page count*, or *Nothing: the same label*. The
orders saved with the same label, the true repeats, come first, then by their newest date, newest first, then
by Order ID. Nothing found says *none*. It only warns: nothing is left out for it, and the Sort screen shows the
same line, under its Warnings card. The result is not stored: a read again forgets it, and a pick keeps it. A
date that cannot be read is passed over.

## After the choice

- The Sort screen counts the copies left out under its header: *14 copies left out ▸* lists them (order,
  file, page, the copy kept); **Change** beside it returns to the file list.
- `day.toml` keeps every copy the saved batch left out; its Day card shows **14 left out ▸**, and an amend
  opens with each repeat's kept copy picked.
