# Steps 7–10: from orders to the plan

## 7. Orders already saved

- Every order whose Order ID is in a live batch of this date, of any account, (the files read in step 2) and
  whose every copy prints as saved (tracking ID, courier, page count) is taken out with all its copies, each
  listed as left out with the reason `saved_earlier` and that batch, and named under the file list. An
  amend leaves its own batch out of this set; the newest batch that holds the order is the one compared.
- Such an order with a copy that prints otherwise waits for the owner's pick, as a changed repeat does:
  **Keep batch 1's copy** leaves every copy out as `saved_earlier`; a copy picked is saved in this batch too
  ([D-UI-37](../decisions/ui-screens.md)).
- The orders taken out are one warning: tracking ID, batch, group and time.

**Stops:** every order of the batch was saved earlier: **Save batch** is refused, *Every order is left out, so there
is nothing to save.*

**Keeps:** I2 — no order is written by two live batches of a date with the same label.

**Check:** the guard is by Order ID, within one date. A cancelled order that the platform
reissues with the same Order ID on the same date would be left out as already saved.

## 8. Repeats

An order that still has two or more copies is a **repeat** ([duplicates](../app/duplicates.md)).

1. Count them (orders, extra copies, extra pages) and compare the copies by page fingerprint (*same* or
   *differs*).
2. Two inputs that hold the same orders, every copy printing the same, are each marked, with a warning;
   the second's copies are repeats ([Repeated orders](../ui/duplicates.md#a-file-printed-again)).
3. One copy of each repeat stays — the first in reading order when every copy prints the same, else the
   one the owner picks — or none, when the owner leaves the order out. The others are listed as left out
   with the reason `repeat` (`changed_copies` when no copy is kept).
4. Each order is rebuilt from its kept copy alone: its pages, item lines and `Qty Total` check, so a doubled
   sum never shows as a false mismatch.

**Keeps:** I2 — after this step no Order ID has more than one copy.

**Check:** is *keep the first copy* the right default?

## 9. The plan

The batch's **sort rule** gives the label group rules in file order ([groups](../labels/groups.md)).

1. `remaining` = every order, in reading position.
2. For each group rule in order, unless skipped for this batch: the orders of `remaining` that its filter
   matches are the group's and leave `remaining`. A rule with **no filter matches every order left**. A
   filter is true for an order by the [filter language](../rules-file/conditions.md): an item field is true
   when **one** of the order's lines matches; text ignores case. A group may take the orders of several
   accounts; `account` and `shop` filter by them ([D-RULES-6](../decisions/rules.md)).
3. What `remaining` holds at the end goes to the **rest**: the last rule when it has no filter (it has taken
   them already); else, or when that rule is skipped, a group `?` *Uncategorised*
   ([D-UI-1](../decisions/ui.md)).
4. A group that took **no** order is dropped: no file.
5. The owner may untick a group for this batch only, or pick another rule
   ([D-UI-50](../decisions/ui-screens.md)); every other change is made to the rule, on Sort rules. Every
   change repeats 1–4 on the whole plan; an untick touches neither `parser.toml` nor `config.toml`.

The [reminders](../ui/reminders.md) for the batch's date whose orders it holds are shown with the group each
order goes to; they stop nothing.

**Keeps:** I3 — an order is taken once, by the first group that matches it, and `remaining` is what the
rest takes: no order is in two groups and none is in none.

**Check:** the order of the groups decides where an order lands (first match wins).

## 10. Order contents and file names

- **Order content** of an order: its lines as (product name, variant, quantity, Seller SKU), sorted. Orders with the
  same order content are packed the same way ([D-APP-20](../decisions/app-features.md)). The
  printed `Qty Total` is stored with the order, not with its content ([D-LABEL-15](../decisions/label.md)).
- **Inside a group**, the orders are sorted by the group's label order, or the plan's when the group has
  none ([groups](../labels/groups.md#a-group-pdf), [D-RULES-9](../decisions/rules.md)); the read order, no
  field, keeps them as read. The legacy order, the orders of the same content, most first, then the content
  as text, name first, is the order every rule had before v0.10 ([D-RULES-10](../decisions/rules.md)).
  Orders still tied keep their reading position. Orders with the same content are consecutive in the legacy
  order; another order may put them apart, in runs. A run of one content carries no number.
- **Printing order** of the batch: group by group in plan order, order content by order content, order by
  order; an order's pages in their own order. It is the `output_page` of each row of `label-pages.csv` within its
  group ([files](../data/files.md#label-pagescsv)).
- **File names**: `{batch}-{code} {name} x{count}.pdf` by the default file-name rule; two outputs of a
  batch cannot share a name.

**Keeps:** I6 — the batch number is the highest live one in `day.toml` + 1.

**Check:**

- Two orders with the same name and variant but a different Seller SKU do not share one order content.
- In the legacy order, order contents of equal size are sorted as text, so a name in capitals sorts before
  one in lower case; a quantity compares as a number.
- Orders a label order leaves tied keep their reading position, whatever their content.
- A label order of several fields gives the same order as sorting by its last field first and then again
  by each field before it with a stable sort.
