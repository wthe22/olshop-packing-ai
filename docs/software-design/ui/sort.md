# Sort

Which orders go into which group PDF. It opens with the sort rule used last applied in order (a proposal);
on a normal day the owner checks the counts and presses **Save batch**.

```
┌────────────────────────────────────────────────────────────────────────────────────────┐
│  Wed, 7 Oct 2026 (today)                                                               │
│  Batch 3 · Sort rule: [default ▾] · 2 files · 257 pages · 256 orders            [Back] │
│  3 shops: Toko Alfa 150 · Toko Beta 56 · Toko Gamma 50   2 input PDFs ▸                │
│  ┌ Warnings ───────────────────────────────────────────────────────── Details ▸ ┐      │
│  │ • Cannot read all info of 1 order  • 1 order has no packing list             │      │
│  └──────────────────────────────────────────────────────────────────────────────┘      │
│  LABEL ORDER  Total quantity High to low  [Change]                                     │
├────────────────────────────────────────────────────────────────────────────────────────┤
│  Use  Group                    Orders  Order contents  File name                       │
│  [✓]  3-A  Sepatu                 130               3  [3-A Sepatu x130          ]  ↑ ↓ ▸│
│            name contains "sepatu"                                                      │
│  [✓]  3-B  Spion & Knalpot         20               4  [3-B Spion Knalpot x20    ]  ↑ ↓ ▸│
│            not name contains "sepatu" and (name contains "spion" or name …)           │
│  [✓]  3-Z  Lainnya (the rest)     106              31  [3-Z Lainnya x106         ]      ▸│
│                                                                                        │
│  [Add Group]                                         [Edit sort rule]                  │
│  Saved on the 7 dates before: not checked                                              │
├────────────────────────────────────────────────────────────────────────────────────────┤
│                                                                    [ Save batch ]      │
└────────────────────────────────────────────────────────────────────────────────────────┘
```

