# Search

Finds saved orders of every account and prints their labels again. **Search** in the title bar opens it over
the current screen; **Close** returns to it. Searching changes nothing; **Reprint** writes one file
([reprint](../app/reprint.md)).

```
┌ Search ───────────────────────────────────────────────────────────────────────────────────────────────────────────── [×] ┐
│ ┌──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────┐ │
│ │ [All of these ▾]  [ ] not                                                         │ Dates [Last 7 days          ▾]   │ │
│ │ [Order ID ▾]    [contains ▾] [                            ] [ ] not [×]           │ [21/10/2026] to [27/10/2026]     │ │
│ │ [Tracking ID ▾] [contains ▾] [00000012                    ] [ ] not [×]           │ [Reset] [       Search       ]   │ │
│ │ [+ condition] [+ group]                                                           │                                  │ │
│ └──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────┘ │
│ 3 orders in 2 batches                                                                                         [Export]   │
│   [–] Order                         Tracking                        Saved ↑            Label                             │
│ ┌──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────┐ │
│ │ [✓] Toko Alfa 580000000000000042  (J&T Express) JY0000001234      Wed, 7 Oct 09:12   Batch 2 (2-B)  Reprinted [Open] │ │
│ │     ──────────────────────────────────────────────────────────────────────────────────────────────────────────────── │ │
│ │     ×2  Sepatu Standar Samping Motor | Pelindung Rantai     Hitam, Beat Fi     SST-BEAT-01                           │ │
│ │         Honda Beat Scoopy Vario                                                                                      │ │
│ │     ×1  Spion Beat | Kaca Spion Motor Honda Beat            honda              SPI-01                                │ │
│ │     ──                                                                                                               │ │
│ │     3   TOTAL                                                                                                        │ │
│ │     ────────────────────────────────────────────────────────────────────────────────────────────────────────────── ⌄ │ │
│ └──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────┘ │
│ ┌──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────┐ │
│ │ [ ] Toko Beta 580000000000000057  (SPX Express) SPXID000000000057 Wed, 7 Oct 09:12   Batch 2 (2-C)            [Open] │ │
│ │     ──────────────────────────────────────────────────────────────────────────────────────────────────────────────── │ │
│ │     ×1  Jok Kulit Vario | Custom                            Merah              JOK-01                                │ │
│ │     ────────────────────────────────────────────────────────────────────────────────────────────────────────────── ⌃ │ │
│ │     ADDRESS     JAWA BARAT, KOTA CONTOH, KECAMATAN CONTOH                                                            │ │
│ │     SHIP BY     Thu, 8 Oct 2026                                                                                      │ │
│ │     WEIGHT      490 g                                                                                                │ │
│ │     INPUT FILE  [▯ labels pagi.pdf] page 3  SHA256: e731bbe96035                                                     │ │
│ │     GROUP       (2-C) Jok dan Cover Motor  pages 102–103                                                             │ │
│ └──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────┘ │
│ ┌──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────┐ │
│ │ [✓] Toko Alfa 580000000000000061  (Unknown) no tracking ID        Tue, 6 Oct 16:40   Batch 1 (1-A)            [Open] │ │
│ │     ──────────────────────────────────────────────────────────────────────────────────────────────────────────────── │ │
│ │     ×1  Kaca Spion                                                             SPI-RTR                               │ │
│ │     ────────────────────────────────────────────────────────────────────────────────────────────────────────────── ⌄ │ │
│ └──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────┘ │
│ ──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────── │
│ 2 of 3 selected                                                                                   [Clear]  [ Reprint ]   │
└──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────┘
```

Where the results are 72 rem wide or more, the label column also holds the group's name and the page,
`Batch 2 (2-B) Sepatu page 14`, and the details have no *GROUP* line.

