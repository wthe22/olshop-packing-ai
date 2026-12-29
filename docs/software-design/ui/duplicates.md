# Repeated orders

A batch can hold the same order more than once. The owner knows two causes: a download **printed again**
(the seller centre prints the same orders again in another order, so the file's bytes differ), and an
order **changed after printing** (its shipping changed, so it is printed again with another courier and
tracking ID). How the copies are found is in [duplicates](../app/duplicates.md), with the words *copy* and
*repeat*. Both show on the [New batch](new-batch.md) file list after **Read labels**, before the
[Sort](sort.md): copies that print the same as a warning, copies that differ as a problem with its **Fix**
([D-UI-49](../decisions/ui-screens.md)).
Only the label files of the batch being prepared are looked at: a saved batch cannot hold a repeat, because
the verifier proves it ([D-UI-6](../decisions/ui.md)). An order a batch of the date saved, and those of the 7
dates before, are under the same list ([D-UI-37](../decisions/ui-screens.md)).

## A file printed again

Two files that hold the same orders, every copy printing the same, are read like any repeat
([D-APP-59](../decisions/app.md)): the first file's copies are kept, the second's left out. The Warnings
card says it once for the pair, *All 6 orders repeated: the copies in file 2 left out*, both files marked,
its table the copies' table ([New batch](new-batch.md#after-the-read)). The owner may take one off; the
warning is then solved and struck until the next read. The
same bytes under two paths are a block instead: *Same file as file 1* ([New batch](new-batch.md)).

## After the read

Each file has beside its name *OK* or the marks of its findings, as after any read. The repeats are lines of
the two cards under the list:

```
┌────────────────────────────────────────────────────────────────────────────────────────┐
│  New batch 3                                                            [Cancel]       │
│  1  10-07_09-02-10_Shipping label+Packing slip_1.pdf  P1 W1                            │
│                                                 200 pages  downloaded 09:02 [Open] [×] │
│  2  10-07_14-30-05_Shipping label+Packing slip_1.pdf  P1 W1 W2                         │
│                                                  60 pages  downloaded 14:30 [Open] [×] │
│  ┌ Problems ────────────────────────────────────────────────────────────────────────┐  │
│  │ P1  2 orders whose copies differ ▸   [Fix]    1 10-07_09…_1.pdf 2 10-07_14…_1.pdf│  │
│  └──────────────────────────────────────────────────────────────────────────────────┘  │
│  ┌ Warnings ────────────────────────────────────────────────────────────────────────┐  │
│  │ W1  12 orders repeated: the copies in file 2  1 10-07_09…_1.pdf 2 10-07_14…_1.pdf│  │
│  │     left out ▾                                                                   │  │
│  │     Order                Left out                    Copy kept                   │  │
│  │     580000000000000017   10-07_14-3…slip_1.pdf p. 2  10-07_09-0…slip_1.pdf p. 8  │  │
│  │     580000000000000042   10-07_14-3…slip_1.pdf p. 3  10-07_09-0…slip_1.pdf p. 5  │  │
│  │     …                                                                            │  │
│  │ W2  1 order saved in batch 1, left out ▸      2 10-07_14…_1.pdf                  │  │
│  └──────────────────────────────────────────────────────────────────────────────────┘  │
│  Saved on the 7 dates before: not checked [Check]                                      │
│  Selected: 2 files · 260 pages   [ ] Check the 7 dates before                          │
│                                           [Ignore and continue]  [Read labels]         │
└────────────────────────────────────────────────────────────────────────────────────────┘
```

- **Copies that print the same** are kept once, the first in reading order, without asking. The Warnings
  card counts their orders, a line for each set of files, *12 orders repeated: the copies in file 2 left out ▸*,
  closed at first, as on the Sort screen; it opens a table, *Order* · *Left out* (the file and its pages) ·
  *Copy kept* (the file and its first page, or *batch 1's copy*, or *none*), by Order ID, the pages in a narrow column of their
  own, a long file name cut with … in the middle, so its end shows, and whole on hover. An order
  whose copies differ is not in it before its pick is read: the problem's own table lists it.
- **Copies that differ** (the tracking ID, the item lines, the pages) are a problem, *2 orders whose copies
  differ*. Its **Fix** lists each order with each copy's file and page, courier and tracking ID. Nothing is
  picked for the owner: the owner checks the order in the seller centre and picks the copy to save, or
  **Leave out, save it later**. A pick is kept at once; **Close** ends the fix, and the row says *2 fixed:
  read again* until **Read labels**. At most one copy is saved ([D-APP-23](../decisions/app-features.md)).
  A pick that would leave out every order of the batch is refused, its message in the question. Ignored,
  the first copy is kept.

```
┌────────────────────────────────────────────────────────────────────────────────────────┐
│ Which copies of these 2 orders are saved?                                              │
│ Printed again with something else, as after a change of shipping. Check the order in   │
│ the seller centre and pick the copy to save, or leave it out and save it in a later    │
│ batch.                                                                                 │
│ 580000000000000042   Differs: the tracking ID                                          │
│   ( ) File 1 p. 5     J&T Express   JY0000001234                                       │
│   ( ) File 2 p. 3     SPX           SPXID000000000042                                  │
│   ( ) Leave out, save it later                                                         │
│ 580000000000000043   Saved in batch 1   Differs: the courier                           │
│   ( ) Keep batch 1's  J&T Express   JY0000001235                                       │
│   ( ) File 2 p. 9     SPX           SPXID000000000043                                  │
│                                                                               [Close]  │
└────────────────────────────────────────────────────────────────────────────────────────┘
```

- **An order saved earlier today** ([below](#an-order-saved-earlier-today)) is a warning, or a problem with
  **Keep batch 1's** among its copies.
- **Check** looks at the 7 dates before ([below](#check-the-dates-before)).
- **An order left out** is not saved. Once it is checked, the file that holds its right copy is read as a
  later batch: the other orders of that file are already saved, so only that order goes in. Until then the
  Day card's **`<n>` copies left out ▸** names it.
- **A file taken off** takes its copies out of the batch, and each line says what is left of it; **a file
  added** changes nothing until **Read labels** ([New batch](new-batch.md#after-the-read)).
- **Back** on the Sort screen returns here with the picks kept.

## An order saved earlier today

An order that a live batch of the date saved (of any account; an amend leaves out its own batch):

- **Its copies print the same** as the saved one (tracking ID, courier, page count): every copy is left out
  with the reason `saved_earlier` and that batch. A line of the Warnings card counts them, *12 orders
  saved in batch 1, left out ▸*, and opens a table of each with its file and pages.
  **Save batch** of nothing else is refused: *No order is left to save.*
- **A copy prints otherwise** (as after a change of shipping): the order is among *orders whose copies
  differ*, its **Fix** marking it *Saved in batch 1* and what differs. **Keep batch 1's**, with that batch's courier and tracking ID, leaves
  every copy out; a copy picked is saved in this batch too, and the date then holds the order twice, once
  per batch, as its print history ([D-UI-37](../decisions/ui-screens.md)). Nothing is picked for the owner.

## Check: the dates before

*Saved on the 7 dates before: not checked* **Check** stands under the list after every read; with the tick
*Check the 7 dates before* beside **Read labels**, the read checks them itself after its last page
([D-UI-47](../decisions/ui-screens.md)). Orders found keep the batch on New batch until **Continue**, with
nothing else to answer; none found, a read without a problem opens the Sort screen, which says *none*.
The Day screen's **Check**, under its cards, does the same for every order the date saved. **Check** looks
for the batch's orders (each kept order, and each order whose copies differ) on the 7 dates before the batch's date and
folds what it found into one line, an order counted once however many dates saved it, closed at first, with
its counts beside it, then on New batch and Sort the files that hold them, by the file list's numbers, as
a finding's line names its own. It opens a table under the line, with no head of its own:

```
3 orders saved on the 7 dates before ▾  ⚠ 1 the same on every date · 2 differ on some date  [1 labels_1.pdf] [2 labels_2.pdf]

Order                  File           Pages    Saved on                     Label
⚠ 580000000000000042   labels_2.pdf   p. 4     Fri 11 to Thu 17 Dec         Same
  580000000000000057   labels_1.pdf   p. 2–3   Sat 12, Tue 15, Wed 16 Dec   Tracking ID differs on Wed 16 Dec
  580000000000000061   labels_2.pdf   p. 7     Sun 13 Dec                   Courier differs
```

One row an order. *File* and *Pages* are the input PDF that holds the order in the batch as it now is: the
copy kept, or the first copy while a pick waits. **×** on a file or a pick moves them, and an order the
batch no longer holds leaves the table. On New batch the pages open the file there, as a finding's do; on
the Sort and Day screens they are text, and Day, whose files have no numbers, names none on the line. A long
name is cut in the middle, its last word kept, and whole on hover. *Saved on* lists the dates, a run (*Fri 11 to Thu 17 Dec*) only for three or more days
that follow on, and no batch. When every order has the same dates (a busy week: all 30 on *Fri 11 to Thu 17
Dec*), the fold line says them once, *each on Fri 11 to Thu 17 Dec*, and the column goes. *Label* is *Same*
when every date saved the same label, or what differs, *Tracking ID differs*, *Courier differs*, *Item
lines differ*, *Page count differs*, *Pages differ*, and on which dates when more than one saved it (*on
every date* when on all). The true repeats, *Same*, which risk shipping twice, come first with an amber ⚠ on
the mark alone; then the rows go file by file and page by page. Nothing found says *none*. It only warns:
nothing is left out for it. It stands last, under everything
the owner uses daily: on New batch under the Problems and Warnings cards, on the Sort screen under
the groups (where it says *not checked* with no **Check** before a check), on the Day screen under the cards.
The result is not stored: a read again forgets it, and a pick keeps it. A date that cannot be read is passed
over.

## After the choice

- The Sort screen's Warnings card, under its groups, has the same lines, *14 orders repeated: the copies
  in file 2 left out ▸*, which open the same table as on New batch and the Day card;
  **Back** returns to the file list.
- `pages.csv` keeps every copy the saved batch left out, its reason in `problems.toml`; its Day card shows **14 copies left out ▸**, and
  an amend opens with each repeat's kept copy picked.
