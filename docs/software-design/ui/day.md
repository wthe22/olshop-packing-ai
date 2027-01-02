# Day

The start screen: what has been saved on the open date, for every account, and the way to the next batch.

```
┌────────────────────────────────────────────────────────────────────────────────────────┐
│ [▯] ◈ Packing v0.13                             Search   Stats   Reminders   ⋯ More    │
├────────────────────────────────────────────────────────────────────────────────────────┤
│ Wed, 7 Oct (today) (2 batches) (729 labels)      [Day summary] [Reprint] [+ New batch] │
│                                                                                        │
│  ┌ Batch 2  saved 09:12 · 2 input PDFs · 129 labels · 2 accounts ── [Amend] [Revert] ┐ │
│  │  2-A  Sepatu              88 labels    3 contents              [✓] [Print] [Open] │ │
│  │    🔔 580000000000000001  page 12   Buyer wants black, not pink.                  │ │
│  │  2-Z  Lainnya             41 labels   12 contents Sent 09:14 ✕ [ ] [Print] [Open] │ │
│  │  [Summary]  2 errors, saved anyway ▸  1 warning ▸                  [Open folder]  │ │
│  └───────────────────────────────────────────────────────────────────────────────────┘ │
│  ┌ Batch 1  saved 07:40 · 3 input PDFs · 600 labels · 1 account ─────────────────────┐ │
│  │  1-A  Sepatu             172 labels    4 contents              [ ] [Print] [Open] │ │
│  │  1-B  Spion & Knalpot     35 labels    4 contents              [ ]      ⚠ missing │ │
│  │  1-Z  Lainnya            393 labels   38 contents              [ ] [Print] [Open] │ │
│  │  [Summary]  1 copy left out ▸  No warnings  1 input PDF missing ▸  [Open folder]  │ │
│  └───────────────────────────────────────────────────────────────────────────────────┘ │
│  Saved on the 7 dates before: not checked [Check]                                      │
└────────────────────────────────────────────────────────────────────────────────────────┘
```

- **The open date** is the title, *Wed, 7 Oct 2026*, with a chip that says how far from today it is: *today* in orange,
  *yesterday* or *2 days ago* in grey (*tomorrow*, *in 2 days* for a date after); the title bar does not repeat it
  (R-UI-37). Its batches and labels stand beside it as pills.
  The title and the bar's buttons stay in view while the batches scroll, as on New batch, Sort and Summary.
- Newest batch on top, each a card whose shaded head is *Batch 2* in bold and its save time, input PDFs and labels,
  then how many accounts its orders are of (*2 accounts*). Each group PDF: `<batch>-<code>`, the group's name,
  its labels in bold and its order contents (*88 labels*, *3 contents*); its pages stand on
  [Reprint](reprint.md), where they are needed; the code is a chip in the logo's blue. Each count is a column
  of its own, its number right-aligned in a fixed width and its word after it in the muted colour, so the
  numbers of a card stand under each other.
- **Print** opens the print preview of a group PDF over the app's window,
  the one Chrome shows: printer, pages, copies, paper size, scale, margins, two-sided
  ([D-APP-26](../decisions/app-features.md)).
- **Sent hh:mm** stands before the tick of a group PDF (in a small window before its counts) from the moment
  its **Print** opens the preview (not on a past date that is read only): the
  group's `press_print_time` in `day.toml`. The preview does not tell the app whether Print or Cancel was
  pressed, so its ✕ takes the mark back, without a question, when the print was cancelled or failed.
- **The printed tick** beside each group PDF, as large as **Open**, is the second check: the labels came out
  and the group is done. It can be ticked with or without *Sent* (a small amend whose labels were all
  printed already is ticked at once); while ticked, *Sent* is not shown. It carries no word; its tooltip says
  what a press does, *Mark as done*, or *Mark as not done* on a ticked one; while it is off, why. It is the
  group's `is_printed`.
