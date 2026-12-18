# Check data

One page for checking saved orders against their labels ([D-APP-52](../decisions/date-files.md)), and for
writing the legacy label order into the sort rules and batches saved before v0.10
([D-RULES-10](../decisions/rules.md)). It is opened by **View** on the *Check data* row of
[Settings](settings.md) › Data; its ✕ returns to Settings. Nothing about it shows on the daily screens.

```
┌ Check data ─────────────────────────────────────────────────────────────────────── [×] ┐
│ SORT RULES                                                                      [Fix]  │
│ 1 rule has no label order and prints in the legacy order.                              │
│ ┌────────────────────────────────────────────────────────────────────────────────────┐ │
│ │ RULE              LABEL ORDER                                                      │ │
│ │ harian            (none) → Orders of the same content High to low, then by Order…  │ │
│ └────────────────────────────────────────────────────────────────────────────────────┘ │
│                                                                                        │
│ DATES                                                                     [Check all]  │
│ Reads each date's labels again: what differs, logos to name, values to look at.        │
│ Checking dates: 12 of 32 ▓▓▓▓▓▓▓░░░░░░░░░                                              │
│ ┌────────────────────────────────────────────────────────────────────────────────────┐ │
│ │ DATE              RESULT                                                           │ │
│ │ ▾ November 2026                                                                    │ │
│ │ Mon, 23 Nov   2 orders differ, 1 courier logo to name, no label order ▸ [Check] [Name] [Fix] │
│ │                   580000000000000001 · Variant: Chrome,Yamah a → Chrome,Yamaha     │ │
│ │                   580000000000000002 · Courier: (empty) → SPX                      │ │
│ │                   Courier logo not known · 3 orders keep their courier             │ │
│ │                   580000000000000003 · City: "Kota Bandung " has stray spaces      │ │
│ │                   Batch 1 · Label order: (none) → Orders of the same content High… │ │
│ │ Fri, 20 Nov       Matches its labels                                       [Check] │ │
│ │ ▸ October 2026                                                                     │ │
│ ├────────────────────────────────────────────────────────────────────────────────────┤ │
│ │ 3 dates and 1 sort rule to fix                                          [Fix all]  │ │
│ └────────────────────────────────────────────────────────────────────────────────────┘ │
└────────────────────────────────────────────────────────────────────────────────────────┘
```

- **Sort rules**, a section over the dates once checked: *Each sort rule has its label order.*, or *1 rule has
  no label order and prints in the legacy order.* with **Fix** and a row a rule: its name and *(none) →
  Orders of the same content High to low, then by Order content A to Z*.
- **Dates**: every date with saved files, newest first, under month heads that fold as on the
  [Cleanup](archive.md) page. A month opens when a date of it has something to look at (something to fix,
  a date that could not be checked, a date just fixed); the current month starts open.
- **Check all** looks at the sort rules, then reads each date's stored input PDFs again, newest first, one
  date at a time, and writes nothing. The line above the dates says *Checking dates: 12 of 32* with a bar;
  the date being read says *Checking, PDF 2 of 5, page 3 of 24*: its input PDFs counted over all its
  batches, the page within the PDF. **Stop**, in place of **Check all** while it runs, ends the date being
  read at its next page (*Stopped: not checked*) and starts no other. **Check all** after a stop carries on
  where it stopped: only the dates not checked yet, the one stopped and those with a logo named since,
  counting on (*Checking dates: 13 of 32*); the others keep what they gave. With none left it checks every
  date again from the top ([D-APP-63](../decisions/date-files.md)).
- **Check** on a date's row checks that date alone: the line says *Checking Mon, 23 Nov: PDF 2 of 5, page 3
  of 24*, and its bar gives each PDF an equal share, filled by its pages; **Stop** as above. The other dates
  keep what they gave.
