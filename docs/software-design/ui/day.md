# Day

The start screen: what has been saved on the open date, for every account, and the way to the next batch.

```
┌────────────────────────────────────────────────────────────────────────────────────────┐
│ [☰] Packing v0.8.0-beta.5                    [Search] [Accounts] [Sort rules] [Settings]│
├────────────────────────────────────────────────────────────────────────────────────────┤
│  Wed, 7 Oct (today) (2 batches) (729 orders) (5 group PDFs) [Check data] [Day summary] [+ New batch]│
│                                                                                        │
│  ┌ Batch 2  saved 09:12 · 2 files · 129 orders · 2 accounts ───────── [Amend] [Revert] │
│  │  2-A  Sepatu            88 orders    3 contents               [✓] [Print] [Open]  │ │
│  │  2-Z  Lainnya           41 orders   12 contents  Sent 09:14 ✕ [ ] [Print] [Open]  │ │
│  │  [Summary]                                Saved with 2 errors ▸   Warnings: 1 ▸    │ │
│  └───────────────────────────────────────────────────────────────────────────────────┘ │
│  ┌ Batch 1  saved 07:40 · 3 files · 600 orders · 1 account ──────────────────────────┐ │
│  │  1-A  Sepatu           172 orders    4 contents               [ ] [Print] [Open]  │ │
│  │  1-B  Spion & Knalpot   35 orders    4 contents    [ ]  ⚠ missing [Print] [Open]  │ │
│  │  1-Z  Lainnya          393 orders   38 contents               [ ] [Print] [Open]  │ │
│  │  [Summary]                Warnings: none   Left out: 3 ▸           [Open folder]  │ │
│  └───────────────────────────────────────────────────────────────────────────────────┘ │
│  ┌ Reprints · 1 file · 3 orders ─────────────────────────────────────────────────────┐ │
│  │  R1   made 09:40     3 orders                        Orders ▾   [Print] [Open]    │ │
│  │       580000000000000042  JY0000001234  jnt  Sepatu ×1      Wed, 7 Oct · 2-A     │ │
│  │       580000000000000057  JY0000001235  jnt  Spion Beat ×2  Wed, 7 Oct · 2-B     │ │
│  │       580000000000000061  JY0000001240  jnt  Sepatu ×2      Tue, 6 Oct · 1-A     │ │
│  └───────────────────────────────────────────────────────────────────────────────────┘ │
└────────────────────────────────────────────────────────────────────────────────────────┘
```

- **The open date** is the title, *Wed, 7 Oct 2026*, with a *today* pill when it is today; the title bar
  does not repeat it (R-UI-37). Its counts stand beside it as pills (no reprint, no pill for them).
- Newest batch on top, each a card whose shaded head is *Batch 2* in bold and its save time, files and
  orders, then how many accounts its orders are of (*2 accounts*). Each group PDF: `<batch>-<code>`, the group's name, its orders and their order
  contents (*88 orders*, *3 contents*); the code is a chip in the logo's blue. Each count is a column of its own, its number right-aligned in a
  fixed width and its word after it in the muted colour, so the numbers of a card stand under each other.
- **Print** opens the print preview of a group PDF or a reprint over the app's window,
  the one Chrome shows: printer, pages, copies, paper size, scale, margins, two-sided
  ([D-APP-26](../decisions/app-features.md)).
- **Sent hh:mm** stands before the tick of a group PDF from the moment its **Print** opens the preview: the
  group's `press_print_time` in `day.toml`. The preview does not tell the app whether Print or Cancel was
  pressed, so its ✕ takes the mark back, without a question, when the print was cancelled or failed.
- **The printed tick** beside each group PDF, as large as **Open**, is the second check: the labels came out
  and the group is done. It can be ticked with or without *Sent* (a small amend whose labels were all
  printed already is ticked at once); while ticked, *Sent* is not shown. It carries no word; its tooltip and
  screen-reader name say *Printed* and name the file. It is the group's `is_printed`.
