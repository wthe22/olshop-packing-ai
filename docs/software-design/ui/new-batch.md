# New batch

Choose the label files of this batch, then read them. The sort rule is chosen on the [Sort](sort.md#the-sort-rule) screen.

```
┌────────────────────────────────────────────────────────────────────────────────────────┐
│  Wed, 7 Oct 2026 (today)                                                               │
│  New batch 3                                                            [Cancel]       │
│  ┌ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ┐       │
│     Drop input PDFs here, or  [Add files]                                              │
│  └ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ┘       │
│  1  10-07_11-02-10_Shipping label+Packing slip_1.pdf 200 pages downloaded 11:02    [×] │
│  2  10-07_11-02-21_Shipping label+Packing slip_2.pdf  57 pages downloaded 11:02    [×] │
│  3  labels (1).pdf  Same file as file 2 ▸          57 pages downloaded 11:02       [×] │
│  1 file cannot be read. Take it off to read the labels.                                │
│  Selected: 3 files · 314 pages            [ ] Check the 7 dates before  [ Read labels ] │
└────────────────────────────────────────────────────────────────────────────────────────┘
```

- **The open date** stands over the bar as on the Day screen, with *today*, or *not today* in amber: the batch
  is saved into it ([D-UI-15](../decisions/ui.md)). The Sort screen shows it the same way.
- **Add files** opens the Windows file dialog (several files at once, in the folder used last). Dropping
  files onto the window does the same.
- Each listed file shows its page count and *downloaded* with its modify time; its SHA-256 is taken at once
  ([02 Read](../workflow/02-read.md#3-choose-the-files)). One path is listed once, and nothing is said. A
  dropped file that is no PDF is not listed: *Not a PDF, not added: notes.txt* under the list.
- **A file that cannot be read** is marked in red as soon as it is added, the mark opening what to do
  ([D-APP-59](../decisions/app.md)): *Not a PDF*, *Password protected*, *Damaged PDF*, *Same file as file 2*
  (the same bytes under another path) or *Used in batch 2* (an input of a live batch of this date; on an
  amend's selection page the batch being redone is never named so). A line under the list counts them, *1
  file cannot be read. Take it off to read the labels.*, and **Read labels** is grey, its tooltip saying
  why. **×** takes a file off the list, and with it only what was about that file
  ([D-UI-33](../decisions/ui-screens.md)).
- Files are read in the order of the list, sorted by file name (= download time and part number). **Read
  labels** needs at least one file.
- **Check the 7 dates before**, a tick beside **Read labels**, off for each new batch and each amend:
  ticked, the read also looks for the batch's orders on the 7 dates before once its questions are
  answered ([Check: the dates before](duplicates.md#check-the-dates-before),
  [D-UI-47](../decisions/ui-screens.md)), *Checking the 7 dates before* in the progress' place. A check
  that fails keeps the batch here with why.
- **After the read** its questions are asked ([The read questions](#the-read-questions)). With nothing to
  warn about, the Sort screen opens. Otherwise the batch stays here ([After the read](#after-the-read)).
- **Continue** opens the Sort screen ([Sort](sort.md)). **Cancel** leaves the batch and returns to the Day screen; **Back** on the Sort screen returns here
  with the files still listed, and **Read labels** reads them again from the start (plan changes are lost).

## The amend's file list

**Back** on an amend's Sort screen opens this page, titled *Redo batch 2*, so the batch's files can change:

- The batch's own inputs are listed first, from the date folder, in `day.toml`'s order, then what the owner added.
- **Add files** and a drop add any PDF on the PC; **×** takes a file off, and its orders stay unsaved for a
  later batch ([D-APP-19](../decisions/app-features.md)).
- **Read labels** reads the list as an amend and opens the Sort screen again. **Cancel** returns to the Day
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

**Cancel** stops reading; nothing is written. A page the app cannot read never stops the read: it is
asked about or left out ([D-APP-59](../decisions/app.md)). A mistake in `parser.toml` or `config.toml`
stops it before the first page, with a card under the list:

```
│  ┌──────────────────────────────────────────────────────────────────────────────────┐  │
│  │ parser.toml has a mistake                                              [Show]    │  │
│  │ Line 7  forms = [                                                                │  │
│  │ unclosed array. Fix this line, then read again.                                  │  │
│  └──────────────────────────────────────────────────────────────────────────────────┘  │
```

**Show** opens the folder with the file selected.

A `parser.toml` of 1.x (v0.10.0-alpha.15 and older) is read as its 2.0 form until the start migrates it
([D-APP-64](../decisions/app.md), [start](start.md#older-dates)); one whose 2.0 form fails a check stops the
read the same way, saying that `parser.toml` 1.0 could not be migrated and why.

## After the read

A read that found something stays on the file list ([D-UI-39](../decisions/ui-screens.md)). The files it
found nothing in come first, then the others, each keeping its number in the reading order. A file holding
the same orders as another is marked *Same orders as file 3*; one whose every order a batch of this date
saved, *Used in batch 1*. Under the list stands the **Warnings** card, then the repeats
([Repeated orders](duplicates.md#after-the-read)) and **Check** of the 7 dates before:

```
│  ┌ Warnings ───────────────────────────────────────────────────── Details ▸ ┐            │
│  │ • Cannot read 2 pages                                                   │            │
│  │ • Cannot read all info of 1 order                                        │            │
│  │ • 1 order has no packing list                                            │            │
│  └──────────────────────────────────────────────────────────────────────────┘            │
```

- **The lines**, one per kind with its count, in this order: pages left out, orders missing a tracking ID or
  courier, conflicting courier clues, values given by hand, no packing list, the packing list on the next
  page, a slip total that differs, repeated copies, orders saved earlier today, files with the same orders
  ([outcomes](../workflow/outcomes.md#done-reading)).
- **Details**, closed, opens a table per file, its head staying in view as it scrolls:

  ```
  Pages  Order ID             What
  labels_1.pdf  Same orders as labels_2.pdf
  1                           Not a label, left out
  3      580000000000000803   No tracking ID read
  5–6    580000000000000806   No packing list
                              No area read
  ```

  Each thing wrong is a line of its row. A page left out has no Order ID.
- **Continue** takes the place of **Read labels** while the list is the one read. The file lines
  follow their files: with a file taken off or added, a repeat stays while two of its copies are listed, the
  files numbered as the list now stands; a read that is cancelled lets the earlier read go.
- The Sort screen shows the same card ([Sort](sort.md)).

## The logo prompt

A header image the app has never seen is asked about once, before the Sort screen. Only images in the
page's top 40 pt are asked about ([D-LABEL-9](../decisions/label.md)), so the frame, the barcodes and the
QR never are. The picture is the image as printed, and the count says how many pages carry it:

```
┌────────────────────────────────────────────────────────────────────────────────────────┐
│  Which courier is this logo?                                                           │
│    [ SICEPAT EKSPRES ]                                 4 pages · 4 orders               │
│    [J&T Express] [SiCepat] [SPX · Default] [SPX · Hemat] [New courier]   [Not a courier] [I don't know] [Skip all] │
└────────────────────────────────────────────────────────────────────────────────────────┘
```

- Under them, the whole label page the image (or tag) is on, so the owner sees whose label it is
  ([D-APP-53](../decisions/date-files.md)). The [Check data](check-data.md) page asks with the same prompt.
- **A label profile's button** (the profiles of `parser.toml` that are on, each courier's together and A–Z: the courier's name
  alone when it has one profile that is on, else the courier and the profile, *SPX · Hemat*) names those
  orders with its courier at once, and the hash is added to that profile's `logos`
  ([D-LABEL-10](../decisions/label.md), [D-APP-62](../decisions/app.md), [D-APP-64](../decisions/app.md)): it
  is never asked about again.
- **New courier** puts the courier form in place of the buttons, the label page still above it
  ([D-UI-38](../decisions/ui-screens.md)):

  ```
  ┌────────────────────────────────────────────────────────────────────────────────────────┐
  │  Which courier is this logo?                                                           │
  │    [ JNE ]                                              1 page · 1 order               │
  │    Name         [JNE                                  ]                                │
  │    Courier ID   [jne                                  ]                                │
  │                 How saved orders and sort rules name it. It cannot change once saved.  │
  │    Tracking ID  [TG\d{10}                             ]                                │
  │                 Fits TG0000001234 on this label                                        │
  │    [Add] [Back]                                                                        │
  └────────────────────────────────────────────────────────────────────────────────────────┘
  ```

  *Courier ID* is drafted from the name as it is typed, as on [Parse rules](parse-rules.md#the-courier-form),
  and said wrong while another courier has it ([D-UI-48](../decisions/ui-screens.md)).
  *Tracking ID* is a regex the whole tracking ID fits, drafted from the token of the page most like a
  tracking ID (the one printed most often with eight digits or more in a row, not the order ID): its
  letters as they are, each run of digits `\d{n}` (`TG0000001234` → `TG\d{10}`). The owner puts it right
  when it is wrong; the line under it says *Fits TG0000001234 on this label*, *Does not fit …* or *Not a
  regex*. **Add** is off until the three are right; it writes the courier and a label profile named *Default*
  into `parser.toml` ([parser](../rules-file/parser.md)), then names the image with that profile. A refused name
  or form is said under the boxes and nothing is written. **Back** (and Esc) returns to the buttons.
- **Not a courier** answers for a buying channel's strip (`tokopedia | TikTok`, `TikTok Shop`, `Shopee`, …):
  the hash goes to `not_courier.logos` and the image is never asked about again.
- **I don't know** writes nothing: those orders save with no courier and are in the warning, and the image
  is asked about again in the next batch. **Skip all** answers *I don't know* for the rest of this batch.
  Esc skips that one image. The prompt never blocks the work.
- An instant-service label's header images are never asked about: they are channel strips. A real courier
  logo on an instant label that names another courier gives the courier question
  ([D-APP-60](../decisions/app.md)). There is no question about a tag.
- **Try disabled**, only while a label profile is off: see [Try disabled](#try-disabled). On New batch
  only; Check data's prompt has none.

## The read questions

After the logo prompt, before the shop prompt, the read asks about what its labels do not print
([D-APP-59](../decisions/app.md)), one question at a time: each label page with no Order ID, then each order
with no tracking ID, then each group of orders whose courier the clues do not name. The label page stands
on the left, the answers on the right:

```
┌────────────────────────────────────────────────────────────────────────────────────────┐
│  Which order is this page?                                                             │
│  ┌────────────┐   labels_1.pdf · page 3                                                │
│  │  (the      │   No Order ID was read on this page.                                   │
│  │   label    │   Order ID  [ZZ0000000803                      ]                       │
│  │   page)    │   For this batch only. A new read asks again.                          │
│  │            │   [Use] [Add form]                                                     │
│  └────────────┘   ─────────────────────────────────────────────────────────────────    │
│                   [Skip] [Skip all]                                        [Abort]     │
└────────────────────────────────────────────────────────────────────────────────────────┘
```

- **The box** starts on the token of the page most like the ID, as **New courier** drafts it. **Use** gives
  the value typed to this batch only; it is kept with the batch, so **Read labels again** reads it, and a new
  read or an amend asks again. A value refused (empty, or other than letters, digits and `-`) is said
  under the box.
- **Add form** (Order ID) opens a box for a regex every Order ID of this style fits, drafted from the page's
  token and with the same *Fits …* line as the courier form; **Save** adds it to `[order_id] forms` in
  `parser.toml` ([parser](../rules-file/parser.md)) and reads the draft again, so every such page finds its
  Order ID. **Change form** (tracking ID, of an order whose courier is known) opens that courier's form
  the same way; *The form is saved with J&T Express.* **New courier** (tracking ID, no courier) opens the
  courier form. **Back** and Esc return to the box.
- *Which courier are these 3 orders?* says what the clues say (*The logo says J&T Express, the tracking ID
  fits SiCepat.*) and has a button per courier, those a clue names in bold, and **New courier**, whose
  *Tracking ID* may stay empty when the page shows none: the courier then comes with no label profile. A
  courier picked is for these orders in this batch only.
- **Skip** (and Esc) passes over the question: the page is left out, the order keeps no tracking ID or
  courier, and the warning counts it. **Skip all** passes over the rest of this kind. **Abort** discards the
  read and returns to the file list, the files still listed.
- **Try disabled**, on the courier and tracking-ID questions while a label profile is off: see below. The
  Order ID question has none.

## Try disabled

While a label profile is off, the logo prompt, the courier question and the tracking-ID question have
**Try disabled** after their answers, on the courier question on a line of its own with **New courier**
(*Match this label with the disabled label profiles* on hover)
([D-APP-65](../decisions/app.md)). It tries each profile that is off alone, as if it were on, on the label
of each order the question asks about that has no courier or no tracking ID (for the logo prompt, those
whose label carries the image); a profile fits an order when it names that order's courier as a profile
that is on would: logo and tracking ID agreeing, else its keywords. None fitting says *No disabled profile
fits this label.* under the answers, which stay, and greys **Try disabled** with that line on hover. Those
that fit take the answers' place, the line about the buttons on top, a row each, set apart by a rule:

```
│  Use: for this batch only. Enable: this batch and every read from now on.   │
│  SPX · Unsure fits these 2 orders.                                          │
│  [Use] [Enable] [Back]                                                      │
```

With several, **Back** stands under the last row.

- *fits this label.* for one order, with *It reads the tracking ID SPXID000000001.* when it reads one the
  order lacks; *fits 3 of 4 orders.* when it names only some.
- **Use** gives those orders the courier and the tracking IDs it reads, for this batch only, as a value
  typed is: kept with the batch, asked again by a new read. On the logo prompt the image is passed over, as
  **I don't know** does: the next batch asks about it again.
- **Enable** switches the profile on in `parser.toml` and reads the batch again with it; every read after
  names those labels.
- **Back** returns to the question's own answers, to type or pick by hand.

## The shop prompt

An order's account is its shop's ([accounts](../app/accounts.md#the-account-of-an-order)). After the read
questions, before the Sort screen, one question has a row for each shop name no account has, each with one list
([D-APP-37](../decisions/accounts.md)):

```
┌──────────────────────────────────────────────────────────────────────────────┐
│  Which account are these orders for?                                         │
│  A shop is remembered with its account. Skip saves these orders under        │
│  No account.                                                                 │
│  ──────────────────────────────────────────────────────────────────────────  │
│  Toko Gamma                                  12 orders   [New account     ▾] │
│                                                          [Toko Gamma       ] │
│  [Abort]                                                   [Skip] [Continue] │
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
  ([accounts › Names](../app/accounts.md#names)) is said above the buttons. **Skip** (and `Esc`) goes on and
  writes nothing: the rows' orders are under **No account**, their shop saved as read, and asked about again
  at the next read ([D-APP-58](../decisions/accounts.md)). **Abort** discards the read and returns to the file
  list, where a file can be taken off.
- The plan is then counted with every order's account; a label with no sender is not asked about and its
  order is under **No account**.