- Both marks are saved at once in `day.toml`
  ([05 After the save](../workflow/05-after-save.md#16-print-sent-and-printed)), so they survive a restart.
  They are notes only: nothing is enforced or blocked. A batch written again by an **Amend** starts with
  neither.
- **Open** shows the group PDF in the app's PDF viewer over the
  screen, titled with the date and the file and as wide as the page, and never narrower than
  44 rem, so the web view keeps **Print** on its toolbar; its **Open with default app** sends the
  file to the PC's PDF viewer, and its close or Escape returns to the screen ([D-UI-26](../decisions/ui-screens.md)). A print from either viewer
  marks nothing. Before **Print** or **Open**, an output PDF that is not there any more is written again and
  checked ([search › A missing output](../app/search.md#a-missing-output)), with the dialog *Creating `<file>`
  again*. **Open folder** opens the date folder in Explorer.
- **Reprint**, in the bar, prints again the pages of a group PDF that the printer skipped or spoiled
  ([Reprint](reprint.md)). Its **Mark as done** and **Mark as not done** are the same tick.
- **Summary** opens the batch's [Summary](summary.md) in the app, read from the date's files; its **Save to
  PDF** saves it where the owner chooses.
- **▸** on a group PDF's row opens its order contents under it in printing order, the same table as
  [on the Sort screen](sort.md), set in a little from the group's code, read from the date's files. The row's own tick, **Print** and **Open** stay where they are.
- **A reminder** whose order a group PDF holds stands right under its row, never behind **▸**: a bell, the
  Order ID, the page or pages of its label in the PDF (*page 5*, *pages 5–6*), and the notes, when the
  reminder is for this date ([Reminders](reminders.md)). The page
  opens the PDF there in the viewer, made again first when it is not in the folder; it is plain text when
  the row has no **Open**, or its **Open** is off.
- **Amend** and **Revert** appear only on the newest batch ([05 After the save](../workflow/05-after-save.md)):
  - Revert asks: "Revert batch 2?" — "Input PDFs will be deleted from the data folder. Save a copy?" [Save] [Discard] [Cancel]. **Save** opens the Windows folder picker, titled *Choose where to keep the input PDFs of batch
    2*; closing it reverts nothing. Saved, the green line reads *Batch 2 reverted. Its input PDFs are in
    D:\Kept\2026-10-07 batch 2 reverted 14.05.* (R-APP-11)
  - Amend asks: "Amend batch 2?" — "Editing the current batch will create new labels. The current labels will be lost. Continue?" [Amend] [Cancel], then reads the batch's inputs again,
    with a progress bar, and opens the Sort screen titled
    *Amend batch 2* ([Sort](sort.md)).
- **One row per output PDF**, by what the folder holds ([D-APP-55](../decisions/date-files.md)); a button
  appears only if there is something to do:

  | The output PDF | The row shows |
  |---|---|
  | is in the folder | **Print** and **Open** as usual |
  | is gone, every input PDF it is made from is there | **Print** and **Open** greyed; pressing makes it again (tooltip *This PDF is not in the data folder, so it will be created again*). On a past date that is read only they are off (*This PDF is not in the data folder. To create it again, turn off Read only with the switch at the bottom of the page*); on a date read only until the app starts again **Open** is off (*This PDF is not in the data folder. It cannot be created again while this date is read only*), and in read-only mode too (*This PDF is not in the data folder and cannot be created again in Read-only*) |
  | is gone, an input PDF it is made from is gone or changed (the date still has other inputs) | *⚠ missing*, no button |
  | is gone, the date holds no input PDF (cleaned up) | *PDF deleted*, no button |

  A group PDF is made again from only the input PDFs its own orders come from; another input of the batch
  may be gone.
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
  pages in no copy, *Pages* · *Why* (*No Order ID read*, *Packing list, not a label*, *Not part of a label*,
  *Another order's page*), to print by hand from the input PDF
  ([D-APP-59](../decisions/app.md)). Open lists stand one group's gap apart.
- **`<n>` errors, saved anyway ▸**, in red, appears on a batch saved anyway and lists the verifier's
  errors; its warnings are under **`<n>` warnings ▸**. They stay until the batch is reverted or amended.
- **`<n>` input PDFs missing or changed ▸** (or only *missing*, only *changed*) appears when an input of
  the batch is not in the date's input folder or has changed since it was saved. It opens the files under
  what each kind means: *Missing: an amend cannot use them*, then the file names; *Changed since saved:
  used as they are*, then the file names ([D-APP-68](../decisions/date-files.md)).
- **Day summary** opens the open date's [Summary](summary.md) in the app; its **Save to PDF** saves the
  [day summary](../labels/day-summary.md) where the owner chooses. It is off while the date has no batch.
- **Check**, on the line under the cards, *Saved on the 7 dates before: not checked*, looks for every
  order the date saved on the 7 dates before and folds what it finds into that line, as the New batch list
  does: *31 orders also saved on the 7 dates before ▸ ⚠ 12 with the same label on every date · 19 differ on
  some date*, an
  order counted once, closed at first. It opens a table
  of them, each with the date's input PDF and pages that hold it
  ([Check](duplicates.md#check-the-dates-before)); or the line says *none*. It only warns, stands
  under the cards so an open list never moves a batch's **Print** and **Open**, shows while the date has
  orders, and keeps nothing: the result goes when the date or its orders change
  ([D-UI-47](../decisions/ui-screens.md)).
- Checking saved orders against their labels has a page of its own, [Check data](check-data.md).
- **The files card**: a file of the date changed outside the program or missing (`day.toml` whose seal does
  not hold, a file whose SHA-256 is not the one `checksum.toml` holds, or one of the five beside `day.toml`
  not there) is a yellow card above the batches, a line a file: *label-pages.csv was changed outside the app:
  it is used as it is*, or *label-pages.csv is missing* ([files](../data/files.md)).
  - A changed file, or `summary.toml` or `checksum.toml` missing, is only a warning
    ([D-APP-68](../decisions/date-files.md)): it is read as it is, every write goes ahead, and the next
    change writes it again, so the card goes. **Read only** shows what is there, hides every write of the
    date and refuses it until the app starts again; its tooltip says so. Once Read only, the card's foot
    is the line *Read only until the app starts again: no changes to this date can be saved.* Read-only mode
    does not offer it.
  - `label-pages.csv`, `order-contents.csv` or `problems.toml` missing: the card's foot is *Nothing of this date
    can be saved until the missing file is back.*, with no button, and every change of the date is refused
    ([D-APP-71](../decisions/date-files.md#d-app-71--a-date-is-six-files-fix-puts-values-right-and-never-what-was-printed)).
    The batches show without their pages.
  - A file that is not UTF-8 text or does not agree with the others is damage, named.
- A file of the date that cannot be read is a line of its own above the batches: *A file of this date
  cannot be read (day.toml: …). The date can be viewed, but no changes to it can be saved.* The inputs
  that are missing or changed are a fold of their batch's foot (above).
- A data folder that also holds data of an older version shows one line: *This folder also holds data of
  an older version, v0.4 (`Toko Contoh\`, …). It is not read.* [Open folder]
  ([accounts](../app/accounts.md#data-of-older-versions)).
- **A date with all PDFs deleted** ([cleanup](../app/archive.md#a-date-with-all-pdfs-deleted)) has no line
  of its own: each output PDF row says *PDF deleted*, and its cards keep their groups, counts, marks and
  lists, without **Amend**, **Revert** and **+ New batch**.
- **A date with Output PDFs deleted** ([cleanup](../app/archive.md#a-date-with-output-pdfs-deleted)) has no
  line either: its rows follow the table above, and everything else is as on any date.
- A date with nothing saved shows "Nothing saved on this date yet." and **New batch**.
- **A past date opens read only.** A switch, **Read only**, is the last thing of the page: at the window's foot
  when the date is short, after the last card when it is long, so it is not switched off in passing. While it
  is on, **+ New batch**, **Amend**, **Revert**, the **Printed** ticks and *Sent*'s ✕ are off (tooltip *Read
  only is on. To turn it off, use the switch at the bottom of the page*), and a PDF that is not in the folder is not made again; its **Print** and **Open** are off, and
  [Reprint](reprint.md) does not list it. **Open**, **Print** (which then notes no *Sent*), **Reprint**, the
  summaries and **Check** work. Off, the line reads *⚠ Edit mode: read only is off* in amber. Opening a date
  again switches it on; nothing is stored. A date left open past midnight is a past date from then on. A date
  that is read only for another reason (read-only mode, the files card) has no switch: its **Printed** ticks
  are off with the tooltip *This date is read only until the app starts again* (in read-only mode the
  mode's line, *Read-only: the data can be viewed but not changed.*), and a PDF that is not in the
  folder is not made again (the table above).
- **+ New batch** saves into the open date. On a past date it waits for the switch, and then asks nothing. On
  a date ahead of today it is muted (its tooltip says why) and asks first, as a
  [warning](README.md#questions-waits-and-how-things-are-written): "⚠ Are you sure? Wed, 7 Oct 2026 is not
  today." — "Today is Tue, 6 Oct 2026. This adds the new batch to a **future date**." [Add] [Cancel], Enter
  answering **Cancel** ([D-UI-15](../decisions/ui.md)).
- After **Save batch**, the new batch is on top with a green line "Batch 3 saved: 3 group PDFs."
  for a few seconds.
