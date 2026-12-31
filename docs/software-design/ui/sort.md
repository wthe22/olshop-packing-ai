# Sort

Which orders go into which group PDF. It opens with the sort rule used last applied in order (a proposal);
on a normal day the owner checks the counts and presses **Save batch**. For this batch the owner may pick
another rule or untick a group; every other change is made to the rule itself, on **Sort rules**
([D-UI-50](../decisions/ui-screens.md)).

```
┌────────────────────────────────────────────────────────────────────────────────────────┐
│  Wed, 7 Oct 2026 (today)                                                               │
│  Batch 3 · Sort rule: [default ▾] [Edit] · 257 pages · 256 orders                [Back] │
│  3 shops: Toko Alfa · Toko Beta · Toko Gamma   2 input PDFs ▸                          │
├────────────────────────────────────────────────────────────────────────────────────────┤
│  ┌ Reminders ─────────────────────────────────────────────────────────────────────┐    │
│  │ 580000000000000001   3-A   Buyer wants black, not pink. Check before packing.   │    │
│  └────────────────────────────────────────────────────────────────────────────────┘    │
│  Use  Group                                Orders   Contents   File name                │
│  [✓]  A  Sepatu                               130        4 ▾   3-A Sepatu x130.pdf      │
│         ┌ No.       Item                      Variant   SKU               Orders ┐      │
│         │ A-1   ×1  Sepatu Standar Samping    Hitam     SELL-SEP-H            90 │      │
│         │ A-2   ×2  Sepatu Standar Samping    Hitam     SELL-SEP-H            30 │      │
│         │ A-3   ×1  Sepatu Standar Samping    Pink      SELL-SEP-P             6 │      │
│         │ A-4   ×1  Sepatu Standar Samping    Pink      SELL-SEP-P             4 │      │
│         │       ×1  Kaca Spion                Kiri      SELL-SPI-L               │      │
│         └────────────────────────────────────────────────────────────────────────┘      │
│  [✓]  B  Spion & Knalpot                       20        4 ▸   3-B Spion Knalpot x20.pdf│
│  [✓]  Z  Lainnya (the rest)                   106       31 ▸   3-Z Lainnya x106.pdf     │
│  ┌ Problems ignored ──────────────────────────────────────────────────────────────┐    │
│  │   1  order with no tracking ID ▸                                                │    │
│  ├ Warnings ──────────────────────────────────────────────────────────────────────┤    │
│  │   3  orders with no packing list ▸                                              │    │
│  └────────────────────────────────────────────────────────────────────────────────┘    │
│  Saved on the 7 dates before: not checked                                              │
├────────────────────────────────────────────────────────────────────────────────────────┤
│                                                                    [ Save batch ]      │
└────────────────────────────────────────────────────────────────────────────────────────┘
```

