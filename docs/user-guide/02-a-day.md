# A day's batches

A batch is one round of the day: you download the labels in the seller centre, prepare them in the
app, then print.

## The window

The title bar has the panel button at the left, the program and its version (**Packing v0.9.0-alpha.2**), and at
the right **Search** ([finding a saved order](05-search.md)), **Stats**
([how much was packed](05-search.md#how-much-was-packed-over-several-dates-stats)), **Reminders**
([orders to look out for](06-reminders.md)) and **More**: **Shops** ([Shops](03-changes.md#shops)),
**Sort rules**, **Parse rules** and **Settings**. `Esc` closes each of them.

The **panel** at the left lists the dates of the data folder, for every account together:

- The dates, newest first, by month, each with its number of saved orders of every account. Today is always
  there, marked *today*. Click a date to open it — for a
  download just after midnight that belongs to the evening before. A batch being prepared asks first.
- **⋯** on a date opens a small menu: **Open folder** shows its folder in Explorer. `Esc` or a click
  elsewhere closes the menu. A date marked **⚠ damaged** opens for viewing only.
- A date whose PDFs were all deleted is muted, with a mark before it ([Cleaning up old
  dates](04-messages-and-settings.md#cleaning-up-old-dates)).
- The panel button in the title bar (or `Ctrl+B`) hides and shows the panel.

## A normal batch, step by step

### The Day screen

The **Day** screen shows what has been saved on the open date and is the way to the next batch.

- The title is the open date, "Wed, 7 Oct 2026" (with *today* when it is), and its counts beside it:
  "2 batches", "729 labels".
- **+ New batch** starts a new batch, saved into the open date. On another date than today it is grey and
  warns first: "Are you sure? Wed, 7 Oct 2026 is not today." Click **Add** only when the batch belongs to that
  date. In every question with a warning icon, Enter means **Cancel**.
- **Day summary** shows the summary of the whole date in the app, no PDF written: each batch as its card
  shows it; the labels per courier (the count to hand over at each pickup); each batch's label files with
  the shops of their orders, their orders and their pages; the pick list of the whole day; last, every order content of the day with its labels, the
  most first. The platform may put two orders of one buyer on one label: *129 orders · 1 combined* is 129 orders on 128 labels. When the date holds more than one account, the list beside the title shows **All
  accounts** or one account's orders alone. The picks show each item's name and its variant apart, one
  row a variant; **Items** at their head shows one row an item with its units over every variant, and
  a click on an item's name opens its variants under it (**Variants** goes back). Click a column head of
  the picks or the order contents to sort by it (units or item; number, items or labels); click it again
  for the other way. **Save to PDF** asks
  where to save and saves the summary there, sorted as shown; nothing goes into the data folder. **Back**
  returns to the day. A PDF still open in a PDF viewer may have to be closed before it is saved over.
- Each batch is a card: "Batch 2", "saved 09:12 · 2 input PDFs · 129 labels · 2 accounts" (how many accounts
  the batch's orders are of), one line per group PDF (`2-A`, its name,
  "88 labels", "3 contents") with **Print** and **Open**; its **▸** lists the group's order contents in
  printing order ("Sepatu Standar ×1 · 80 labels"). **Summary** which shows the batch's summary in
  the app the same way: its facts, each group with its order contents, the picks. There **Save to PDF**
  saves the batch's summary, or with one account chosen the summary of that account's orders, where you
  choose.
- The tick beside **Open** notes that you have printed that group PDF. It is only a note — nothing is
  blocked — and it is saved the moment you click it. A batch you amend starts with its ticks cleared.
- **Open** shows the PDF inside the app, with its zoom, pages and search. **Open with default app** at its
  top opens the same file in the PC's PDF viewer; the ✕ or Escape closes it.
- **Open folder** opens the date's folder in Explorer.
- On the newest batch only: **Amend** and **Revert** ([Changes](03-changes.md)).
- A yellow card says when `orders.csv` was changed outside the program ([Checking a date's
  data](03-changes.md#checking-a-dates-data)).
- A date with nothing saved shows "Nothing saved on this date yet."

### New batch

![New batch with two files](images/02-new-batch.png)

1. Click **+ New batch**. The date the batch is saved into stands at the top of every screen of the batch,
   with *today*, or *2 days ago* with a warning icon in amber.
2. Add the label files: **Add files** and choose the *Shipping label + Packing slip* PDFs of this
   download, or drop them onto the window. Add the files of every shop at once: the account of each order
   is found from the shop name printed on its label.
   - Each file shows its page count and time. A file that cannot be read is marked red as soon as it is
     added: *Not a PDF*, *Password protected*, *Damaged PDF*, *Same file as file 1* or *Used in batch 2*.
     Click the mark to see what to do. **Read labels** stays grey until those files are taken off.
   - **×** takes a file off the list.
3. Click **Read labels**. "Reading labels: page 143 of 257 (file 1 of 2)" and a progress bar stand under
   the list; **Cancel** stops and writes nothing. The read never stops to ask.
4. With nothing found, the Sort screen opens. Otherwise the batch stays on the file list until you press
   **Continue**, or **Ignore and continue** while a problem is left.
   Each file shows *OK*, or the marks of what was found in it: **P1**, **P2** … for problems (red),
   **W1**, **W2** … for warnings (amber). Click a mark to go to its line. Under the list:
   - **Problems**, a line each, such as *P1 16 labels with an unknown courier*, with **Fix** and the files
     it is about. **Fix** asks that line's questions one at a time, the label page beside them (below).
     What you answer is used at once, but the list stays until you click **Read labels** again; the line
     says *13 fixed*. **Read labels** reads the files with problems first and shows them as
     soon as they are read.
   - **Warnings**, such as *W1 4 labels with no packing list*: nothing to fix, just to know when packing.
     *2 orders repeated: the copies in file 3 left out* names the files that share them.
   - Click a line to see its orders and pages. Point at a line to light its files, or at a file to light
     its lines.
   - Taking a file off or adding one takes nothing away: what the file solved is struck through (grey),
     a file added says *Not read*, and you click **Read labels** to go on.
   - **Ignore and continue** goes on with the problems left as read: a page left out, an order with no
     courier or tracking ID, a shop under **No account**. The Sort screen lists them as *Problems ignored*.

### The logo prompt

A courier is named from two clues, and only when they agree: the **logo** on the label and the form of
its **tracking ID**. A logo the app has not seen is a problem, *labels with an unknown logo*; its **Fix**
asks about each such logo once: **Which courier uses this logo?**, the logo as printed and "4 pages · 4
orders", then a button per label profile (one label layout of a courier: the courier's name, or *SPX ·
Hemat* when the courier has more than one), **Not a courier**, **I don't know** and **Close**.

- **A profile's button** names those orders with its courier and is remembered in that profile in
  `parser.toml`, in the data folder.
- **New courier** is for a courier not in the list: type its name; *Courier ID* follows it (`j-t-express`
  for J&T Express) and can be typed over: saved orders and sort rules name the courier by it, and it never
  changes once added. The *Pattern* box is filled from the label (`TG\d{10}` is TG and ten digits), so
  put it right if the line under it says it does not match. It comes with a label profile named *Default*. Couriers and profiles can also be added and changed on
  **More** › **Parse rules** in the title bar.
- **Not a courier** is for a buying channel's strip (`TikTok Shop`, `Shopee`, …); it is remembered too.
  The known strips are already in the file. An instant (same-day) label is read by its pickup code
  after `Kode Pengambilan`: Gojek when it prints `GKS`, otherwise the courier Instant. Its strip is never
  asked about.
- **I don't know** writes nothing: the orders save without a courier and the logo is asked about again
  next batch. **Close** (or **Esc**) ends the fix; the logos left stay a problem.

### Questions about the labels

The **Fix** of a row about what a label does not print asks one question at a time, with the label page
beside it and "2 of 5" saying where you are:

- **What is the Order ID of this page?** No Order ID was read. Type it and **Use** (this batch only), or **Add
  pattern** to teach the app this kind of Order ID for every batch.
- **What is the tracking ID of order …?** Type it and **Use**, or **Change pattern** of its courier, or
  **New courier** when it has none.
- **Which courier are these labels for?** The logo and the tracking ID disagree, or say nothing: pick the
  courier (this batch only), or **New courier**.

While a label profile is switched off, the logo, tracking ID and courier questions also have **Try
disabled profiles**: each profile that is off is tried on the label. One that matches shows with **Use** (this batch
only), **Enable** (switch it on and read again) and **Back** to answer by hand.

**Skip** shows the next question; **Close** (or **Esc**) ends the fix. A question left unanswered stays a
problem until **Ignore and continue**, which leaves it as read: the page is left out, the order keeps no
tracking ID or courier. Pages left out are listed on the Day card under **3 pages left out ▸**, to print by
hand from the input PDF.

### The shop prompt

![The shop prompt](images/10-shop-prompt.png)

An order belongs to the account that lists its shop: the sender's name on its label, or the sender's phone
where a label prints it whole and no name. A shop no account lists is a problem, *orders from a shop with no
account*; its **Fix**, **Which account are these orders for?**, has a row for each such shop, and the label
page of the row last entered at its left.

- A **shop** row shows the shop in a box, as it was read, and its orders. A shop read wrong is typed over, as
  the label prints it; *Read as …* stays under the box. A text the labels do not print is refused when saved
  (*"Toko Tiada" is not printed on these labels*), and a phone only counts for labels that print no name. Its list holds the accounts, a new account another row names (*New: Toko Gamma*), and **New
  account**, which opens a box for the name, starting on the shop. The shop is remembered with its account in
  `config.toml` and never asked about again.
- A label that prints no shop at all, neither a name nor a phone, is not asked about: its order is saved
  under **No account**.
- With no account yet, every shop starts on **New account** named after the shop: **Save** makes them.
- **Save** is off until every row has an account. **Close** (or `Esc`) remembers nothing; ignored, those
  orders are saved under **No account**.

### Repeated orders

![Repeated orders on the file list](images/03-repeats.png)

An order can be in the files more than once: a download printed again from the seller centre, or an
order printed again after its shipping changed.

- **The same orders in two files** (one may be a download printed again): the warning *2 files hold the
  same orders* names them, and only the first file's copies are kept. Take one off and read again if one
  was a mistake.
- **Copies that print the same** are kept once, the first; the warning "2 repeated copies left out ▸"
  opens a table of every copy left out: each order, the copy left out and the copy kept, by file and page,
  as the Sort screen and the Day card do. An order whose copies differ is there too, its first copy kept
  until it is picked. Point at a cut file name to read it whole.
- **Copies that differ**, an order printed again with something else, are a problem, *orders whose
  copies differ*; its **Fix** lists each copy: its file and page, courier and tracking ID. Check the order
  in the seller centre and pick the copy to save, or **Leave out, save it later**. Ignored, the first copy
  is kept. An order left out is not saved: once checked, read the file with its right copy as a
  later batch; its other orders are already saved, so only that order goes in.
- **An order saved earlier today**: printed the same, it is left out and counted under its file
  (*12 orders saved in batch 1, left out*). Printed otherwise, its copies differ: in the **Fix**, **Keep
  batch 1's copy** leaves it out, or pick the new copy to save it again in this batch.
- **Check**, last under the list, looks for the batch's orders on the 7 dates before: one line counts them,
  "30 orders also saved on the 7 dates before ▸ ⚠ 18 with the same label on every date · 12 differ on some
  date", and a
  press on it opens a table, an order a row with the dates that saved it and its label: *Same*, or what
  differs and on which date. The ones with the same label on every date, marked ⚠, come first: those are the ones that
  could ship twice. When every order was saved on the same dates, the line says them once. It only warns; the Sort screen shows the same line last, under its groups. Tick **Check the 7 dates
  before** beside **Read labels** to have the read check them itself. The Day screen's **Check**, under its
  cards, looks for all of the date's orders the same way.
- **Back** on the Sort screen returns here with the picks kept.

### Sort

![The Sort screen](images/04-plan.png)

Which orders go into which group PDF. It opens with the sort rule applied in order; on a normal day you
check the counts and press **Save batch**.

- The header: "Batch 3 · Sort rule: default · 257 pages · 256 labels", and "· 12 already saved on this date,
  left out" when an earlier batch of the date saved some more of the orders read. The
  **Sort rule** is the rule you used last; another one from the list builds the plan again (a tick made
  here goes). Only the enabled rules are listed. **Edit** beside it opens that rule on **Sort rules**,
  where its groups, filters and label order are changed; saving there rebuilds this plan at once.
- Under it, the shops of the batch: "3 shops: Toko Alfa · Toko Beta · Toko Gamma". A shop missing means
  its download is not in the batch: **Back**, add it and read again. **4 input PDFs ▸** lists each input
  PDF with its shops, pages and labels.
- **Rows** are the groups of the sort rule, in order; each takes its orders from what the rows above
  left. **Use** unticked skips a group for this batch only: its orders fall to the rows below. **▸** shows a
  group's order contents in printing order: "Sepatu Standar ×1 · 96 labels".
- **File name** is the group PDF's, such as `3-A Sepatu x130.pdf`.
- A group unticked makes the plan *Custom - Batch 3*:
  it is saved with its groups under that name, the sort rules stay as they are, and the next batch
  starts again from the rule you used last.
- Under the groups: *Problems ignored* (what the read could not fix and you went on with) and *Warnings*,
  each row opening its table, then the dates before.
- When the sort rule has only the group with no filter: **All orders go into one PDF**.
- **Back** returns to the file list with the files still there; only **Cancel** there throws the batch
  away, after a question.

Next: [Saving, printing and several batches](02b-saving.md).
