# Archive

One page for keeping old dates small ([archive](../app/archive.md), [D-APP-43](../decisions/date-files.md)).
It is opened by **Archive** beside *Dates* at the head of the panel ([panel](panel.md)); it archives dates
and nothing else. Archiving old dates on its own is a setting ([Settings](settings.md)); nothing about storage
shows on the daily screens.

```
┌ Archive ──────────────────────────────────────────────────────────────────────── [×] ┐
│ DATES                                                                 3.2 GB in all  │
│ ┌──────────────────────────────────────────────────────────────────────────────────┐ │
│ │      DATE                 ORDERS        SIZE                                     │ │
│ │ ▾ November 2026                                                                  │ │
│ │      Fri, 27 Nov · today     338     61.0 MB                                     │ │
│ │ [ ]  Thu, 26 Nov             358     58.2 MB                                     │ │
│ │ ▾ October 2026  [✓]                                                              │ │
│ │ [✓]  Tue, 27 Oct             941     72.4 MB                                     │ │
│ │      Mon, 26 Oct           1,612      0.2 MB    Archived                         │ │
│ ├──────────────────────────────────────────────────────────────────────────────────┤ │
│ │ 1 date · 72.3 MB of PDFs                                             [Archive]   │ │
│ └──────────────────────────────────────────────────────────────────────────────────┘ │
└──────────────────────────────────────────────────────────────────────────────────────┘
```

- **While it reads** each date's files, before the dates show: *Reading dates: 120 of 365* with a bar
  ([D-APP-48](../decisions/app.md)).
- **Dates**: every date of the data folder, newest first, under month heads that fold as on the panel; each
  with its orders and its size (every file of its folder; `KB`, `MB` or `GB`, one decimal under 10). The total
  stands at the right of the group's head. An archived date says *Archived* in grey.
- **The tick** of a date that can be archived (it has a saved batch, is not archived, not today, not damaged).
  **Shift**+click ticks every date between the last tick and this one. A month's tick ticks or clears its dates
  that can be archived, and shows a dash while only some are ticked. The other dates have no tick.
- **The foot** stays in view: the dates ticked and the size of their PDFs, and **Archive**, off while nothing
  is ticked. **Archive** asks: *Archive 3 dates? Their PDFs (210 MB) are deleted; their orders and summaries
  stay.* [Archive] [Cancel]. While it runs, the dialog *Archiving: 2026-10-07, 2 of 3*; a file that could not
  be deleted is named after it.
- In read-only mode the page shows the dates and sizes only: no ticks, no foot.