- **Rows** are the groups of the chosen sort rule ([The sort rule](#the-sort-rule)), in order; each takes its orders from what the rows above left ([03 Plan](../workflow/03-plan.md#9-the-plan)).
  The header counts *· 12 already saved on this date, left out* when an earlier batch of the date saved some of
  the read's orders (they are not among its *256 orders*), and leaves it out at 0. Last, under the groups: the **Problems ignored** and **Warnings** cards of
  the read ([New batch › After the read](new-batch.md#after-the-read)), without **Fix**, the repeated
  copies left out a row of Warnings opening their table; then the dates before, *Saved on the 7 dates before: not checked* (no **Check**
  here), *none*, or *2 orders also saved on the 7 dates before ▸* with the files that hold them, opening their table
  ([Check](duplicates.md#check-the-dates-before)). A fold's **▸** turns to **▾** while it is open. The foot
  with **Save batch** stays in view at the window's bottom while a long plan scrolls.
- **Reminders**, on top of the groups, only when the batch holds the order of one
  that is for its date ([Reminders](reminders.md)): each with its Order ID, the batch and group its label goes to and its notes, in
  printing order. A copy left out is not there. A tick or another rule changes the group as it does the rows.
  They ask nothing and do not hold the read.
- **Shops** under the header: how many the batch has and their names, A to Z, and *No shop name* last for the
  labels that name none, so a download left out shows as a shop missing. No count stands beside a name.
  **`<n>` input PDFs ▸** opens each input PDF in reading order with its shops, its pages and the orders it
  holds a label of, in the card of the [Summary](summary.md) screen's inputs with no head of its own, its
  shops column wide enough for two shop names ([D-UI-34](../decisions/ui-screens.md)).
- **Use** unticked skips the group for this batch only: its orders fall to the rows below. Unticking the
  rest row sends its orders to a new last row `? Uncategorised`, so every order is still saved
  ([D-UI-1](../decisions/ui.md)).
- The rest row is always last: the rule's last group when it has no filter (here *Z Lainnya*), else
  `? Uncategorised`. *(the rest)* stands beside the rule's own; *Uncategorised* says it itself.
- **Edit**, beside the rule, opens [Sort rules](sort-rules.md) on the chosen rule (on a *Custom* plan, the
  rule it started from), where the groups, their order, their filters and the label orders are changed;
  a saved change rebuilds the plan from that rule at once.
- A group that takes 0 orders is grey, *0* under Orders and *No PDF* for its file.
- **File name** is the group PDF's, `{batch}-{code} {name} x{count}` ([groups](../labels/groups.md#file-names)),
  as text. Two groups of the rule whose names are equal (upper and lower case count as the same) say so
  beside the second, and **Save batch** is grey, its tooltip *Two groups have the same file name. Rename one
  with Edit*.
- **The contents count** (*12 ▸*) opens a group's order contents under its row, in printing order: the
  [Summary](summary.md)'s own table of them in its own frame, set in a little from the group's code so it
  reads as a part of the group. Each content has its number (*A-1*), each item on a line with its quantity,
  name, variant and Seller SKU, and its orders. A content with no item reads *No packing list*. A group's
  filter is not shown: it is the rule's, read on Sort rules.
- When the sort rule is one group with no filter, a line above the rows reads **All orders go into one PDF**
  ([D-UI-4](../decisions/ui.md)).
- A tick, another rule or a saved sort rule recounts all rows at once.
- **Back** returns to the file list ([New batch](new-batch.md)) without asking and writes nothing; only
  **Cancel** there discards the draft, after a question.
- An amend uses the same screen, titled *Amend batch 2*, with the same **Save batch** and a bottom **Cancel
  amend**; **Back** opens the amend's file list. Neither asks: an amend writes nothing before it is saved.

## The sort rule

**Sort rule** lists the rules of `config.toml` that are on ([rules file](../rules-file/README.md); a rule
switched off on the Sort rules screen is not listed, [D-RULES-5](../decisions/rules.md)). The rule of the
data folder's newest batch saved under a rule's name (not *Custom*) is preselected, on whichever date it was
saved, so an owner who always uses one rule never touches it. A rule that is off or gone is never
preselected: the first rule that is on is ([D-RULES-7](../decisions/rules.md)). Choosing another rule builds the plan
again from it; a tick made on this screen goes.

A group unticked makes the plan **Custom** ([D-RULES-7](../decisions/rules.md)): the list reads *Custom -
Batch 3*. It never changes a rule of `config.toml`; `day.toml` keeps the batch's groups as
saved, under that name. An amend preselects the rule of the batch's name, or its groups as saved when it was
*Custom* or no rule has that name any more ([D-RULES-2](../decisions/rules.md)).

## Saving

**Save batch** writes, verifies and commits on its own thread ([04 Save](../workflow/04-save.md)); its stage
and a progress bar stand in a dialog, which takes every other press until the batch is saved:

```
┌──────────────────────────────────────────────┐
│  Writing file 2 of 3                         │
│  ████████████████████████░░░░░░░░░░░░░░░░░░  │
└──────────────────────────────────────────────┘
```

The stages are *Copying the input PDFs*, *Writing file 2 of 3*, *Checking the output PDFs*, *Saving*. A
finding of the verifier stops the save and asks, the errors and the warnings in two lists, never one ([verification](../app/verification.md#two-severities-never-one-list)):

```
┌────────────────────────────────────────────────────────────────────────────────────────┐
│  The output PDFs did not pass the check                                                │
│  Nothing is saved yet.                                                                 │
│  Errors: 1                                                                             │
│  · page 13 of labels_1.pdf (order 580000000000000001) is in no output PDF.             │
│  Warnings: 1                                                                           │
│  · 3-A Sepatu x130.pdf: every page is there, but not in the printing order.            │
│  [ Save anyway ]   [ Cancel ]                                                          │
└────────────────────────────────────────────────────────────────────────────────────────┘
```

**Save anyway** saves the batch with the findings on its Day card; **Cancel** keeps the
draft on this screen.
