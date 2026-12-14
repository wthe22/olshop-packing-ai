# Repeated orders

A batch can hold the same order more than once. The owner knows two causes: a download **printed again**
(the seller centre prints the same orders again in another order, so the file's bytes differ), and an
order **changed after printing** (its shipping changed, so it is printed again with another courier and
tracking ID). How the copies are found is in [duplicates](../app/duplicates.md), with the words *copy* and
*repeat*. Both are settled on the [New batch](new-batch.md) file list after **Read labels**, before the
[Plan](plan.md): the batch goes on only once nothing is left open ([D-UI-35](../decisions/ui-screens.md)).
Only the label files of the batch being prepared are looked at: a saved batch cannot hold a repeat, because
the verifier proves it ([D-UI-6](../decisions/ui.md)).

## A file printed again

Two files that hold the same orders, every copy printing the same, stop the read like any other read
problem: each is marked *Same 200 orders as file 2* and, opened, says "One of them may be a reprint. Take
one off and read again." There is no **Continue**: the owner takes one off and presses **Read labels**
again. Taking one off takes the other's mark too, as the mark is about the pair.

## After the read

```
┌────────────────────────────────────────────────────────────────────────────────────────┐
│  New batch 3                                                            [Cancel]       │
│  1  10-07_09-02-10_Shipping label+Packing slip_1.pdf  12 orders also in file 2        │
│                                                        200 pages  downloaded 09:02 [×] │
│  2  10-07_14-30-05_Shipping label+Packing slip_1.pdf  12 orders also in file 1        │
│                                                         60 pages  downloaded 14:30 [×] │
│  11 orders repeat, every copy the same: 11 copies left out (file 2: 11).               │
│  ┌ Changed orders ──────────────────────────────────────────────────────────────────┐  │
│  │ Printed again with something else, as after a change of shipping. Check the     │  │
│  │ order in the seller centre and pick the copy to save, or leave it out and save   │  │
│  │ it in a later batch.                                                              │  │
│  │ 580000000000000042   Differs: the tracking ID                                     │  │
│  │   ( ) File 1 p. 5     J&T Express   JY0000001234                                  │  │
│  │   ( ) File 2 p. 3     SPX           SPXID000000000042                             │  │
│  │   ( ) Leave out, save it later                                                    │  │
│  └───────────────────────────────────────────────────────────────────────────────────┘  │
│  Selected: 2 files · 260 pages   Pick a copy of each changed order. [Continue to the plan] │
└────────────────────────────────────────────────────────────────────────────────────────┘
```

- **Each file** that holds a repeat says how many of its orders are also in which other files, or *twice in
  this file*; the files are numbered as listed.
- **Copies that print the same** are kept once, the first in reading order, without asking. One line under
  the list counts the copies left out, by file; **Continue to the plan** is the owner's yes to it.
- **Changed orders**: an order whose copies differ (the tracking ID, the item lines, the pages) lists each
  copy with its file and page, courier and tracking ID. Nothing is picked for the owner: the owner checks
  the order in the seller centre and picks the copy to save, or **Leave out, save it later**. At most one
  copy is saved ([D-APP-23](../decisions/app-features.md)). **Continue to the plan** waits until each changed
  order has its pick, and says so beside it. A pick that would leave out every order of the batch is
  refused, its message above the card.
- **An order left out** is not saved. Once it is checked, the file that holds its right copy is read as a
  later batch: the other orders of that file are already saved, so only that order goes in. Until then the
  Day card's **Left out ▸** names it.
- **A file taken off or added** hides the repeats and **Continue to the plan**: **Read labels** reads the list
  again, and the picks go with the old read. The file lines follow their files meanwhile, a repeat staying
  while two of its copies are listed.
- **Back** on the Plan screen, or **Change** beside its copies left out, returns here with the picks kept.

## After the choice

- The Plan header counts the copies left out: `… · 242 orders · 0 already saved · 14 copies left out ▸`;
  **▸** lists them (order, file, page, the copy kept); **Change** returns to the file list.
- `day.toml` keeps every copy the saved batch left out; its Day card shows **Left out: 14 ▸**, and an amend
  opens with each repeat's kept copy picked.
