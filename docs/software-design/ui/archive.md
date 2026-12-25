# Cleanup

One page for keeping old dates small ([cleanup](../app/archive.md), [D-APP-43](../decisions/date-files.md),
[D-APP-55](../decisions/date-files.md)). **Cleanup** (trash icon) beside *Dates* at the head of the panel
opens it ([panel](panel.md)); it deletes PDFs and nothing else. Deleting old output PDFs on its own is a
setting ([Settings](settings.md)); nothing about storage shows on the daily screens.

```
┌ Cleanup ────────────────────────────────────────────────────────────────────────────────────────────────── [×] ┐
│ DATES                                                                                          3.2 GB in all  │
│ ┌────────────────────────────────────────────────────────────────────────────────────────────────────────────┐ │
│ │      DATE                 ORDERS   INPUTS  OUTPUTS    DATA   OTHER   TOTAL                                 │ │
│ │ ▾    November 2026                                                                                         │ │
│ │      Fri, 27 Nov · today     338    20 MB    41 MB  0.2 MB    0 KB   61 MB                                 │ │
│ │                                    2 PDFs   6 PDFs                                                         │ │
│ │ [✓]  Thu, 26 Nov             358    18 MB    40 MB  0.2 MB    0 KB   58 MB                                 │ │
│ │                                    2 PDFs   5 PDFs                                                         │ │
│ │ ▾    October 2026  [ ]                                                                                     │ │
│ │ [ ]  Tue, 27 Oct             941    24 MB    48 MB  0.3 MB    0 KB   72 MB                                 │ │
│ │                                    3 PDFs   9 PDFs                                                         │ │
│ │      Mon, 26 Oct           1,612     0 KB     0 KB  0.2 MB    0 KB  0.2 MB  All PDFs deleted               │ │
│ │ [ ]  Sun, 25 Oct             802    21 MB     0 KB  0.2 MB    0 KB   21 MB  Output PDFs deleted            │ │
│ │                                    2 PDFs   0 PDFs                                                         │ │
│ │ ▸    September 2026        9,410   480 MB   1.1 GB  4.1 MB    0 KB  1.6 GB                                 │ │
│ ├────────────────────────────────────────────────────────────────────────────────────────────────────────────┤ │
│ │ 1 date ticked · 26 Nov 2026 · 58 MB of PDFs               [Delete Output PDFs]  [Delete All PDFs]          │ │
│ └────────────────────────────────────────────────────────────────────────────────────────────────────────────┘ │
└───────────────────────────────────────────────────────────────────────────────────────────────────────────────┘
```

- **While it reads** each date's files, before the dates show: *Reading dates: 120 of 365* with a bar
  ([D-APP-48](../decisions/app.md)).
- **Columns**: one row of heads, in view while the dates scroll: Date, Orders, Inputs, Outputs, Data, Other,
  Total, then a state column.
  *Inputs* and *Outputs* show the size with the PDF count small under it; they count known PDFs only
  ([cleanup](../app/archive.md#known-pdfs-only)). *Data* is the date's six
  [files](../data/files.md); *Other* is every other file and folder; *Total* is the whole folder (`KB`, `MB` or
  `GB`, one decimal under 10). Dates are newest first under month heads that fold as on the panel; a folded
  month's row adds up its dates. The data folder's total stands at the right of the group's head. The state
  column says *All PDFs deleted* or *Output PDFs deleted* in grey.
- **The tick** of a date with any known PDF (and not today, not damaged). **Shift**+click ticks every date
  between the last tick and this one. A month's tick ticks or clears its dates that can be ticked, and shows
  a dash while only some are ticked. The other dates have no tick.
- **The foot** stays in view: the dates ticked, their span and the size of their known PDFs (*1 date ticked ·
  26 Nov 2026 · 58 MB of PDFs*), and two buttons, **Delete Output PDFs** and **Delete All PDFs**, off while
  nothing is ticked. **Delete Output PDFs** acts on the ticked dates that hold a known output PDF; it is off
  when none does. There is no choice to set first.
- **The span** ([D-APP-55](../decisions/date-files.md)): dates are shown as spans, *24–26 Nov, 28 Nov,
  1–3 Dec 2026*. A span breaks only where a date that holds those PDFs is left unticked: a date missing from
  the data folder, or one with nothing to delete, breaks none. More than three spans: the first and last date
  and how many, *2 Sep – 26 Nov 2026 (40 of 58 dates)*. The foot and the question use the same text.
- **The question** (a dialog):

```
┌ Permanently delete all PDFs of 3 dates? ──────────────────────────┐
│ ┌───────────────────────────────────────────────────────────────┐ │
│ │ 24–26 Nov, 1 Dec 2026                                         │ │
│ │ 78 PDFs, 42 MB                                                │ │
│ └───────────────────────────────────────────────────────────────┘ │
│ The input PDFs and the orders stay: Search, Summary,             │
│ Amend and Check data still work.                                  │
│ Note: Open and Print make an output PDF again from its input PDFs.│
│                                             [Delete]  [Cancel]    │
└───────────────────────────────────────────────────────────────────┘
```

  The lines above are for **Delete Output PDFs** (title *Permanently delete output PDFs of 3 dates?*). For
  **Delete All PDFs** they read *The orders stay: Search finds them, and Summary and Day summary count
  them.* and *Note: their PDFs can never be made again: no Open, Print, Amend, Revert or Check data
  for these dates.* The output-PDFs question is asked when Settings' number is turned on or changed and
  would delete output PDFs now. While it runs, a progress dialog (*2 of 3*); a file that could not be deleted is
  named after it.
- In read-only mode the page shows the dates and sizes only: no ticks, no foot.
