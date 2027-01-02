# Find a saved order and print it again (Search)

![Search with a card's details open](images/06-search.png)

**Search** opens over the screen; **Close** returns. Searching changes nothing.

- Build the filter with the same conditions as the sort rules, without their *Item conditions*. The first boxes are *Order ID contains* and
  *Tracking ID contains*, so a part of either ID is enough, e.g. *Tracking ID contains 00000012*; a box
  left empty does not narrow the search.
  The Order ID box has the cursor when Search opens, and **Enter** searches: scan an Order ID barcode and
  its order is found at once. For a tracking ID, click the *Tracking ID* box first.
  Search opens again with the boxes as they were left, until the program is closed; **Reset** empties them
  and sets the dates back to the last 7 days.
- **Dates**: **Last 7 days** (the default), **Viewed day** (the date the Day screen shows; not listed when
  that is today), **Today**, **Yesterday**, **Last 30 days**, **Custom range** (pick the first and last
  date) or **All dates**, of every account, then **Search**: "3 labels in 2 batches" and one card per order.
- The orders come 100 at a time: scroll down near the end for the next 100. While dates are still to be
  read the count says *200 labels found so far*, and the full count comes once every date is read. A long search
  shows how far it is under the box (*Searching: 12 of 31 dates*) with a bar; **Cancel**, in **Search**'s
  place, stops it and keeps the cards shown. Changing a box or the dates stops it too.
- Each card's first row is under the heads **Order**, **Tracking**, **Saved** and **Label**: the shop (the
  account's name when the label printed none) and the Order ID; the courier and the tracking ID; the date
  and time the batch was saved; the batch and the group's code, and, in a wide enough window, the group's
  name and the **page** the label is on in the group PDF (to find the printed label in its stack).
  **Open** shows that group PDF inside the app at the order's label; closing it returns to the cards.
  Under it the items, one line each: the quantity, the name, the variant and the Seller SKU; the slip's
  Qty Total under them when there are several lines.
- The cards come oldest first; a click on **Saved** searches again newest first, and another click back.
- A click on a card (or on the arrow under its items) opens the rest; another click closes it. The rest:
  the receiver's address, the ship-by date, the parcel's weight, the label file it was read from with its
  page and hash (*SHA256: …*), and, when the window had no room for them in the first row, the group's
  name and page. The account shows there only when the card does not show it
  already.
- **Account** and **Shop**: *Account equals* picks one account from the list and narrows the search to its
  orders; *No account*, the last in the list, finds the orders whose shop is in no account; *Shop* does the same for a shop name. Without them every account is searched.
- **Address**: the receiver's province, city and district as the label prints them, e.g. *Address contains
  kota contoh*. The street is not read from the labels, so it cannot be searched.
- **Courier**: *equals* picks one courier from the list; *contains* or *starts with* takes typed text, so
  `J&T` finds J&T Express and J&T Cargo.
- **Export**, at the right of "3 labels in 2 batches", saves every order found (those not shown yet too),
  in the order shown, as a CSV file for Excel, with a bar and **Cancel** while it writes: you name the file (*Search* and today's date to begin with). Cancelled, a file that was there under that name stays as it was. Each item line of an order
  is one line of the file, with its Qty, Product Name, Variant and SKU; the order's own columns (Read Time,
  Batch, Input Hash, Input Page, Shop, Order ID, Other Order IDs, Courier, Tracking ID, Weight, Ship By, Province, City,
  District) are filled on its first line only. An order of two label pages has Input Page `4..5`. It works
  in read-only mode too.
- An order saved again in a later batch of its date, its label changed, shows twice: the older carries
  *Saved again in batch 2*.
- To print a label again, find its order, press **Open**, and press **Print** in the viewer. Nothing is
  recorded.

## How much was packed over several dates (Stats)

**Stats** in the title bar, beside **Search**, opens the totals of several dates over the screen; **Close**
returns. It changes nothing.

- Choose the dates at the top: **Last 7 days** (the default), **Last 30 days**, **This month**, **Last
  month**, **All dates** or **Custom** (pick the first and last date). The list beside them shows **All
  accounts** or one account's orders alone. The dates are read one at a time with a bar; **Cancel** keeps
  what was shown before.
- At the top: the orders, the units and the average orders per packing day (a date without orders is not
  counted), with the busiest date.
- **Orders per day** is a chart: point at a column to see its date and counts, click it to open that date.
  **Table** shows the same as rows; a date opens it. Over many months a column holds a week or a month.
- Then the accounts with their share of the orders and the couriers with their share of the labels, the units packed per item (click a
  head to sort; **Items** totals each item over its variants, as on the day summary) and the order
  contents. **Save to PDF** saves it where you choose, sorted as shown.

Back to [the guide](README.md) · the daily work: [A day](02-a-day.md).
