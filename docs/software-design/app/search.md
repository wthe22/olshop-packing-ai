# Search and a missing output

A label is sometimes lost or damaged after printing, and the shop must print it again. The app finds saved
orders and opens each one's group PDF at its page, where the viewer prints it; it writes a lost output again
([D-APP-15](../decisions/app-features.md), [D-APP-69](../decisions/app-features.md#d-app-69--no-reprints)).
Nothing records a label printed again.

## Reading the dates

No index of the orders is kept ([D-APP-15](../decisions/app-features.md)); what needs a date's orders
reads its files when asked.

- **Each date's summary.** A date's `day.toml` and `summary.toml` are read for it ([files](../data/files.md);
  without `summary.toml` the orders are counted from the date's files), and only its number of orders and
  its live inputs (which tell a date whose PDFs were deleted) are kept. A date is
  read the first time it is needed, on a thread of its own, and kept: when the data folder opens, the dates
  of the months the panel shows open (this month and the open date's); a month's dates when the panel
  unfolds it; each date the Cleanup page lists, as it reads it. No date is read twice while its `day.toml`
  is unchanged. The panel's and the Cleanup page's counts come from them. After each commit its date's summary is taken from the files written; a date read before
  that another copy of the app changed is read again when the window regains focus. A date whose `day.toml`
  is damaged is named in the panel.
- **Search** reads the dates of its range one at a time, oldest or newest first, each from its
  files, and keeps the orders the filter matches: it hands the window 100, keeps the next 100 ready and
  stops there until the list is scrolled. Nothing else of a date is kept. A damaged date is passed over.
  Each order found has the fields a filter can use, its account and shop among them
  ([conditions](../rules-file/conditions.md#fields)), its date, batch and label group, the output file and
  the pages it fills there (the pages of the orders of its group before it, in printing order, plus one),
  and its **trace**: the input's file name and pages. The courier's clue is not stored: the page is read
  again to trace it ([D-LABEL-29](../decisions/label.md)). **Export** reads the range again the same way,
  date by date.

## Search

The [Search](../ui/search.md) screen takes a filter made with the boxes of the Sort rules screen and the
dates to search: a range (the viewed date by default) or all dates, of every account
([D-UI-3](../decisions/ui.md)); only the dates of the range are looked at. Each result row shows its shop and the order, its items, its date, batch and group
file and its page there, and when opened its details: the input PDF and pages it was read from,
the batch's save time and the group's code:

```
From [10-07_07-00-00_Shipping label+Packing slip_1.pdf] p. 12–13, saved at 09:12 into group 2-A
```

Orders of an open draft are not searched: they are not saved. **Open** on an order shows its group PDF in
the app's viewer at the order's first page; the viewer's **Print** prints it again.

## A missing output

The open-time check lists an output of a live batch that is missing
([save](../data/save.md#when-a-date-opens)). **Open** or **Print** on a group PDF that is not
there (missing when the date opened, deleted since, or deleted by Cleanup,
[D-APP-55](../decisions/date-files.md)) writes it again first, then opens it. The Day screen offers it only
when every input PDF the file is made from is in the folder ([Day](../ui/day.md)). It is made from only
the stored inputs its own orders come from (another input of the batch may be gone) and the files, its pages
in `pages.csv` order; `day.toml` does not change.

The file is verified like the original (V2, V5 or V6), made in a working folder and switched in like any change ([save](../data/save.md#a-change)).
