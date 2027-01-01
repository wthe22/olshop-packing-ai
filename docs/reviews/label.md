# LABEL: the owner's feedback

The owner's findings on reading labels and slips, couriers, label groups and the summary PDF. Open items
only; see [README](README.md).

## R-LABEL-21 — One label for two orders

**The owner's words** (2027-01-01): *"i have another thing to add. a pdf with 2 order ids, because its 2 orders combined into a
single shipping. add this to sample cases"*, then *"but you have no way to know what items are in order 1 and order 2. so this is
a case that breaks current schema"*.

**Present.** The sample is `samples/cases/label - jnt-express JY two-order-ids pl-two-pages.pdf`
([the label](../business-process/02-data-sources.md)). It is read as one order under the first ID, with the items of both, and
nothing says that the second ID was dropped: Search finds nothing by it, a reminder for it is never found, and a label of
the second order alone would be packed too. In the owner's data 4 labels in 31,425 orders, none with three. The other
way round, one order on two labels, is in it twice, each time on another day with another courier.

**Wanted.** The label keeps every Order ID it prints; its items are the label's and are never split between its orders.

**The owner's answers** (2027-01-01): to whether it counts as one order or two, *"according to platform and correctness, this counts
as 2. but what should change?"*; then, on the first draft, *"the terms you use are so confusing"*, with a design of the owner's own:
*"main order id, which is always at the bottom of the page, fills order_id. then other listed order ids go to a new column, named
other_order_ids, which is a list of order ids, separated by + is ever there is any labels that have more than 2 order ids"*; *"its
continuation pages will list down whatever order id is written on that page"*; *"pages.csv should be renamed to label-pages.csv"*;
*"in the day page, N orders should just be renamed to N labels"*. On all 5 labels at hand the bottom Order ID is the first of the
two listed, and the next page prints that one alone.

**Waits for the owner's yes** to the draft drawn on that design, [two-orders-draft.md](two-orders-draft.md), and the answers to its
Q1 and Q2; nothing is built before it.
