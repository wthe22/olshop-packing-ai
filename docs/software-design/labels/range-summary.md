# Summary of several dates (A4)

One file for a span of dates, of all accounts or of one, made on request: **Save to PDF** on the
[Summary page](../ui/range-summary.md) saves it where the owner chooses, never into the data folder
([D-UI-27](../decisions/ui-screens.md)). Like the [day summary](day-summary.md) it says what the files said
when it was made, is never read back and is not checked by the verifier. It is drawn in the
[summary PDF](summary-pdf.md#the-layout)'s layout; its items and order contents print in the order the page
shows.

```
Summary · All accounts · 2026-12-01 to 2026-12-07                                       page 1/3
1,284 orders · 2,071 units · 9 batches · printed 17:05
▓ Orders per day                                                                              ▓
  Tue, 1 Dec 2026 · 2 batches                                 180 orders          290 units
  ─────────────────────────────────────────────────────────────────────────────────────────────
  …
▓ Accounts                                                                                    ▓
  Toko Alfa                                                   860 orders        1,390 units
▓ Couriers                                                                                    ▓
  J&T Express                                                 912 orders
  (from a new page:) ▓ Items (units packed) ▓ …   (from another new page:) ▓ Order contents ▓ …
```

- Header `Summary · <All accounts | account> · <first> to <last>`, then its orders, units and batches, not
  its dates ([D-UI-28](../decisions/ui-screens.md)). Only live batches with an order count; a date without
  one is left out.
- **Orders per day**: each date with an order, oldest first, with its batches, orders and units.
- **Accounts** (all accounts only) and **Couriers** as on the day summary, over every date.
- Then the **items** (the units per item over every date, as the pick pages) and the **order contents** over
  every date, numbered by most orders, each part from a new page.
