# LABEL: the owner's feedback

The owner's findings on reading labels and slips, couriers, label groups and the summary PDF. Open items
only; see [README](README.md).

## R-LABEL-21 — Summary, Day summary and Stats count orders and labels

A label can hold two orders ([D-LABEL-37](../software-design/decisions/label.md)). The Day, Sort, Cleanup and Search screens count
labels. Summary, Day summary, Stats and their PDFs count the same labels and call them *orders*, so a batch of 129 orders on 128
labels says *128 orders*.

**What is asked:** a yes to the screens and to the new field in `summary.toml`. No question is open.

### In short

- Inputs and the head of each batch on Day summary say both: *129 orders · 128 labels*. What is sold says *orders*, what is printed,
  packed and handed over says *labels*.
- Only `summary.toml` changes: every place that holds `order_count` holds `label_count` too. `day.toml` has no count of orders or labels
  and stays as it is.
- No date is migrated, and nothing asks anything.
- The really different one not picked: `order_count` renamed to `label_count` where only labels are shown (couriers, groups, order
  contents). Fewer lines, but every saved date would have to be migrated for it.

### The screens (pictures 9 and 10 in `tmp/look-two-orders/`; Stats is picture 8)

| Part | Counts |
|---|---|
| The figures on top, Accounts, *Orders per day* (chart, table, tooltip) | orders |
| Inputs (each file, each batch's row, the total), the head of each batch on Day summary | orders and labels |
| Couriers, the groups, Order contents (its head loses *(orders per content)*) | labels |
| Items, Pick summary | units |

The PDFs say what their screens say: the line on top *129 orders · 156 units · 4 groups*, a batch's head on the Day summary *129 orders ·
128 labels · 156 units*, a file's line *50 orders · 49 labels*.

### `summary.toml`, filled in

A part of batch 3: two of its four input PDFs, one of its three shops. One label of the first PDF holds two orders. The most on record is two
such labels on a date.

```toml
schema = "1.1"                  # 1.0 today

[batches.3.inputs.1]
order_count = 50                # 49 today: the labels
label_count = 49                # new
shops = ["Toko Alfa"]

[batches.3.inputs.2]            # no label of two orders: the two are the same
order_count = 43
label_count = 43                # new
shops = ["Toko Alfa", "Toko Alfa Jaya"]

[[batches.3.shops]]
shop = "Toko Alfa"
order_count = 72
label_count = 71                # new

[[batches.3.shops.couriers]]
courier_code = "jnt-express"
order_count = 48
label_count = 47                # new

[[batches.3.shops.groups]]
code = "A"
name = "Sepatu"
order_count = 33
label_count = 32                # new

[[batches.3.shops.groups.order_contents]]
content_id = 1
order_count = 31
label_count = 31                # new
first_output_page = 1

[[batches.3.shops.groups.order_contents]]
content_id = 3                  # the label of two orders
order_count = 2
label_count = 1                 # new
first_output_page = 54
```

### Cases

| Case | Ends in |
|---|---|
| A date saved before this, no label of two orders | Its file stays as it is. It has no `label_count`, which is read as the same number as `order_count` |
| One of the 4 labels of two orders saved before | **Check all**, then **Fix** on Check data adds the second Order ID, as now; the counts are written again with it |
| `summary.toml` missing | A warning, as now; counted from the other files |
| An order has a label of its own beside the label of two orders, saved with **Save anyway** (never in 31,683 labels) | Each label counts its own orders: 3 orders on 2 labels |
| An order saved in two batches of a date (never in the saved dates) | As now: Day summary's top counts it once, each batch's head and Stats count it in both |

### To remember

None: no new outcome, state or choice. One new field, `label_count`, for *"to keep order and label count"*.
