# A day's batches

A batch is one round of the day: you download the labels in the seller centre, prepare them in the
app, then print.

## The window

The title bar has the panel button at the left, the program and its version (**Packing v0.9.0-alpha.2**), and at
the right **Search** ([finding a saved order](05-search.md)), **Accounts** ([Accounts](03-changes.md#accounts)),
**Sort rules** and **Settings**. `Esc` closes each of them.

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
  "2 batches", "729 orders", "5 group PDFs".
- **+ New batch** starts a new batch, saved into the open date. On another date than today it is grey and
  asks first: "Add a batch to Wed, 7 Oct 2026? It is not today: today is Mon, 23 Nov 2026." Click
  **Add** only when the batch belongs to that date.
- **Day summary** shows the summary of the whole date in the app, no PDF written: each batch as its card
  shows it; the orders per courier (the count to hand over at each pickup); each batch's label files with
  the shops of their orders and their pages; the pick list of the whole day; last, every order content of the day with its orders, the
  most orders first. When the date holds more than one account, the list beside the title shows **All
  accounts** or one account's orders alone. The picks show each item's name and its variation apart, one
  row a variation; **Items** at their head shows one row an item with its units over every variation, and
  a click on an item's name opens its variations under it (**Variants** goes back). Click a column head of
  the picks or the order contents to sort by it (units or item; number, items or orders); click it again
  for the other way. **Save to PDF** asks
  where to save and saves the summary there, sorted as shown; nothing goes into the data folder. **Back**
  returns to the day. A PDF still open in a PDF viewer may have to be closed before it is saved over.
- Each batch is a card: "Batch 2", "saved 09:12 · 2 files · 129 orders · 2 accounts" (how many accounts
  the batch's orders are of), one line per group PDF (`2-A`, its name,
  "88 orders", "3 contents") with **Print** and **Open**; its **▸** lists the group's order contents in
  printing order ("Sepatu Standar ×1 · 80 orders"). **Summary** which shows the batch's summary in
  the app the same way: its facts, each group with its order contents, the picks. There **Save to PDF**
  saves the batch's summary, or with one account chosen the summary of that account's orders, where you
  choose.
- **Reprints**, under the batches, lists each reprint made on the date: `R1`, when it was made, its
  orders, **Print**, **Open**, and **Orders ▸** for the orders in it. An order whose batch was undone since
  shows its Order ID and *no longer saved*.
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
   with *today*, or *not today* in amber.
2. Add the label files: **Add files** and choose the *Shipping label + Packing slip* PDFs of this
   download, or drop them onto the window. Add the files of every shop at once: the account of each order
   is found from the shop name printed on its label.
   - Each file shows its page count and time. A file that cannot be read is marked red as soon as it is
     added: *Not a PDF*, *Password protected*, *Damaged PDF*, *Same file as file 1* or *Used in batch 2*.
     Click the mark to see what to do. **Read labels** stays grey until those files are taken off.
   - **×** takes a file off the list.
3. Click **Read labels**. "Reading labels: page 143 of 257 (file 1 of 2)" and a progress bar stand under
   the list; **Cancel** stops and writes nothing. A page that cannot be read never stops the batch: the
   app asks about it, or leaves it out and says so.
4. When nothing needs a look, the Sort screen opens. Otherwise the batch stays on the file list with a
   **Warnings** card: one line per kind (*Cannot read 2 pages*, *1 order has no packing list*). **Details**
   opens a table of each file's pages and orders and what is wrong with each. Files with something found
   move to the bottom, keeping their numbers. **Continue** goes on.

### The logo prompt

A courier is named from two clues, and only when they agree: the **logo** on the label and the form of
its **tracking ID**. A logo the app has not seen is asked about once, before the plan:
**Which courier is this logo?**, the logo as printed and "4 pages · 4 orders", then a button per
label profile (one label layout of a courier: the courier's name, or *SPX · Hemat* when the courier has
more than one), **Not a courier**, **I don't know** and **Skip all**.

- **A profile's button** names those orders with its courier and is remembered in that profile in
  `parser.toml`, in the data folder.
- **New courier** is for a courier not in the list: type its name; *Courier ID* follows it (`j-t-express`
  for J&T Express) and can be typed over: saved orders and sort rules name the courier by it, and it never
  changes once added. The *Tracking ID* box is filled from the label (`TG\d{10}` is TG and ten digits), so
  put it right if the line under it says it does not fit. It comes with a label profile named *Default*. Couriers and profiles can also be added and changed on
  **Parse rules** in the title bar.
- **Not a courier** is for a buying channel's strip (`TikTok Shop`, `Shopee`, …); it is remembered too.
  The known strips are already in the file. An instant (same-day) label is read by its pickup code
  after `Kode Pengambilan`: Gojek when it prints `GKS`, otherwise the courier Instant. Its strip is never
  asked about.
- **I don't know** (or **Esc**) writes nothing: the orders save without a courier and the logo is asked
  about again next batch. **Skip all** does that for the rest of the batch.

### Questions about the labels

After the logos, the app asks about what a label does not print, one question at a time, with the label
page beside it:

- **Which order is this page?** No Order ID was read. Type it and **Use** (this batch only), or **Add
  form** to teach the app this kind of Order ID for every read.
- **What is the tracking ID of order …?** Type it and **Use**, or **Change form** of its courier, or
  **New courier** when it has none.
- **Which courier are these orders?** The logo and the tracking ID disagree, or say nothing: pick the
  courier (this batch only), or **New courier**.

While a label profile is switched off, the logo, tracking ID and courier questions also have **Try
disabled**: each profile that is off is tried on the label. One that fits shows with **Use** (this batch
only), **Enable** (switch it on and read again) and **Back** to answer by hand.

**Skip** (or **Esc**) leaves it as read: the page is left out, the order keeps no tracking ID or courier.
**Skip all** skips the rest of that kind. **Abort** drops the read; the files stay listed. Pages left out
are listed on the Day card under **3 pages left out ▸**, to print by hand from the input PDF.

### The shop prompt

![The shop prompt](images/10-shop-prompt.png)

An order belongs to the account that lists the shop name on its label. After the questions and before
the plan, **Which account are these orders for?** has a row for each shop name no account lists, and a row
for each file whose labels show no shop name.

- A **shop** row shows the shop name as printed and its orders. Its list holds the accounts, a new account
  another row names (*New: Toko Gamma*), and **New account**, which opens a box for the name, starting on
  the shop name. The shop is remembered with its account in `config.toml` and never asked about again.
- With no account yet, every shop starts on **New account** named after the shop: **Continue** makes them.
- **Continue** is off until every row has an account. **Skip** (or `Esc`) goes on and remembers nothing:
  those orders are saved under **No account**. **Abort** drops the read and returns to the file list.

### Repeated orders

![Repeated orders on the file list](images/03-repeats.png)

An order can be in the files more than once: a download printed again from the seller centre, or an
order printed again after its shipping changed. After **Read labels** the batch then stays on the file
list until it is settled.

- **The same orders in two files** (one may be a reprint): both files are marked *Same orders as file 2*,
  and only the first file's copies are kept. Take one off and read again if one was a mistake.
- **Copies that print the same** are kept once, the first; "2 copies left out ▸", under the changed
  orders, opens a table of them: each order, the copy left out and the copy kept, by file and page, as the
  Sort screen and the Day card do. Point at a cut file name to read it whole.
  Each file with a repeat says how many of its orders are also in which file.
- **Changed orders** lists each copy of an order printed again with something else: its file and page,
  courier and tracking ID. Check the order in the seller centre and pick the copy to save, or **Leave out,
  save it later**. An order left out is not saved: once checked, read the file with its right copy as a
  later batch; its other orders are already saved, so only that order goes in.
- **An order saved earlier today**: printed the same, it is left out and counted on the Warnings card
  (*12 orders already saved in batch 1, left out*). Printed otherwise, it waits in **Changed orders** as *Saved in batch 1*: **Keep batch 1's**
  leaves it out, or pick the new copy to save it again in this batch.
- **Check**, last under the list, looks for the batch's orders on the 7 dates before: one line counts them,
  "30 orders saved on the 7 dates before ▸ ⚠ 18 the same on every date · 12 differ on some date", and a
  press on it opens a table, an order a row with the dates that saved it and its label: *Same*, or what
  differs and on which date. The ones the same on every date, marked ⚠, come first: those are the ones that
  could ship twice. When every order was saved on the same dates, the line says them once. It only warns; the Sort screen shows the same line last, under its groups. Tick **Check the 7 dates
  before** beside **Read labels** to have the read check them itself. The Day screen's **Check**, under its
  cards, looks for all of the date's orders the same way.
- Every read stays on the file list. **Continue**, which stays in view at the window's foot, goes on once
  each changed order has its pick. **Back** on the Sort screen returns here with the picks kept.

### Sort

![The Sort screen](images/04-plan.png)

Which orders go into which group PDF. It opens with the sort rule applied in order; on a normal day you
check the counts and press **Save batch**.

- The header: "Batch 3 · Sort rule: default · 2 files · 257 pages · 256 orders", and "· 12 already saved
  today" when an earlier batch of the date saved some of them. The
  **Sort rule** is the rule you used last; another one from the list builds the plan again (changes made
  here go). Only the rules that are on are listed. When copies were left out: "14 copies left out ▸", under
  the groups, opens their table; **Change** returns to the file list.
- Under it, the shops and their orders: "3 shops: Toko Alfa 150 · Toko Beta 56 · Toko Gamma 50". A shop
  missing means its download is not in the batch: **Back**, add it and read again. **4 input PDFs ▸** lists
  each input PDF with its shops, pages and orders.
- **Rows** are the groups of the sort rule, in order; each takes its orders from what the rows above
  left. **Use** unticked skips a group for this batch only. **↑ ↓** move a group for this batch.
- **Label order** over the rows sorts the labels inside each group PDF; it starts as the sort rule's (see
  [Sort rules](03-changes.md#sort-rules)) and reads in one line, such as *Read order*. **Change** opens
  it for this batch, **Done** closes it. **▸** shows a group's own label order, **Own label order** to give
  it one for this batch, and its order contents in printing order: "Sepatu Standar ×1 · 96 orders".
- **File name** is suggested as `3-A Sepatu x130`; you can change it. Two group PDFs of a batch cannot
  share a name.
- **Add Group** adds a one-off group. A tick, a move, **Add Group** or a label order other than the
  rule's makes the plan *Custom - Batch 3*:
  it is saved with its groups under that name, the sort rules stay as they are, and the next batch
  starts again from the rule you used last. **Edit sort rule** opens the
  [Sort rules](03-changes.md#sort-rules) screen on this batch's rule; a save there rebuilds the plan.
- When the sort rule has no groups yet: **No groups yet: all orders go into one PDF**.
- **Back** returns to the file list with the files still there; only **Cancel** there throws the batch
  away.

Next: [Saving, printing and several batches](02b-saving.md).
