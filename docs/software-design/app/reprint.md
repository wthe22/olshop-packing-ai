# Search, reprint and a missing output

A label is sometimes lost or damaged after printing, and the shop must print it again — never twice by
mistake. The app finds saved orders, prints their labels again from the stored inputs, and writes a lost
output again ([D-APP-14](../decisions/app-features.md), [D-APP-15](../decisions/app-features.md)).

## Reading the dates

No index of the orders is kept ([D-APP-15](../decisions/app-features.md)); what needs a date's orders
reads its files when asked.

- **Each date's summary.** A date's `day.toml` alone is read for it ([files](../data/files.md)), and only
  its number of orders, its live inputs (which tell a date whose PDFs were deleted) and its reprints (which orders, by
  Order ID, each printed) are kept. A date is read the first time it is needed, on a thread of its own, and
  kept: when the data folder opens, the dates of the months the panel shows open (this month and the open
  date's); a month's dates when the panel unfolds it; each date the Cleanup page lists, as it reads it; for
  Search's *Reprinted* mark, the dates from the oldest order found on; for a reprint, its orders' dates. No
  date is read twice while its `day.toml` is unchanged. The panel's and the Cleanup page's counts and
  Search's *Reprinted* mark come from them; a reprint marks an order only when it was made on or after the
  order's date. After each commit its date's summary is taken from the files written; a date read before
  that another copy of the app changed is read again when the window regains focus. A date whose `day.toml`
  is damaged is named in the panel.
- **Search** reads the dates of its range one at a time, oldest or newest first, each from its three
  files, and keeps the orders the filter matches: it hands the window 100, keeps the next 100 ready and
  stops there until the list is scrolled. Nothing else of a date is kept. A damaged date is passed over.
  Each order found has the fields a filter can use, its account and shop among them
  ([conditions](../rules-file/conditions.md#fields)), its date, batch and label group, the output file and
  the pages it fills there (the pages of the orders of its group before it, in printing order, plus one),
  and its **trace**: the input's file name and pages. The courier's clue is not stored: the page is read
  again to trace it ([D-LABEL-29](../decisions/label.md)). **Export**, and **Reprint** under **Select
  all**, read the range again the same way, date by date.
- **A reprint's orders** read the dates on or before the reprint, newest first, until each of its orders is found.

## Search

The [Search](../ui/search.md) screen takes a filter made with the boxes of the Sort rules screen and the
dates to search: a range (the viewed date by default) or all dates, of every account
([D-UI-3](../decisions/ui.md)); only the dates of the range are looked at. Each result row shows its shop and the order, its items, its date, batch and group
file and its page there, a tick, and when opened its details: the input PDF and pages it was read from,
the batch's save time and the group's code:

```
From [10-07_07-00-00_Shipping label+Packing slip_1.pdf] p. 12–13, saved at 09:12 into group 2-A
```

Orders of an open draft are not searched: they are not saved.

## Reprint

**Reprint** writes one PDF of the ticked orders' label pages.

1. **Sources.** For each chosen order, read its date's files and take the copy its live
   batch wrote: the input and the page range. An input that is missing stops the reprint with its
   name; one changed since it was saved is used as it is, with a warning ([D-APP-68](../decisions/date-files.md)).
2. **Order.** The orders in their original printing order: by date, batch, then their place in
   `orders.csv`.
3. **Write** the pages, unchanged, into a working folder of **today's** date, named
   `Reprint {n} x{count}.pdf`, `n` counting the reprints of today.
4. **Verify**: the file's page *k* has the digest of the source page at *k*, and the page count adds up
   ([verification](verification.md)). A finding stops the reprint; nothing is kept.
5. **Switch** ([save](../data/save.md#a-change)): the reprint is added to today's `day.toml` with its order IDs, and the file moves into today's date folder.

A reprint changes no batch: the orders stay saved where they were, the already-saved guard is unchanged,
and no printed mark moves. An undo of a batch, or an amend that leaves out an order, is refused while a
reprint holds one of its orders ([D-APP-56](../decisions/date-files.md)). The Day screen lists the day's
reprints with **Open**.

## A missing output

The open-time check lists an output of a live batch that is missing
([save](../data/save.md#when-a-date-opens)). **Open** or **Print** on a group PDF or reprint that is not
there (missing when the date opened, deleted since, or deleted by Cleanup,
[D-APP-55](../decisions/date-files.md)) writes it again first, then opens it. The Day screen offers it only
when every input PDF the file is made from is in the folder ([Day](../ui/day.md)):

- a group PDF from only the stored inputs its own orders come from (another input of the batch may be gone)
  and the files — the reprint path, its pages in `orders.csv` order;
- a reprint from its orders' input PDFs, each order found on the newest date on or before the reprint's that
  saved it, in the reprint's printing order, under its own number and file name; `day.toml` does not change.
  An order no longer saved stops it: *Order `<id>` is no longer saved, so `<file>` cannot be written again.*

The file is verified like the original (V2, V5 or V6), made in a working folder and switched in like any change ([save](../data/save.md#a-change)).
