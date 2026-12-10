# Check data

One page for checking saved orders against their labels ([D-APP-52](../decisions/date-files.md)), and for
writing the legacy label order into the sort rules and batches saved before v0.10
([D-RULES-10](../decisions/rules.md)). It is opened by **View** on the *Check data* row of
[Settings](settings.md) › Data; its ✕ returns to Settings. Nothing about it shows on the daily screens.

```
┌ Check data ─────────────────────────────────────────────────────────────────────── [×] ┐
│ DATES                                                                         [Check]  │
│ Reads each date's labels again and shows where the saved orders differ.                │
│ Checking dates: 12 of 32 ▓▓▓▓▓▓▓░░░░░░░░░                                              │
│ ┌────────────────────────────────────────────────────────────────────────────────────┐ │
│ │ DATE              RESULT                                                           │ │
│ │ Sort rules        1 rule has no label order ▸                              [Fix]   │ │
│ │ ▾ November 2026                                                                    │ │
│ │ Mon, 23 Nov       2 orders differ, 1 courier logo to name, no label order ▸ [Name] [Fix] │
│ │                   580000000000000001 · Variant: Chrome,Yamah a → Chrome,Yamaha     │ │
│ │                   580000000000000002 · Courier: (empty) → SPX                      │ │
│ │                   Courier logo not known · 3 orders keep their courier             │ │
│ │                   580000000000000003 · City: "Kota Bandung " has stray spaces      │ │
│ │                   Batch 1 · Label order: (none) → Orders of the same content High… │ │
│ │ Fri, 20 Nov       Matches its labels                                               │ │
│ │ ▸ October 2026                                                                     │ │
│ ├────────────────────────────────────────────────────────────────────────────────────┤ │
│ │ 3 dates and 1 sort rule to fix                                          [Fix all]  │ │
│ └────────────────────────────────────────────────────────────────────────────────────┘ │
└────────────────────────────────────────────────────────────────────────────────────────┘
```

- **Sort rules**, over the dates once checked: *Each has its label order*, or *1 rule has no label order ▸*,
  which unfolds a line a rule: *harian · Label order: (none) → Orders of the same content High to low, then
  by Order content A to Z*, the legacy order those rules print in.
- **Dates**: every date with saved files, newest first, under month heads that fold as on the
  [Archive](archive.md) page. A month opens when a date of it has something to look at (something to fix,
  a date that could not be checked, a date just fixed); the current month starts open.
- **Check** looks at the sort rules, then reads each date's stored label PDFs again, newest first, one
  date at a time, and writes nothing. The line above the dates says *Checking dates: 12 of 32* with a bar; the date being read says
  *Checking, page 3 of 24*. **Stop**, in place of **Check** while it runs, ends it after the date being read.
- **Result** of a date:
  - *Matches its labels*: every saved order is what its label gives now, and each batch has its label order.
  - *2 orders differ ▸*: unfolds each field that differs, one line each: the order ID, the field, the saved
    value and the label's (*(empty)* for none). The fields: tracking ID, courier, shop, province, city,
    district, weight, total quantity, ship-by date, and each item's product, variant, SKU and quantity
    (the items whole when the label lists another number of them).
  - *1 courier logo to name ▸*: a logo or instant tag the rules do not know; its orders keep their saved
    courier. **Name** asks about each with the [logo prompt](new-batch.md#the-logo-prompt), the label page
    shown; the dates that carry an answered one are checked again ([D-APP-53](../decisions/date-files.md)).
  - *2 values to look at ▸*: saved values that open but do not make sense, one line each by order: stray
    spaces in a text (at an end, two together, a tab or line break; any space in a tracking ID), a courier
    not in the rules, a shop in no account, no items, an item of quantity 0, pages not in the label PDF,
    weight 0 g. Those the labels give are among the orders that differ, which **Fix** reads again; the rest
    are only listed.
  - *older format*: its `day.toml` is of an older schema (*Older format (3.0): Fix writes it as this version
    does*); **Fix** writes it as **Migrate** would, unless its labels are read again anyway.
  - *No batch*, *Archived* (its label PDFs were removed): nothing to read.
  - *, no label order ▸* after any of these (*No label order ▸* alone): a batch saved before v0.10 has none
    and prints in the legacy order; it unfolds a line a batch: *Batch 1 · Label order: (none) → Orders of
    the same content High to low, then by Order content A to Z*. A date changed outside Packing is not
    looked at for it.
  - *Changed outside Packing: open the date*: its Day screen's yellow card answers it
    ([D-APP-40](../decisions/date-files.md)).
  - *Label PDF missing: `<file>`*, or another reason the labels could not be read, in red; its batches with
    no label order still follow (*…; no label order ▸*), and **Fix** writes the legacy order into them.
- **Fix** on a date or on the sort rules, and **Fix all** in the foot (all of them), ask first: *Fix Mon, 23
  Nov?* (or *Fix 1 sort rule?*, *Fix 3 dates and 1 sort rule?*) — *Orders that differ are read again from
  their labels; a missing label order becomes the legacy order; an older format is written as this version
  does. Group PDFs, Sent marks and Printed ticks stay.* [Fix] [Cancel]. A date read again keeps each order
  in its group, on its pages, in its printing order. The rules get the legacy order in `config.toml` (*Fixing: the sort rules*). A date
  whose orders differ is [read again](../workflow/05-after-save.md#21-read-labels-again), and its batches
  with no label order get the legacy order in `day.toml`, with *Fixing: Mon, 23 Nov, 1 of 3* in the dialog;
  then it is checked again. **Check**, **Name** and every **Fix** are off while a check, a fix or a naming
  runs.
- **The foot** stays in view while there is something to fix: *3 dates and 1 sort rule to fix* and **Fix
  all**.
- The results last while the page is open; nothing about them is stored.
- In read-only mode the page checks, but offers no **Fix**.
