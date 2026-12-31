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

**The owner's answer** to whether it counts as one order or two (2027-01-01): *"according to platform and correctness, this counts
as 2. but what should change?"*

**Waits for the owner's yes** to the draft, [two-orders-draft.md](two-orders-draft.md), and the answer to its Q1; nothing is built
before it.
