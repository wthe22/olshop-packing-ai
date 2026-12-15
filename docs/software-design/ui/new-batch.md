# New batch

Choose the label files of this batch, then read them. The sort rule is chosen on the [Plan](plan.md#the-sort-rule) screen.

```
┌────────────────────────────────────────────────────────────────────────────────────────┐
│  Wed, 7 Oct 2026 (today)                                                               │
│  New batch 3                                                            [Cancel]       │
│  ┌ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ┐       │
│     Drop input PDFs here, or  [Add files]                                              │
│  └ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ┘       │
│  1  10-07_11-02-10_Shipping label+Packing slip_1.pdf 200 pages downloaded 11:02    [×] │
│  2  10-07_11-02-21_Shipping label+Packing slip_2.pdf  57 pages downloaded 11:02    [×] │
│  3  10-07_09-05-49_…slip_2.pdf  41 pages downloaded 09:05 used in batch 2          [×] │
│     labels (1).pdf is the same file as 2: listed once.                                 │
│  Selected: 3 files · 298 pages                                         [ Read labels ] │
└────────────────────────────────────────────────────────────────────────────────────────┘
```

- **The open date** stands over the bar as on the Day screen, with *today*, or *not today* in amber: the batch
  is saved into it ([D-UI-15](../decisions/ui.md)). The Plan screen shows it the same way.
- **Add files** opens the Windows file dialog (several files at once, in the folder used last). Dropping
  files onto the window does the same.
- Each listed file shows its page count and *downloaded* with its modify time; its SHA-256 is taken at once
  ([02 Read](../workflow/02-read.md#3-choose-the-files)). A file whose bytes equal a listed file is not listed
  again: a line names both, until that listed file is taken off. A file that is an input of a live batch of
  this date shows *used in batch n* in orange: it can be read, its orders are then found as already saved.
  On an amend's selection page the batch being redone is never named so. **×** takes a file off the list,
  and with it only what was about that file ([D-UI-33](../decisions/ui-screens.md)).
- Files are read in the order of the list, sorted by file name (= download time and part number). **Read
  labels** needs at least one file.
- Two files that hold the same orders (a download printed again) stop the read, each marked *Same 200
  orders as file 2*: one is taken off first ([Repeated orders](duplicates.md#a-file-printed-again)).
- After a read the batch stays here ([D-UI-37](../decisions/ui-screens.md)): each file that holds a repeat
  says how many of its orders are also in which other files, and under the list stand the copies left out,
  the changed orders to pick, the orders saved earlier today and **Check** of the 7 dates before
  ([Repeated orders](duplicates.md#after-the-read)). **Continue to the plan** takes the place
  of **Read labels** while the list is the one read. The file lines follow their files: with a file taken off
  or added, a repeat stays while two of its copies are listed, the files numbered as the list now stands; a
  read that stops or is cancelled lets the earlier read go.
- **Continue to the plan** opens the Plan screen ([Plan](plan.md)). **Cancel** leaves the batch and returns to the Day screen; **Back** on the Plan screen returns here
  with the files still listed, and **Read labels** reads them again from the start (plan changes are lost).

## The amend's file list

**Back** on an amend's Plan screen opens this page, titled *Redo batch 2*, so the batch's files can change:

- The batch's own inputs are listed first, from the date folder, in `day.toml`'s order, then what the owner added.
- **Add files** and a drop add any PDF on the PC; **×** takes a file off, and its orders stay unsaved for a
  later batch ([D-APP-19](../decisions/app-features.md)).
- **Read labels** reads the list as an amend and opens the Plan screen again. **Cancel** returns to the Day
  screen and writes nothing.

## Reading

The screen stays as it is while the labels are read ([D-UI-18](../decisions/ui-screens.md)): the drop
area and the file list stay in place, and the progress bar stands under the list.

```
│  1  10-07_11-02-10_Shipping label+Packing slip_1.pdf 200 pages downloaded 11:02    [×] │
│  2  10-07_11-02-21_Shipping label+Packing slip_2.pdf  57 pages downloaded 11:02    [×] │
│  Reading labels: page 143 of 257 (file 1 of 2)                                         │
│  ███████████████████████████████████████░░░░░░░░░░░░░░░░░░░░░░░░░         [Cancel]    │
```

**Cancel** stops reading; nothing is written. A stop ([Messages](messages.md)) ends the reading and names
every problem of every file at once ([D-UI-21](../decisions/ui-screens.md)). Every row keeps its name, pages,
download time and **×** in the same columns; its marks stand after the name, in the room the name leaves: a
repeat's group chip, *used in batch n*, and a problem's short name in red (*No packing slip*, or *2 problems*)
with a chevron. A row with a problem has a red bar at its left. The chevron opens the row's problems under
it, one line each: the short name, its pages (*pages 1–41*) and what to do. Under the list one line counts
them, *Not read: 3 problems in 2 files*, with **Details ▸**, which opens every row; a stop about no one file
(every order saved already) stands under that line. A file that does not open as a PDF is marked *Not a
readable PDF* as soon as it is added, with no page count. The files stay listed, so one can be taken off or
added and **Read labels** pressed again. A file taken off takes its problems along; every other file keeps
its own, counted again in the line. A stop about no one file goes with any change of the list: the next read
says it again if it still holds.

```
│  10-07_11-02-10_Shipping label+Packing slip_1.pdf             200 pages  downloaded 11:02  [×] │
│▌ labels (3).pdf  No packing slip ▾                              41 pages  downloaded 09:05  [×] │
│▌   No packing slip  pages 1–41   In the seller centre, download the labels again with      │
│▌                                 Shipping label + Packing slip.                            │
│▌ broken.pdf  Not a readable PDF ▸                                         downloaded 09:06  [×] │
│  Not read: 2 problems in 2 files.  Details ▸                                                │
│  Selected: 3 files · 241 pages                                              [ Read labels ] │
```

## The logo prompt

A header image the app has never seen is asked about once, before the Plan screen. Only images in the
page's top 40 pt are asked about ([D-LABEL-9](../decisions/label.md)), so the frame, the barcodes and the
QR never are. The picture is the image as printed, and the count says how many pages carry it:

```
┌────────────────────────────────────────────────────────────────────────────────────────┐
│  Which courier is this logo?                                                           │
│    [ SICEPAT EKSPRES ]                                 4 pages · 4 orders               │
│    [J&T Express] [SiCepat] [J&T Cargo] [IDX] [SPX] [New courier]   [Not a courier] [I don't know] [Skip all] │
└────────────────────────────────────────────────────────────────────────────────────────┘
```

- Under them, the whole label page the image (or tag) is on, so the owner sees whose label it is
  ([D-APP-53](../decisions/date-files.md)). The [Check data](check-data.md) page asks with the same prompt.
- **A courier name** (the couriers of `parser.toml`) names those orders at once, and the hash is
  added to that courier's `logos` ([D-LABEL-10](../decisions/label.md)): it is never asked about again.
- **New courier** puts the courier form in place of the buttons, the label page still above it
  ([D-UI-38](../decisions/ui-screens.md)):

  ```
  ┌────────────────────────────────────────────────────────────────────────────────────────┐
  │  Which courier is this logo?                                                           │
  │    [ JNE ]                                              1 page · 1 order               │
  │    Name         [JNE                                  ]                                │
  │    Tracking ID  [TG\d{10}                             ]                                │
  │                 Fits TG0000001234 on this label                                        │
  │    [Add] [Back]                                                                        │
  └────────────────────────────────────────────────────────────────────────────────────────┘
  ```

  *Tracking ID* is a regex the whole tracking ID fits, drafted from the token of the page most like a
  tracking ID (the one printed most often with eight digits or more in a row, not the order ID): its
  letters as they are, each run of digits `\d{n}` (`TG0000001234` → `TG\d{10}`). The owner puts it right
  when it is wrong; the line under it says *Fits TG0000001234 on this label*, *Does not fit …* or *Not a
  regex*. **Add** is off until both have something; it writes the courier into `parser.toml`
  ([parser](../rules-file/parser.md)), then names the image with it as a courier name does. A refused name
  or form is said under the boxes and nothing is written. **Back** (and Esc) returns to the buttons. A
  tag's form asks only the name: an instant label prints no tracking ID.
- **Not a courier** answers for a buying channel's strip (`tokopedia | TikTok`, `TikTok Shop`, `Shopee`, …):
  the hash goes to `not_courier.logos` and the image is never asked about again.
- **I don't know** writes nothing: those orders save with no courier and are in the warning, and the image
  is asked about again in the next batch. **Skip all** answers *I don't know* for the rest of this batch.
  Esc skips that one image. The prompt never blocks the work.
- An instant-service label's **tag** that names no courier is asked the same way, *Which courier serves
  instant labels tagged `GRB`?*, without *Not a courier*; the answer goes to that courier's `instant_tags`
  ([D-LABEL-21](../decisions/label.md)). An instant label's header images are never asked about.

## The shop prompt

An order's account is its shop's ([accounts](../app/accounts.md#the-account-of-an-order)). After the logo
prompt, before the Plan screen, one question has a row for each shop name no account has, each with one list
([D-APP-37](../decisions/accounts.md)):

```
┌──────────────────────────────────────────────────────────────────────────────┐
│  Which account are these orders for?                                         │
│  A shop is remembered with its account. Skip saves these orders under        │
│  No account.                                                                 │
│  ──────────────────────────────────────────────────────────────────────────  │
│  Toko Gamma                                  12 orders   [New account     ▾] │
│                                                          [Toko Gamma       ] │
│                                                     [Back] [Skip] [Continue] │
└──────────────────────────────────────────────────────────────────────────────┘
```

- **The list** of every row: the accounts, the new accounts other rows of the question name (*New: Toko
  Gamma*), and **New account**, which shows a box for the new account's name under the list.
- **A shop**: one row per distinct name read ([reading](../labels/reading.md#the-sender)), shown as read
  (not editable), with its orders. **New account** starts on the shop's name. **Continue** writes every shop
  into `config.toml` with its account, so it is never asked again; a shop another copy of the app listed
  meanwhile keeps that account.
- **Where a row starts**: with no account yet, a shop on **New account** with its name.
- **Continue** is off until every row has an account and every new account a name; a name refused
  ([accounts › Names](../app/accounts.md#names)) is said above the buttons. **Skip** goes on to the plan
  and writes nothing: the rows' orders are under **No account**, their shop saved as read, and asked about
  again at the next read ([D-APP-58](../decisions/accounts.md)). **Back** (and `Esc`) returns to the file
  list and writes nothing, where a file can be taken off.
- The plan is then counted with every order's account; a label with no sender is not asked about and its
  order is under **No account**.
