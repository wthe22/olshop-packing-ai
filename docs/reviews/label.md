# LABEL: the owner's feedback

The owner's findings on reading labels and slips, couriers, label groups and the summary PDF. Open items
only; see [README](README.md).

## R-LABEL-21 — Summary, Day summary and Stats: what counts orders, and what counts labels

A label can hold two orders ([D-LABEL-37](../software-design/decisions/label.md)). The Day, Sort, Cleanup and Search screens count
labels. Summary, Day summary, Stats and their PDFs count the same labels and call them *orders*, so a batch of 129 orders on 128
labels says *128 orders*.

**The owner's words** (2027-01-01), to *labels* on every screen: *"everything is okay except for stats/summary. i find it weird to
see them fully in terms of labels"*; then *"but some part of stats/summary should use labels tho, since the it only make sense to do
so. draft me the parts that needs to change"*.

**The draft, waiting for the owner's yes** (pictures in `tmp/look-two-orders/`, 6 to 8): *orders* is what was sold, *labels* what is
printed, packed and handed over. A label of two orders is 2 orders and 1 label.

| Part | Counts |
|---|---|
| The figures on top, Accounts, *Orders per day* (chart, table, tooltip) | orders |
| Couriers, Inputs, batches and groups, Order contents (its head loses *(orders per content)*) | labels |
| Items, Pick summary | units |

The same in the PDFs: *49 labels · 2 pages left out*, *54 labels · 57 units*, and a batch's line *129 orders · 156 units · 4 groups*.
No stored field is added: `shops[].order_count` of `summary.toml` counts orders, every other count labels, as now.

**Also the owner's to say:** *129 orders* beside *128 labels* is not explained on the screen; *on 128 labels* could stand under the
orders, only where the two differ.
