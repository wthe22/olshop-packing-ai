# Panel

The side panel lists the dates of the data folder, with the orders of every account together, and opens
another date ([D-UI-14](../decisions/ui.md)). It sits at the left of every screen; the owner of the app shows
or hides it.

```
┌────────────────────────────────────────────────────────────────────────────────────────┐
│ [▯] ◈ Packing v0.13                             Search   Stats   Reminders   ⋯ More    │
├──────────────────────────┬─────────────────────────────────────────────────────────────┤
│ DATES        [Cleanup]   │  Mon, 19 Oct 2026 (2 days ago)  2 batches  412 labels       │
│   Wed, 21 Oct (today) 729│                                         [ + New batch ]     │
│                          │  ┌ Batch 2  saved 09:12 · 129 labels ── [Amend] ┐           │
│ PAST DATES               │  │  2-A  Sepatu         88 labels  [✓] [Open]   │           │
│ ▾ October 2026           │  │  2-Z  Lainnya        41 labels  [ ] [Open]   │           │
│   Tue, 20 Oct         530│  └──────────────────────────────────────────────┘           │
│ ▌ Mon, 19 Oct         412│                                                             │
│   ⚠ Sat, 3 Oct    damaged│                                                             │
│ ▸ September 2026         │                                                             │
└──────────────────────────┴─────────────────────────────────────────────────────────────┘
```

## The panel

- **Cleanup** (trash icon) beside the *Dates* head opens the [Cleanup](archive.md) page.
- **Dates** of the data folder, newest first (*Wed, 21 Oct*), each with its number of labels of every
  account, from the date's summary ([search](../app/search.md#reading-the-dates)). Today is always listed, even before it has a folder. The
  open date is marked ▌ and shaded: **today in orange, any other date in grey**, so a past date is not taken for
  today. One account's orders are on the [Stats](range-summary.md) page, its account chosen.
- A date's row shows only the date and its orders: whether its group PDFs are printed is on the
  [Day](day.md) screen, its size on the [Cleanup](archive.md) page.
- **A date with all PDFs deleted** ([cleanup](../app/archive.md)) shows the mark ▣ before the date, and its
  row is muted; its tooltip says *All PDFs of this date were deleted*.
- **Today stands on its own** under the *Dates* head, with a *today* chip, a row as large as the others; a small
  space under it, *Past dates* and their months. Folding today's month leaves today's row and its count.
- **Months fold**: the month of the open date and the current month start open, the others closed. Only
  the dates of an open month are read; a month is read the first time it is unfolded, and kept
  ([search › Reading the dates](../app/search.md#reading-the-dates)).
- **Click a date** to open it ([01 Start and open](../workflow/01-start-and-open.md#2-open-a-date)). A draft
  being prepared asks first.
- **A damaged date** shows ⚠ and *damaged*; it opens for viewing only, with the message.
- **Row menu** (**⋯**, on hover): **Open folder**. A date is never renamed or deleted here. The menu closes
  on Esc, on a click outside it, and when an item is chosen, as every menu of the app does.
- **[▯]** in the title bar (or `Ctrl+B`) hides and shows the panel. Hidden, the screen takes the full width
  and the Day screen's title still names the date. It is shown at every start, and below the smallest window
  width it hides on its own.
- The list is read again when the window regains focus, so a folder added in Explorer shows up.

There is no day stepper in the title bar: the panel's today row is the way back.