- **Result** of a date:
  - *Matches its labels*: every saved order is what its label gives now, and each batch has its label order.
  - *2 orders differ ▸*: unfolds each field that differs, one line each: the order ID, the field, the saved
    value and the label's (*(empty)* for none). The fields: Order ID, tracking ID, courier, shop,
    province, city, district, weight, total quantity, ship-by date, and each item's product, variant, SKU
    and quantity (the items whole when the label lists another number of them). Each saved order is
    paired with its label by the page it starts on, so an Order ID an older build read wrong is one more
    field (*Order ID: 580000000000000009 → 580000000000000001*) ([D-APP-61](../decisions/date-files.md)).
  - *1 courier logo to name ▸*: a logo the rules do not know; its orders keep their saved
    courier. **Name** asks about each with the [logo prompt](new-batch.md#the-logo-prompt), **New courier**
    too, the label page shown with the logo boxed ([D-APP-53](../decisions/date-files.md),
    [D-UI-51](../decisions/ui-screens.md)). It checks no date: each date that
    carries an answered one says so (*1 courier logo named: check again*), and its **Check**, or **Check
    all**, reads it with the answer ([D-APP-63](../decisions/date-files.md)).
  - *2 pages read differently now ▸*: pages that read otherwise than they were saved, one line each;
    **Fix** leaves them as saved ([D-APP-61](../decisions/date-files.md)):
    - a page that starts no saved order but reads as one now: *labels_1.pdf, page 9 · Now reads as order
      580000000000000005, in no group PDF* (to print by hand), or *…, printed with order …* when the
      pages of a saved order hold it;
    - a saved order whose page reads as no order of its own now: *580000000000000003 · Its page now reads
      as a packing list* (or *no label*, *a label with no Order ID*, *a page of another order*, *part of
      order …*, *a left-out copy of order …*, *no order*).
  - *2 values to look at ▸*: saved values that open but do not make sense, one line each by order: stray
    spaces in a text (at an end, two together, a tab or line break; any space in a tracking ID), a courier
    not in the rules, a shop in no account, no items, an item of quantity 0, pages not in the input PDF,
    weight 0 g. Those the labels give are among the orders that differ, which **Fix** reads again; the rest
    are only listed.
  - *older format*: its `day.toml` is of an older schema (*Older format (3.0): Fix writes it as this version
    does*); **Fix** writes it as **Migrate** would, unless its labels are read again anyway.
  - *No batch*, *All PDFs deleted*: nothing to read.
  - *, no label order ▸* after any of these (*No label order ▸* alone): a batch saved before v0.10 has none
    and prints in the legacy order; it unfolds a line a batch: *Batch 1 · Label order: (none) → Orders of
    the same content High to low, then by Order content A to Z*. A date changed outside Packing is not
    looked at for it.
  - *Changed outside Packing: open the date*: its Day screen's yellow card answers it
    ([D-APP-40](../decisions/date-files.md)).
  - *Input PDF missing: `<file>`*, or another reason the labels could not be read, in red; its batches with
    no label order still follow (*…; no label order ▸*), and **Fix** writes the legacy order into them.
- **Fix** on a date or on the sort rules, and **Fix all** in the foot (all of them), ask first: *Fix Mon, 23
  Nov?* (or *Fix 1 sort rule?*, *Fix 3 dates and 1 sort rule?*) — *Orders that differ are read again from
  their labels; a missing label order becomes the legacy order; an older format is written as this version
  does. Group PDFs, Sent marks and Printed ticks stay.* [Fix] [Cancel]. A date read again keeps each order
  in its group, on its pages, in its printing order. The rules get the legacy order in `config.toml` (*Fixing: the sort rules*). A date
  whose orders differ is [read again](../workflow/05-after-save.md#21-read-labels-again), and its batches
  with no label order get the legacy order in `day.toml`, with *Fixing: Mon, 23 Nov, 1 of 3* in the dialog;
  then it is checked again. **Check all**, **Check**, **Name** and every **Fix** are off while a check, a
  fix or a naming runs. No date is read that the owner did not press **Check**, **Check all** or **Fix**
  for.
- **The foot** stays in view while there is something to fix: *3 dates and 1 sort rule to fix* and **Fix
  all**.
- The results last while the page is open; nothing about them is stored.
- In read-only mode the page checks, but offers no **Fix**.