- **The filter** is made with the boxes of [Sort rules](sort-rules.md), in one box with the dates: the
  boxes at the left, the dates and **Search** at the right; when Search is narrower than 60 rem, the dates
  and **Search** stand in one line under the boxes, so the box stays low. The fields are those of the
  filter language ([fields](../rules-file/conditions.md#fields)). The first boxes are *Order ID contains*
  and *Tracking ID contains*, so part of either ID finds its order; a box left empty holds every order
  ([D-UI-16](../decisions/ui.md), [D-UI-36](../decisions/ui-screens.md)). *Account* and *Shop* narrow it to one
  account or one shop: *Account equals* picks an account from the list ([D-RULES-6](../decisions/rules.md)). Matching ignores case; an item field
  matches when one line matches. The Courier row works as there: *equals* picks a courier from the list,
  *contains* and *starts with* take typed text matched against the couriers' names
  ([D-RULES-4](../decisions/rules.md)). Search opens again with the boxes as the owner left them, for as
  long as the program runs; the dates start as *Last 7 days* each time. **Reset**, left of
  **Search**, empties the boxes to the first two and sets the dates back.
- **Dates**: *Viewed day* (the date the Day screen shows; left out while that date is today), *Today*,
  *Yesterday*, *Last 7 days* (the default) and *Last 30 days* (today and the dates before it), *Custom range* or
  *All days* ([D-UI-3](../decisions/ui.md)). Every account is searched unless the filter names one.
  The range's first and last date stand beside the list, so each choice shows what it covers; picking a date
  there makes the range the owner's own (*Custom range*). *All days* hides them. The back end reads the
  dates of the range one at a time ([reprint](../app/reprint.md#reading-the-dates)).
- **A page at a time** ([D-UI-24](../decisions/ui-screens.md)): the cards come 100 at a time, the next 100
  kept ready by the back end; when the list is scrolled near its end the next 100 come, and the back end
  reads on until 100 more are ready. Cards of a date show as soon as it is read, so one order found on an
  early date shows while the rest are still read.
- **While it searches**: a line and a bar under the box, *Searching: date 12 of 31*; a moving bar before the first date is told. While
  the next page is read, *Searching: date 40 of 365* stands under the cards. **Cancel** stands in
  **Search**'s place and stops it: the cards shown stay and no more come. Changing a box or the dates
  stops it too, so the rows always match what is shown; a new search stops the one before.
- **Enter** in a box searches, so a scanned Order ID finds its order at once; the first box has the
  focus when Search opens.
- **Results**: the count line, with **Export** at the right ([Export](#export)): *3 orders in 2 batches*
  once every date of the range is read; while more are to be read, the orders found so far, *200+ orders
  found*; after **Cancel**, *Search cancelled: 37 orders found*. Then the **heads** (*Order*, *Tracking*, *Saved*, *Label*,
  with **Select all** as the tick at their left) and one **card** per order under them, oldest first
  ([D-UI-16](../decisions/ui.md), R-UI-58). The card's **head** is one row on the heads' columns, each as
  wide as its longest entry: its tick; its **shop** in grey (*No account* in grey italics when the
  label printed no sender; a name longer than 16 rem ends with dots, whole in its tooltip) and its **Order ID** in bold;
  its courier's name as a pill (*Unknown* when the label named none) and the **tracking ID** (*no tracking
  ID* when the label printed none); the date and time its batch was saved (*Wed, 7 Oct 09:12*); the batch
  and the group's code as a chip (*Batch 2* `2-B`), then, where the results are 72 rem wide or more, the
  group's name (from the batch's sort rule, without the count its PDF's name carries) and the **page** the
  order is on in the group PDF (*page 14*, *pages 14–15* for a label with a second page), so the printed
  label is found in its stack; a long group name ends with dots before the page does. At the right the
  *Reprinted* mark, **Open** and the details' chevron. Under a line, the **items** as a table without heads,
  one line each, all in one size on one baseline: the quantity (*×2*, grey), the name (it wraps and takes the
  room left), the variation in grey and the **Seller SKU** as a quiet monospace chip, these two at fixed
  widths so they line up from card to card. When the order has several lines, or a Qty Total its one line
  does not add up to, the slip's **Qty Total** stands at their foot under the quantities. No line or gap
  follows the items. **Open** shows the order's group PDF in the app's PDF viewer at the order's
  first page, over Search; closing it returns to the cards ([D-UI-26](../decisions/ui-screens.md)). When the
  group PDF is not there (deleted by Cleanup, or in Explorer), it shows the order's input PDF at the
  order's first page there instead; its tooltip says so ([D-APP-55](../decisions/date-files.md)).
- **An order of a date with all PDFs deleted** ([cleanup](../app/archive.md)) has the mark in grey in place
  of its tick (its tooltip: *All PDFs deleted*) and no **Open**; **Select all** passes it over.
- **An order saved again** in a newer batch of its date, its label changed ([D-UI-37](../decisions/ui-screens.md)),
  shows both copies: the older carries the mark *Saved again in batch 2* and no tick, and is not counted
  among the orders to reprint; **Select all** passes it over. A reprint prints the newer.
- **Order**: *Saved* is a head with an arrow: a click searches again newest first (arrow down) or oldest
  first (arrow up), by the date and batch the orders were saved in; the orders of one batch keep their
  printing order. Each Search opens oldest first.
- **Details**: a click on the card (not on its tick or **Open**), or on the chevron, opens the card's details
  under its items, one line per head; a click there again
  closes them, and a click inside the open details changes nothing, so their text can be selected. The
  lines: *ADDRESS* (the receiver's province, city and district as the label prints them); *SHIP BY*;
  *WEIGHT* (`1,250 g`); *ACCOUNT* when the shop has another
  name; *INPUT FILE*, the input PDF it was read from (its file name in a box with a file icon, in
  monospace), its pages there and its short hash named by its algorithm (*SHA256: e731bbe96035*, the one its
  file name carries); and, where the card's head has no room for them, *GROUP*: the group's code, its name
  and the page. A line the label does not print is left out. How the courier was named is not shown
  (it is not stored: [D-LABEL-29](../decisions/label.md)).
- **Reprinted**: an order printed again before carries the mark *Reprinted* left of **Open** (*Reprinted 2×* for more);
  its tooltip names each reprint and its date.
- **Saved orders only**: an open draft's orders have no file yet and are not searched.
- **No match**: "No saved order matches."

## Export

**Export** saves every order the search finds, those without a card too, in the order shown, into a CSV
file the owner names in Windows' Save dialog (*Search 2026-12-01.csv*, today's date, to begin with); the
dialog's **Cancel** writes nothing ([D-UI-22](../decisions/ui-screens.md)). The back end reads the dates
again and writes each one's orders as it goes, with *Exporting: date 12 of 31* and **Cancel**, which
leaves no file. The file is UTF-8 with a byte-order mark, so Excel opens it as it
is. There is one line per item line of an order; the order's own columns are on its first line and blank on
the rest:

| Column | Value | On |
|---|---|---|
| Read Time | the date folder and the batch's last save, `2026-10-07 09:12` | first line |
| Batch | the batch's number | first line |
| Input Hash | the short hash of the input PDF it was read from, `e731bbe96035` | first line |
| Input Page | its page there: `3`, or `4..5` for an order of two pages (Excel reads `4-5` as a date and `4:5` as a time) | first line |
| Shop, Order ID, Courier (its name), Tracking ID | as on the card | first line |
| Qty, Product Name, Variant, SKU | the item line: its quantity, name, variation and Seller SKU | every line |
| Weight (g), Ship By, Province, City, District | as the label prints them | first line |

A value the label does not print is an empty cell. Afterwards *Exported to Search 2026-12-01.csv* stands
left of **Export** until the next search. It writes only the file chosen, so it works in read-only mode too.

## Reprint

- A tick at the left of each card; only the tick ticks it (a click on the card opens its details), and a
  ticked card has a tinted ground, an accent border and an accent bar at its left. A drag or a double click
  on the card selects text instead (to copy an Order ID or a tracking ID) and leaves it as it was.
  **Select all**, the tick in the heads' row, ticks every order the search finds, those without a card
  yet too, or none; a card unticked after it is left out. It shows a dash when only some are ticked. After
  **Cancel** it ticks the cards shown. A search that finds one order ticks it.
- **The reprint bar** stays at the foot of the screen while the cards scroll: `2 of 40 selected` (`2 of
  200+ selected` while more dates are to be read; under **Select all** *All selected* or *All but 2
  selected* until they are), **Clear**, and **Reprint**. When a ticked card was reprinted before, the bar
  says how many, and **Reprint** asks first: "Reprint 3 orders?" — "2 of them were reprinted before."
  [Reprint] [Cancel]. Under **Select all**, **Reprint** first counts the orders over every date
  (*Counting the orders: date 12 of 31*) and always asks with the number: "Reprint 1,199 orders?" —
  "Every order found is printed again; 3 of them were reprinted before." Then it gathers them again
  (*Gathering the orders: date 12 of 31*) and writes the reprint; **Cancel** stops either and writes
  nothing.
- **Reprint `<n>` orders** writes one PDF of their label pages, unchanged, in their original printing order,
  into today's date: `Reprint 1 x2.pdf` ([reprint](../app/reprint.md#reprint)). It is verified before it is
  kept; a finding stops it and nothing is kept.
- When it is written, a green note at the bar's left, in the bar's line while both fit, says "Reprint 1
  written: 2 orders." with **Open** (the app's PDF viewer); the orders are searched again, so the orders just printed
  carry *Reprinted*, and the Day screen of today lists it under **Reprints**.
- A reprint changes nothing else: the orders stay saved in their batches and their printed ticks stay.
