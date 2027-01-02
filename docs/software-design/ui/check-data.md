# Check data

One page for checking saved orders against their labels, and for putting their values right after
`parser.toml` is put right ([D-APP-52](../decisions/date-files.md),
[D-APP-71](../decisions/date-files.md#d-app-71--a-date-is-six-files-fix-puts-values-right-and-never-what-was-printed)).
It is opened by **View** on the *Check data* row of [Settings](settings.md) › Data; its ✕ returns to
Settings. Nothing about it shows on the daily screens.

```
┌ Check data ─────────────────────────────────────────────────────────────────────── [×] ┐
│ DATES                                                                     [Check all]  │
│ Compares the saved orders with their labels.                                           │
│ Checking dates: 12 of 32 ▓▓▓▓▓▓▓░░░░░░░░░                                              │
│ ┌────────────────────────────────────────────────────────────────────────────────────┐ │
│ │ DATE              RESULT                                                           │ │
│ │ ▾ November 2026                                                                    │ │
│ │ Mon, 23 Nov   2 orders differ, 1 unknown courier logo ▸       [Check] [Name] [Fix] │ │
│ │                   580000000000000001 · Variant: Chrome,Yamah a → Chrome,Yamaha     │ │
│ │                   580000000000000002 · Courier: (empty) → SPX                      │ │
│ │                   Unknown courier logo · 3 orders keep their saved courier         │ │
│ │                   580000000000000003 · City: "Kota Bandung " has extra spaces      │ │
│ │ Fri, 20 Nov       No differences                                           [Check] │ │
│ │ Thu, 19 Nov       Data in an older format ▸                          [Check] [Fix] │ │
│ │ ▸ October 2026                                                                     │ │
│ ├────────────────────────────────────────────────────────────────────────────────────┤ │
│ │ 3 dates to fix                                                          [Fix all]  │ │
│ └────────────────────────────────────────────────────────────────────────────────────┘ │
└────────────────────────────────────────────────────────────────────────────────────────┘
```

- **An operation Packing cannot finish** stands in a box above the dates, with **Discard**
  ([start](start.md#a-change-that-did-not-finish)); its date is checked as it is when the page opens.
- **Dates**: every date with saved files, newest first, under month heads that fold as on the
  [Cleanup](archive.md) page. A month opens when a date of it has something to look at (something to fix,
  a date that could not be checked, a date just fixed); the current month starts open.
- **Check all** reads each date's stored input PDFs again, newest first, one date at a time, and writes
  nothing. The line above the dates says *Checking dates: 12 of 32* with a bar; the date being read says
  *Checking, PDF 2 of 5, page 3 of 24*: its input PDFs counted over all its batches, the page within the
  PDF. **Stop**, in place of **Check all** while it runs, ends the date being read at its next page
  (*Stopped: not checked*) and starts no other. **Check all** after a stop carries on where it stopped: only
  the dates not checked yet, the one stopped and those with a logo named since, counting on (*Checking
  dates: 13 of 32*); the others keep what they gave. With none left it checks every date again from the top
  ([D-APP-63](../decisions/date-files.md)).
- **Check** on a date's row checks that date alone: the line says *Checking Mon, 23 Nov: PDF 2 of 5, page 3
  of 24*, and its bar gives each PDF an equal share, filled by its pages; **Stop** as above. The other dates
  keep what they gave.
- **Result** of a date:
  - *No differences*: every saved order is what its label gives now.
  - *2 orders differ ▸*: unfolds each field that differs, one line each: the order ID, the field, the saved
    value and the label's (*(empty)* for none). The fields: Order ID, other Order IDs, tracking ID, courier, shop,
    province, city, district, weight, total quantity, ship-by date, and each item's product, variant, SKU
    and quantity (the items whole when the label lists another number of them). Each saved order is
    paired with its label by the page it starts on, so an Order ID an older build read wrong is one more
    field (*Order ID: 580000000000000009 → 580000000000000001*) ([D-APP-61](../decisions/date-files.md)).
  - *1 unknown courier logo ▸*: a logo the rules do not know; its orders keep their saved
    courier. **Name** asks about each with the [logo prompt](new-batch.md#the-logo-prompt), **New courier**
    too, the label page shown with the logo boxed ([D-APP-53](../decisions/date-files.md),
    [D-UI-51](../decisions/ui-screens.md)). It checks no date: each date that
    carries an answered one says so (*1 courier logo named: check again*), and its **Check**, or **Check
    all**, reads it with the answer ([D-APP-63](../decisions/date-files.md)).
  - *2 pages read differently now ▸*: pages that read otherwise than they were saved, one line each;
    **Fix** leaves them as saved:
    - a page that starts no saved order but reads as one now: *labels_1.pdf, page 9 · Now reads as order
      580000000000000005, in no output PDF* (to print by hand), or *…, printed with order …* when the
      pages of a saved order hold it;
    - a saved order whose page reads as no order of its own now: *580000000000000003 · Its page now reads
      as a packing list* (or *a label with no Order ID*, *a page of another order*, *part of order …*, *a
      left-out copy of order …*), or *Its page no longer reads as a label* (or *as an order*).
  - *2 warnings ▸*: saved values that open but do not make sense, one line each by order: extra
    spaces in a text (at an end, two together, a tab or line break; any space in a tracking ID), a courier
    not in the parse rules, a shop in no account, no items, an item of quantity 0, pages not in the input PDF,
    weight 0 g. Those the labels give are among the orders that differ, which **Fix** writes; the rest
    are only listed.
  - *Data in an older format ▸*, unfolded *Saved in format 3.2. Fix updates it.*: its `day.toml` is of 3.x and
    is not read;
    **Fix** migrates it as **Migrate** at the start does, its stored inputs read for what 3.x never held
    ([start](start.md#older-dates)).
  - *No batch*, *All PDFs deleted*: nothing to read.
  - *Changed outside the app: label-pages.csv. Open this date on the Day screen to see what is wrong.*: the date is
    damaged, or `label-pages.csv`, `order-contents.csv` or `problems.toml` is missing; its Day screen names the file ([Day](day.md)).
  - *Input PDF missing: `<file>`*, or another reason the labels could not be read, in red: *labels_1.pdf
    has 18 pages, but had 20 when it was saved, so its labels cannot be read.*, or *D:\…\1 Input 01
    2365f9d158e9.pdf is damaged and cannot be read as a PDF.*
- **Fix** on a date, and **Fix all** in the foot (all of them), ask first: *Fix Mon, 23 Nov?* (or *Fix 3
  dates?*) — *PDF info will be updated. Output PDFs will stay the same. Note: This may also break existing info.* [Fix] [Cancel]. It writes each value found
  into the page's row, and every row keeps its batch, group, output page and part
  ([21](../workflow/05-after-save.md#21-check-and-fix)); the dialog says *Fixing: Mon, 23 Nov, 1 of 3*; then
  the date is checked again. What stops it is named on its row, with nothing written: an input missing or
  of another page count, or a missing date file; files written that do not read say *Not fixed, and nothing
  was changed.* and why. **Check all**, **Check**, **Name** and every **Fix**
  are off while a check, a fix or a naming runs; during a check their tooltip is *Not available while checking*. With
  no date saved, **Check all** is off: *There are no saved dates yet*. No date is read that the owner did not press **Check**,
  **Check all** or **Fix** for. Closing the page during **Fix all** leaves the dates after the one being fixed.
- **The foot** stays in view while there is something to fix: *3 dates to fix* and **Fix all**.
- The results last while the page is open; nothing about them is stored.
- In read-only mode the page checks, but offers no **Fix**.
