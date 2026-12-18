# Day

The start screen: what has been saved on the open date, for every account, and the way to the next batch.

```
┌────────────────────────────────────────────────────────────────────────────────────────┐
│ [☰] Packing v0.10.0-beta.4 [Search] [Stats] [Accounts] [Sort rules] [Parse rules] [Settings]│
├────────────────────────────────────────────────────────────────────────────────────────┤
│ Wed, 7 Oct (today) (2 batches) (729 orders) (5 group PDFs) [Day summary] [+ New batch] │
│                                                                                        │
│  ┌ Batch 2  saved 09:12 · 2 files · 129 orders · 2 accounts ───────── [Amend] [Revert] │
│  │  2-A  Sepatu            88 orders    3 contents               [✓] [Print] [Open]  │ │
│  │  2-Z  Lainnya           41 orders   12 contents  Sent 09:14 ✕ [ ] [Print] [Open]  │ │
│  │  [Summary]  2 errors, saved anyway ▸  1 warning ▸                  [Open folder]  │ │
│  └───────────────────────────────────────────────────────────────────────────────────┘ │
│  ┌ Batch 1  saved 07:40 · 3 files · 600 orders · 1 account ──────────────────────────┐ │
│  │  1-A  Sepatu           172 orders    4 contents               [ ] [Print] [Open]  │ │
│  │  1-B  Spion & Knalpot   35 orders    4 contents    [ ]  ⚠ missing                 │ │
│  │  1-Z  Lainnya          393 orders   38 contents               [ ] [Print] [Open]  │ │
│  │  [Summary]  1 copy left out ▸  No warnings  1 input PDF missing ▸  [Open folder]  │ │
│  └───────────────────────────────────────────────────────────────────────────────────┘ │
│  ┌ Reprints · 1 file · 3 orders ─────────────────────────────────────────────────────┐ │
│  │  R1   made 09:40     3 orders                        Orders ▾   [Print] [Open]    │ │
│  │       580000000000000042  JY0000001234  jnt  Sepatu ×1      Wed, 7 Oct · 2-A     │ │
│  │       580000000000000057  JY0000001235  jnt  Spion Beat ×2  Wed, 7 Oct · 2-B     │ │
│  │       580000000000000061  JY0000001240  jnt  Sepatu ×2      Tue, 6 Oct · 1-A     │ │
│  └───────────────────────────────────────────────────────────────────────────────────┘ │
│  Saved on the 7 dates before: not checked [Check]                                      │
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
- **Open** shows the group PDF in the app's PDF viewer over the
  screen, titled with the date and the file and as wide as the page, and never narrower than
  44 rem, so the web view keeps **Print** on its toolbar; its **Open with default app** sends the
  file to the PC's PDF viewer, and its close or Escape returns to the screen ([D-UI-26](../decisions/ui-screens.md)). A print from either viewer
  marks nothing. Before **Print** or **Open**, an output PDF that is not there any more is written again and
  checked ([reprint › A missing output](../app/reprint.md#a-missing-output)), with the dialog *Writing `<file>`
  again*. **Open folder** opens the date folder in Explorer.
- **Summary** opens the batch's [Summary](summary.md) in the app, read from the date's files; its **Save to
  PDF** saves it where the owner chooses.
- **▸** on a group PDF's row lists its order contents in printing order, as on the Sort screen
  (`Sepatu Standar Samping Motor ×1 · 80 orders`), read from the date's files.
- **Amend** and **Revert** appear only on the newest batch ([05 After the save](../workflow/05-after-save.md)):
  - Revert asks: "Undo batch 2?" — "Its 2 group PDFs are removed. Save asks for a folder
    to copy its input PDFs into; Discard keeps no copy. Throw away its printed labels." [Save] [Discard]
    [Cancel]. **Save** opens the Windows folder picker, titled *Choose where to keep the input PDFs of batch
    2*; closing it reverts nothing. Saved, the green line reads *Batch 2 undone. Its input PDFs are in
    D:\Kept\2026-10-07 batch 2 reverted 14.05.* (R-APP-11)
  - Amend asks: "Redo batch 2?" — "Its labels are read again with the sort rule default. After saving,
    print its PDFs again." [Redo] [Cancel], then reads the batch's inputs again, with a progress bar, and opens the Sort screen titled
    *Redo batch 2* ([Sort](sort.md)).
- **One row per output PDF**, by what the folder holds ([D-APP-55](../decisions/date-files.md)); a button
  appears only if there is something to do:

  | The output PDF | The row shows |
  |---|---|
  | is in the folder | **Print** and **Open** as usual |
  | is gone, every input PDF it is made from is there | **Print** and **Open** greyed, like **+ New batch** on a past date; pressing makes it again (tooltip *`<file>` is not in the folder: Open and Print make it again.*) |
  | is gone, an input PDF it is made from is gone or changed (the date still has other inputs) | *⚠ missing*, no button |
  | is gone, the date holds no input PDF (cleaned up) | *PDF deleted*, no button |

  A group PDF is made again from only the input PDFs its own orders come from; another input of the batch
  may be gone. A reprint row follows the same table.
- **The card's foot** holds **Summary**, then its folds, each its count and then what it counts, closed at
  first: **▸** turns to **▾** while it is open, and its list stands under the foot under a small head
  (*Left out of the output PDFs*, *Errors the check before saving found*, *Warnings*), so two lists open
  one under the other stay apart. **Open folder** ends it.
- **`<n>` warnings ▸** expands the batch's warnings (the same texts as on the Sort screen); *No warnings*
  when there are none.
- **`<n>` copies left out ▸** (*1 copy and 3 pages left out ▸* when pages in no copy are left out too)
  appears when copies or pages were left out. It opens the table New batch and the Sort screen show,
  *Order* · *Left out* · *Copy kept* (*labels_1.pdf p. 4*, *batch 1's copy*, or *none*), a long file name cut
  in the middle and whole on hover, the pages in a narrow column of their own, the rows by Order ID; then the
  pages in no copy, *Pages* · *Why* (*No Order ID read*, *Packing list, not a label*, *Not a label or part of
  one*, *Names another order than its label*), to print by hand from the input PDF
  ([D-APP-59](../decisions/app.md)). Open lists stand one group's gap apart.
- **`<n>` errors, saved anyway ▸**, in red, appears on a batch saved anyway and lists the verifier's
  errors; its warnings are under **`<n>` warnings ▸**. They stay until the batch is reverted or amended.
- **`<n>` input PDFs missing or changed ▸** (or only *missing*, only *changed*) appears when an input of
  the batch is not in the date's input folder or has changed since it was saved. It opens the files under
  what each kind means: *Missing: an amend cannot use them*, then the file names; *Changed since saved:
  used as they are*, then the file names ([D-APP-68](../decisions/date-files.md)).
- **Reprints**, a card under the batches when the date has any: one row per reprint like a group PDF's —
  `R<n>`, *made hh:mm* (the reprint file's modify time; none when the file is not there), its orders as a
  count column, **Print**, **Open** — and **Orders ▸**, which lists its orders as Search shows them (Order
  ID, tracking ID, courier, items, the date and group PDF it was saved in). A reprint stores only Order IDs,
  so each is shown as the newest live order of that ID on the reprint's date or before; one whose batch was
  reverted since shows its Order ID and *no longer saved*. Reprints are made on [Search](search.md).
- **Day summary** opens the open date's [Summary](summary.md) in the app; its **Save to PDF** saves the
  [day summary](../labels/day-summary.md) where the owner chooses. It is off while the date has no batch.
- **Check**, on the line under the cards, *Saved on the 7 dates before: not checked*, looks for every
  order the date saved on the 7 dates before and folds what it finds into that line, as the New batch list
  does: *31 orders saved on the 7 dates before ▸ ⚠ 12 the same on every date · 19 differ on some date*, an
  order counted once, closed at first. It opens a table
  of them ([Check](duplicates.md#check-the-dates-before)); or the line says *none*. It only warns, stands
  under the cards so an open list never moves a batch's **Print** and **Open**, shows while the date has
  orders, and keeps nothing: the result goes when the date or its orders change
  ([D-UI-47](../decisions/ui-screens.md)).
- **Read labels again**: [below](#read-labels-again). Checking saved orders against their labels has a page of
  its own, [Check data](check-data.md).
- A file changed outside the program or missing (`day.toml` whose seal does not hold, `orders.csv` or
  `order-contents.toml` whose hash `day.toml` does not hold, or one that is not there; [D-APP-40](../decisions/date-files.md)) is a yellow card
  above the batches: *orders.csv was changed outside the program: it is used as it is*, or *orders.csv is
  missing*. A changed file is only a warning ([D-APP-68](../decisions/date-files.md)): it is read as it is, every write goes ahead, and
  the next save writes its hash, so the card goes; one that is not UTF-8 text or does not agree with
  `day.toml` is damage, named. A missing file takes no write. **Read labels again** writes both files from
  the stored input PDFs ([21](../workflow/05-after-save.md#21-read-labels-again)); **Read only** shows what
  is there, hides every write of the date and refuses it until the program starts again. Each button's tooltip says so. Once Read only, the card's foot is the line *Read only
  until the program starts again*.
- A file of the date that cannot be read as written is a line of its own above the batches. The inputs
  that are missing or changed are a fold of their batch's foot (above).
- A data folder that also holds data of an older version shows one line: *This folder also holds data of
  Packing v0.4 (`Toko Contoh\`, …). It is not read.* [Open folder]
  ([accounts](../app/accounts.md#data-of-older-versions)).
- **A date with all PDFs deleted** ([cleanup](../app/archive.md#a-date-with-all-pdfs-deleted)) has no line
  of its own: each output PDF row says *PDF deleted*, and its cards keep their groups, counts, marks and
  lists, without **Amend**, **Revert** and **+ New batch**.
- **A date with Output PDFs deleted** ([cleanup](../app/archive.md#a-date-with-output-pdfs-deleted)) has no
  line either: its rows follow the table above, and everything else is as on any date.
- A date with nothing saved shows "Nothing saved on this date yet." and **New batch**.
- **+ New batch** saves into the open date. On a date that is not today it is muted (its tooltip says
  why) and asks first: "Add a batch to Wed, 7 Oct 2026?" — "It is not today: today is Mon, 23 Nov 2026."
  [Add] [Cancel] ([D-UI-15](../decisions/ui.md)).
- After **Save batch**, the new batch is on top with a green line "Batch 3 saved: 3 group PDFs and the
  summary." for a few seconds.

## Read labels again

- **Read labels again** (on the yellow card) asks first: "Read labels again?" — "Every batch of this
  date is read again from its stored input PDFs, and orders.csv and order-contents.toml are written again.
  The group PDFs, Sent marks and Printed ticks stay." [Read] [Cancel]. The waiting dialog shows *Reading
  labels: PDF 2 of 5, page 3 of 24*, the date's input PDFs counted over all its batches. What stops it is in
  [21 Read labels again](../workflow/05-after-save.md#21-read-labels-again) and
  [Messages](messages.md#checking-and-reading-labels-again).
- Read-only mode offers neither **Read labels again** nor the yellow card's buttons.