- Both marks are saved at once in `day.toml`
  ([05 After the save](../workflow/05-after-save.md#16-print-sent-and-printed)), so they survive a restart.
  They are notes only: nothing is enforced or blocked. A batch written again by an **Amend** starts with
  neither.
- **Open** opens the group PDF, or the batch's summary PDF of all accounts, in the PC's default PDF viewer;
  a print from there marks nothing. A summary PDF has no **Print** ([D-APP-29](../decisions/accounts.md)). Before **Print** or **Open**, a file that is not there any more (deleted in Explorer)
  is written again and checked ([reprint › A missing output](../app/reprint.md#a-missing-output)), with the
  dialog *Writing `<file>` again*; a summary PDF written again has the program's current layout. **Open
  folder** opens the date folder in Explorer.
- **Summary** opens the batch's [Summary](summary.md) in the app, read from the date's files; its **PDF**
  writes and opens the PDF.
- **▸** on a group PDF's row lists its order contents in printing order, as on the Plan screen
  (`Sepatu Standar Samping Motor ×1 · 80 orders`), read from the date's files.
- **Amend** and **Revert** appear only on the newest batch ([05 After the save](../workflow/05-after-save.md)):
  - Revert asks: "Undo batch 2?" — "Its 2 group PDFs and summary PDF are removed. Save asks for a folder
    to copy its label PDFs into; Discard keeps no copy. Throw away its printed labels." [Save] [Discard]
    [Cancel]. **Save** opens the Windows folder picker, titled *Choose where to keep the label PDFs of batch
    2*; closing it reverts nothing. Saved, the green line reads *Batch 2 undone. Its label PDFs are in
    D:\Kept\2026-10-07 batch 2 reverted 14.05.* (R-APP-11)
  - Amend asks: "Redo batch 2?" — "Its labels are read again with the sort rule default. After saving,
    print its PDFs again." [Redo] [Cancel], then reads the batch's inputs again, with a progress bar, and opens the Plan screen titled
    *Redo batch 2* ([Plan](plan.md)).
- **⚠ missing** stands before the button of an output the open-time check found missing; **Open** and
  **Print** write it again.
- **Warnings ▸** expands the batch's warnings (the same texts as on the Plan screen).
- **Left out: `<n>` ▸** appears when copies were left out: each order, its input and pages, the reason
  (*repeat in this batch* or *saved earlier*) and the copy that stays.
- **Saved with `<n>` errors ▸** appears on a batch saved anyway and lists the verifier's errors; its
  warnings are under **Warnings ▸**. They stay until the batch is reverted or amended.
- **Reprints**, a card under the batches when the date has any: one row per reprint like a group PDF's —
  `R<n>`, *made hh:mm* (the reprint file's modify time; none when the file is not there), its orders as a
  count column, **Print**, **Open** — and **Orders ▸**, which lists its orders as Search shows them (Order
  ID, tracking ID, courier, items, the date and group PDF it was saved in). A reprint stores only Order IDs,
  so each is shown as the newest live order of that ID on the reprint's date or before; one whose batch was
  reverted since shows its Order ID and *no longer saved*. Reprints are made on [Search](search.md).
- **Day summary** opens the open date's [Summary](summary.md) in the app; its **PDF** writes the
  [day summary](../labels/day-summary.md) and opens it. It is off while the date has no batch; the PDF is
  refused while a file of the date is changed and not accepted, or missing.
- **Check data**, beside **Day summary**, and **Read labels again**: [below](#check-data-and-read-labels-again).
- A file changed outside the program or missing (`orders.csv` or `order-contents.toml` whose hash
  `day.toml` does not hold, or that is not there; [D-APP-40](../decisions/date-files.md)) is a yellow card
  above the batches: *orders.csv was changed outside the program*, or *orders.csv is missing*. **Read labels
  again** writes both files from the stored label PDFs ([21](../workflow/05-after-save.md#21-read-labels-again));
  **Accept** (a changed file only) takes the file as it is when it is UTF-8 text, reads and agrees with the
  other two, and the next save writes its hash; a file changed again after that is named again; a file that does not agree with `day.toml` is refused with the disagreement named; **Read only** shows what is there, hides every write of the date and refuses it
  until the program starts again. Each button's tooltip says so. Once Read only, the card's foot is the line *Read only
  until the program starts again*.
- An input that is missing or changed is a line above the batches, naming the file and the batches that
  use it ([Messages](messages.md)).
- A data folder that also holds data of an older version shows one line: *This folder also holds data of
  Packing v0.4 (`Toko Contoh\`, …). It is not read.* [Open folder]
  ([accounts](../app/accounts.md#data-of-older-versions)).
- **An archived date** ([archive](../app/archive.md#an-archived-date)) shows the muted line *Archived: the PDFs
  of this date were removed.* under its title; its cards keep their groups, counts, marks and lists, without
  **Print**, **Open**, the missing marks, **Amend**, **Revert** and **+ New batch**.
- **A date that still holds `journal.jsonl`** shows nothing but one line: *This date is still in the format
  of v0.8.0-beta.4 and older: close Packing and run tools/migrate-journal.py convert on the data folder.
  Nothing of it is shown.* The app never converts it ([D-APP-45](../decisions/date-files.md)).
- A date with nothing saved shows "Nothing saved on this date yet." and **New batch**.
- **+ New batch** saves into the open date. On a date that is not today it is muted (its tooltip says
  why) and asks first: "Add a batch to Wed, 7 Oct 2026?" — "It is not today: today is Mon, 23 Nov 2026."
  [Add] [Cancel] ([D-UI-15](../decisions/ui.md)).
- After **Save batch**, the new batch is on top with a green line "Batch 3 saved: 3 group PDFs and the
  summary." for a few seconds.

## Check data and Read labels again

- **Check data** ([D-APP-41](../decisions/date-files.md)), off while the date has no batch or a file of it is
  named changed or missing (Read labels again is on that card), reads the labels
  again without writing and names each empty cell (shop, area, weight) that the labels fill: *2 empty cells
  the labels fill ▸*, each `<Order ID> · batch <b> · <column>`, with **Read labels again**. None: *Every order
  has what its label holds.* When the date's label PDFs are not all there (archived, or an input missing):
  *3 empty cells, not recoverable: the label PDFs are not all there ▸*, or *No cell is empty. The label PDFs
  of this date are not all there.*
- **Read labels again** (here or on the yellow card) asks first: "Read labels again?" — "Every batch of this
  date is read again from its stored label PDFs, and orders.csv and order-contents.toml are written again.
  The group PDFs, Sent marks and Printed ticks stay." [Read] [Cancel]. The waiting dialog shows *Reading
  labels: batch 1 (1 of 2), page 3 of 24*. What stops it is in
  [21 Read labels again](../workflow/05-after-save.md#21-read-labels-again) and
  [Messages](messages.md#checking-and-reading-labels-again).
- Read-only mode offers neither **Read labels again** nor the yellow card's buttons.
