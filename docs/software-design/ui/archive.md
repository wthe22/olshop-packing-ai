# Archive

One page for keeping old dates small ([archive](../app/archive.md), [D-APP-43](../decisions/date-files.md)).
It is opened by **Archive** beside *Dates* at the head of the panel ([panel](panel.md)); it archives dates
and nothing else. Archiving old dates on its own is a setting ([Settings](settings.md)); nothing about storage
shows on the daily screens.

```
┌ Archive ────────────────────────────────────────────────────────────────────────────────────────────────── [×] ┐
│ DATES                                                                                          3.2 GB in all  │
│ ┌────────────────────────────────────────────────────────────────────────────────────────────────────────────┐ │
│ │                                        PDFS                        SIZE                                    │ │
│ │      DATE                 ORDERS  INPUTS OUTPUTS   INPUTS OUTPUTS    DATA  OTHERS   TOTAL                  │ │
│ │ ▾    November 2026                                                                                         │ │
│ │      Fri, 27 Nov · today     338       2       6    20 MB   41 MB  0.2 MB    0 KB   61 MB                  │ │
│ │ [ ]  Thu, 26 Nov             358       2       5    18 MB   40 MB  0.2 MB    0 KB   58 MB                  │ │
│ │ ▾    October 2026  [✓]                                                                                     │ │
│ │ [✓]  Tue, 27 Oct             941       3       9    24 MB   48 MB  0.3 MB    0 KB   72 MB                  │ │
│ │      Mon, 26 Oct           1,612       0       0     0 KB    0 KB  0.2 MB    0 KB  0.2 MB  Archived        │ │
│ │ [ ]  Sun, 25 Oct             802       2       0    21 MB    0 KB  0.2 MB    0 KB   21 MB  Outputs removed │ │
│ │ ▸    September 2026        9,410      52     140   480 MB  1.1 GB  4.1 MB    0 KB  1.6 GB                  │ │
│ ├────────────────────────────────────────────────────────────────────────────────────────────────────────────┤ │
│ │ 1 date · 72.3 MB of PDFs                                        [All PDFs | Output PDFs only]    [Archive] │ │
│ └────────────────────────────────────────────────────────────────────────────────────────────────────────────┘ │
└───────────────────────────────────────────────────────────────────────────────────────────────────────────────┘
```

- **While it reads** each date's files, before the dates show: *Reading dates: 120 of 365* with a bar
  ([D-APP-48](../decisions/app.md)).
- **Dates**: every date of the data folder, newest first, under month heads that fold as on the panel; each
  with its orders, its PDFs (*Inputs*: the stored label PDFs; *Outputs*: every other PDF) and its size by
  part: *Inputs*, *Outputs*, *Data* (`day.toml`, `orders.csv`, `order-contents.toml`), *Others* (every other
  file and folder) and *Total*, the whole folder (`KB`, `MB` or `GB`, one decimal under 10). A folded
  month's row adds up its dates. The data folder's total stands at the right of the group's head. An archived date says *Archived* in grey; a date whose output
  PDFs were removed, *Outputs removed* ([archive](../app/archive.md#a-date-whose-output-pdfs-were-removed)).
- **The tick** of a date that can be archived (it has a saved batch, is not archived, not today, not damaged).
  **Shift**+click ticks every date between the last tick and this one. A month's tick ticks or clears its dates
  that can be archived, and shows a dash while only some are ticked. The other dates have no tick.
- **The foot** stays in view: the dates ticked and the size of what goes, the choice *All PDFs* · *Output
  PDFs only* ([D-APP-54](../decisions/date-files.md)), and **Archive**, off while nothing is ticked. With
  *Output PDFs only* a date with no output PDF has no tick, and a ticked one is cleared; the size is of
  their output PDFs (*2 dates · 40 MB of output PDFs*). **Archive** asks: *Archive 3 dates? Their PDFs
  (210 MB) are deleted; their orders and summaries stay.*, or *Archive 3 dates? Their output PDFs (40 MB)
  are deleted; their label PDFs, orders and summaries stay.* [Archive] [Cancel]. While it runs, the dialog
  *Archiving: 2026-10-07, 2 of 3*; a file that could not be deleted is named after it.
- In read-only mode the page shows the dates and sizes only: no ticks, no foot.