- **Rows** are the groups of the chosen sort rule ([The sort rule](#the-sort-rule)), in order; each takes its orders from what the rows above left ([03 Plan](../workflow/03-plan.md#9-the-plan)).
  The header counts *· 12 already saved today* when an earlier batch of the date saved some of the read's
  orders, and leaves it out at 0. When the batch held repeats a line under the shops says *14 copies left
  out ▸*, with **Change** back to the file list and its [repeated orders](duplicates.md). The dates before
  stand last, under the groups and their buttons: *Saved on the 7 dates before: not checked* (no **Check**
  here), *none*, or *2 orders saved on the 7 dates before ▸* opening their table
  ([Check](duplicates.md#check-the-dates-before)). A fold's **▸** turns to **▾** while it is open. The foot
  with **Save batch** stays in view at the window's bottom while a long plan scrolls.
- **Shops** under the header: the batch's shops, each with the orders it saves, the most first, and *No
  shop name* last for the labels that name none, so a download left out shows as a shop missing.
  **`<n>` input PDFs ▸** opens each input PDF in reading order with its shops, its pages and the orders it
  holds a label of, in the card of the [Summary](summary.md) screen's inputs with no head of its own, its
  shops column wide enough for two shop names ([D-UI-34](../decisions/ui-screens.md)).
- **Use** unticked skips the group for this batch only: its orders fall to the rows below. Unticking the
  rest row sends its orders to a new last row `? Uncategorised`, so every order is still saved
  ([D-UI-1](../decisions/ui.md)).
- **↑ ↓** move a group for this batch only. The rest row is always last: the rule's last group when it has
  no filter (here *Z Lainnya*), else `? Uncategorised`.
- **Add Group** opens a small form: code (default `X`), name, filter (the boxes editor of
  [Sort rules](sort-rules.md), with the count it would take at that position). It is added above the rest
  row and can be moved.
- **Edit sort rule** opens [Sort rules](sort-rules.md) on the chosen rule (on a *Custom* plan, the rule it
  started from); a saved change rebuilds the plan from that rule.
- A group that takes 0 orders is grey with "0 orders — no file".
- **File name**: suggested `{batch}-{code} {name} x{count}` ([groups](../labels/groups.md#file-names)); the
  owner may change it. A name Windows does not allow, or one equal to another file of the batch (upper and
  lower case count as the same), shows why beside it and **Save batch** waits.
- **Label order** over the rows is the batch's: the rule's to start with, for the groups without one of their
  own and the rest `?` ([D-RULES-9](../decisions/rules.md)). It is one line in words, *Read order* or
  *Total quantity High to low, then by Product name A to Z*, with **Change**, which opens the editor of
  [Sort rules](sort-rules.md#the-rules-card) under the line with its hint and turns into **Done**.
- **▸** expands a group to its label order and its runs of order contents in printing order:
  `Sepatu Standar Samping Motor ×1 · 96 orders`, the count on one line. **Own label order** gives the group
  an order of its own, starting as the batch's, in the editor's rows under the tick; unticked, the line
  reads *Labels as the batch: …*. A group with its own order carries *own label order* beside its name.
- **The Warnings card** is the one under the New batch list ([New batch › After the read](new-batch.md#after-the-read)):
  a line per kind with its count, and **Details**, closed, with a table per file; *No warnings* when the
  read found nothing.
- When the sort rule is one group with no filter, a line above the rows reads **No groups yet: all orders go
  into one PDF** ([D-UI-4](../decisions/ui.md)).
- Every change (tick, move, add, a label order, edit the sort rule) recounts all rows at once.
- **Back** returns to the file list ([New batch](new-batch.md)) without asking and writes nothing; only
  **Cancel** there discards the draft.
- An amend uses the same screen, titled *Redo batch 2*, with the same **Save batch** and a bottom **Cancel
  amend**; **Back** opens the amend's file list. Neither asks: an amend writes nothing before it is saved.

## The sort rule

**Sort rule** lists the rules of `config.toml` that are on ([rules file](../rules-file/README.md); a rule
switched off on the Sort rules screen is not listed, [D-RULES-5](../decisions/rules.md)). The rule of the
data folder's newest batch saved under a rule's name (not *Custom*) is preselected, on whichever date it was
saved, so an owner who always uses one rule never touches it. A rule that is off or gone is never
preselected: the first rule that is on is ([D-RULES-7](../decisions/rules.md)). Choosing another rule builds the plan
again from it; changes made on this screen go.

A tick, a move, **Add Group** or a label order other than the rule's makes the plan **Custom**
([D-RULES-7](../decisions/rules.md), [D-RULES-9](../decisions/rules.md)): the list
reads *Custom - Batch 3*. It never changes a rule of `config.toml`; `day.toml` keeps the batch's groups as
saved, under that name. An amend preselects the rule of the batch's name, or its groups as saved when it was
*Custom* or no rule has that name any more ([D-RULES-2](../decisions/rules.md)).

## Saving

**Save batch** writes, verifies and commits on its own thread ([04 Save](../workflow/04-save.md)); the stage
and a progress bar stand above the button:

```
│  Verifying the outputs …  page 143 of 257                                              │
│  ██████████████████████████████████░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░            │
```

The stages are *Copying inputs*, *Writing*, *Verifying*, *Saving*. A finding of the verifier stops the save
and asks, the errors and the warnings in two lists, never one ([verification](../app/verification.md#two-severities-never-one-list)):

```
┌────────────────────────────────────────────────────────────────────────────────────────┐
│  The saved files do not match the plan.                                                │
│  Errors: 1                                                                             │
│  · page 13 of labels_1.pdf (order 580000000000000001) is in no output.                 │
│  Warnings: 1                                                                           │
│  · 3-A Sepatu x130.pdf: every page is there, but not in the printing order.            │
│  [ Save anyway ]   [ Cancel — nothing is saved ]                                       │
└────────────────────────────────────────────────────────────────────────────────────────┘
```

**Save anyway** saves the batch with the findings on its Day card; **Cancel — nothing is saved** keeps the
draft on this screen.
