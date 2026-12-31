# Cleanup

One page for keeping old dates small ([cleanup](../app/archive.md), [D-APP-43](../decisions/date-files.md),
[D-APP-55](../decisions/date-files.md)). **Cleanup** (trash icon) beside *Dates* at the head of the panel
opens it ([panel](panel.md)); it deletes PDFs and nothing else. Deleting old output PDFs on its own is a
setting ([Settings](settings.md)); nothing about storage shows on the daily screens.

```
┌ Cleanup ────────────────────────────────────────────────────────────────────────────────────────────────── [×] ┐
│ DATES                                                                                         3.2 GB in total │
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
│ │ 1 date selected · 26 Nov 2026 · 58 MB of PDFs             [Delete Output PDFs]  [Delete All PDFs]          │ │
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
  a dash while only some are ticked (tooltip *Select all*, or *Unselect all* once all are). The other dates have
  no tick.
- **The foot** stays in view: the dates ticked, their span and the size of their known PDFs (*1 date selected ·
  26 Nov 2026 · 58 MB of PDFs*), and two buttons, **Delete Output PDFs** and **Delete All PDFs**, greyed while
  nothing is ticked (tooltip *Select a date first*). **Delete Output PDFs** acts on the ticked dates that hold a
  known output PDF; it is greyed when none does (tooltip *No output PDFs to delete*). There is no choice to set
  first.
- **The span** ([D-APP-55](../decisions/date-files.md)): dates are shown as spans, *24–26 Nov, 28 Nov,
  1–3 Dec 2026*. A span breaks only where a date that holds those PDFs is left unticked: a date missing from
  the data folder, or one with nothing to delete, breaks none. More than three spans: the first and last date
  and how many, *2 Sep – 26 Nov 2026 (40 of 58 dates)* in the question and *2 Sep – 26 Nov 2026: 40 of 58 dates
  selected · 2.1 GB of PDFs* in the foot.
- **The question** (a dialog):

```
┌ Delete output PDFs of 3 dates? ───────────────────────────────────┐
│ ┌───────────────────────────────────────────────────────────────┐ │
│ │ 24–26 Nov, 1 Dec 2026                                         │ │
│ │ 78 PDFs, 42 MB                                                │ │
│ └───────────────────────────────────────────────────────────────┘ │
│ Output PDFs will be deleted. They will be created again when you  │
│ open or print them. Continue?                                     │
│                                             [Delete]  [Cancel]    │
└───────────────────────────────────────────────────────────────────┘
```

  The question above is for **Delete Output PDFs**. For **Delete All PDFs** its title is *Permanently delete all
  PDFs of 3 dates?* and its text *All PDFs will be deleted. Order data and summary will stay. If the data
  contains errors, it can no longer be fixed automatically. Continue?* The output-PDFs question is asked when
  Settings' number is enabled or changed and would delete output PDFs now.
- **While it runs**, a progress dialog when there is more than one date: *Deleting output PDFs: date 2 of 3 (Thu, 26
  Nov 2026)* (*Deleting PDFs: …* for **Delete All PDFs**).
- **A PDF that could not be deleted** is named after it: *2-A Shoes x34.pdf of Thu, 26 Nov 2026 was not deleted
  because it is open in another program. Close it, then delete it in Cleanup.* Several: *These PDFs were not deleted
  because they are open in another program: 2-A Shoes x34.pdf (Thu, 26 Nov 2026), …. Close them, then delete them in
  Cleanup.* After **Delete All PDFs** it ends *… in the date's folder*, as a date whose input PDFs are gone has no
  tick any more.
- In read-only mode the page shows the dates and sizes only: no ticks, no foot.
