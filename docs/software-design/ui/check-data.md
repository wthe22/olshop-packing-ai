# Check data

One page for checking saved orders against their labels ([D-APP-52](../decisions/date-files.md)). It is
opened by **View** on the *Check data* row of [Settings](settings.md) › Data; its ✕ returns to Settings.
Nothing about it shows on the daily screens.

```
┌ Check data ─────────────────────────────────────────────────────────────────────── [×] ┐
│ DATES                                                                         [Check]  │
│ Reads each date's labels again and shows where the saved orders differ.                │
│ Checking dates: 12 of 32 ▓▓▓▓▓▓▓░░░░░░░░░                                              │
│ ┌────────────────────────────────────────────────────────────────────────────────────┐ │
│ │ DATE              RESULT                                                           │ │
│ │ ▾ November 2026                                                                    │ │
│ │ Mon, 23 Nov       2 orders differ ▸                                        [Fix]   │ │
│ │                   580000000000000001 · Variant: Chrome,Yamah a → Chrome,Yamaha     │ │
│ │                   580000000000000002 · Courier: (empty) → SPX                      │ │
│ │ Fri, 20 Nov       Matches its labels                                               │ │
│ │ ▸ October 2026                                                                     │ │
│ ├────────────────────────────────────────────────────────────────────────────────────┤ │
│ │ 2 orders on 1 date differ from their labels                             [Fix all]  │ │
│ └────────────────────────────────────────────────────────────────────────────────────┘ │
└────────────────────────────────────────────────────────────────────────────────────────┘
```

- **Dates**: every date with saved files, newest first, under month heads that fold as on the
  [Archive](archive.md) page. A month opens when a date of it has something to look at (orders that differ,
  a date that could not be checked, a date just fixed); the current month starts open.
- **Check** reads each date's stored label PDFs again, newest first, one date at a time, and writes
  nothing. The line above the dates says *Checking dates: 12 of 32* with a bar; the date being read says
  *Checking, page 3 of 24*. **Stop**, in place of **Check** while it runs, ends it after the date being read.
- **Result** of a date:
  - *Matches its labels*: every saved order is what its label gives now.
  - *2 orders differ ▸*: unfolds each field that differs, one line each: the order ID, the field, the saved
    value and the label's (*(empty)* for none). The fields: tracking ID, courier, shop, province, city,
    district, weight, total quantity, ship-by date, and each item's product, variant, SKU and quantity
    (the items whole when the label lists another number of them).
  - *No batch*, *Archived* (its label PDFs were removed): nothing to read.
  - *Changed outside Packing: open the date*: its Day screen's yellow card answers it
    ([D-APP-40](../decisions/date-files.md)).
  - *Label PDF missing: `<file>`*, or why the read stopped (an unknown logo, a shop in no account, other
    group PDFs), in red.
- **Fix** on a date, and **Fix all** in the foot (every date that differs), ask first: *Fix Mon, 23 Nov?* (or
  *Fix 3 dates?*) — *The orders are written again from their labels. Group PDFs, Sent marks and Printed ticks
  stay.* [Fix] [Cancel]. Each date is [read again](../workflow/05-after-save.md#21-read-labels-again), with
  *Fixing: Mon, 23 Nov, 1 of 3* in the dialog, then checked again. Both are off while **Check** runs.
- **The foot** stays in view while a date differs: *2 orders on 1 date differ from their labels* and **Fix
  all**.
- The results last while the page is open; nothing about them is stored.
- In read-only mode the page checks, but offers no **Fix**.
