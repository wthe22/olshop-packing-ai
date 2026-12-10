# Decisions: the summary PDF and the day summary

The LABEL scope's records about the printed summaries; the other LABEL records are in [label.md](label.md).
Where a record names a former question (`Q-…`), the owner accepted its default.

## D-LABEL-16 — The summary PDF reads facts, groups, picks

**Decision.** The summary PDF prints the facts pages first, then each group with its order contents (as the v0.1
packing list did), then the pick pages, each part from a new page (R-LABEL-2).

**Why.** The owner found the v0.1 order better: what the batch is, then what goes into each group PDF, then what
to take from stock.

**Applies to.** [summary PDF](../labels/summary-pdf.md).

## D-LABEL-19 — The summary PDF: one row everywhere, couriers by name

**Decision.** Every part of the summary PDF draws the same row: a bold key at the left, the text, the counts at
the right with their numbers under each other, a thin rule under it. The group pages number each order
content in its group, `A-1`, `A-2`, … (the group's code and the place). The facts pages list the orders per
courier by the courier's **name**, then the warnings, the inputs with the ledger, the sort rule and the
versions — not the group PDFs, which the group pages show, and not the instant orders' pickup codes, which
their labels carry. It replaces D-LABEL-18 (one layout in three count columns) and D-LABEL-8 (the pickup codes
on the facts page), and the rule of D-LABEL-15 that an order content has no number.

**Why.** The owner's words (2026-10-27): the group pages and the pick pages read far better than the first
page; the first page should take their spacing, name the couriers, and drop the groups and the instant
orders. The verifier reads each group's counts from its bar instead.

**Applies to.** [summary PDF](../labels/summary-pdf.md), [groups](../labels/groups.md#a-group-pdf),
[verification](../app/verification.md).

## D-LABEL-20 — The day summary: the batches as their Day cards

**Decision.** The day summary draws each live batch as its Day card shows it — a bar with the batch, its save
time and files, its orders and units; a row per group PDF with its orders and order contents (*3 contents*) —
then the orders per courier by name, and from a new page the day's pick pages. No Printed ticks, no reprints.
It replaces D-LABEL-17.

**Why.** The owner's words (2026-10-27): the Day screen already reads well, the PDF of the same facts read
worse; whether a group PDF is printed does not matter on this paper; *contents*, not *order contents*. The
reprints stay on the Day screen's *Reprints* card (Q-LABEL-12).

**Applies to.** [day summary](../labels/day-summary.md).

## D-LABEL-23 — The day summary: its inputs after the couriers, its order contents by most orders

**Decision.** After the couriers, the day summary lists each live batch's inputs and ledger as the summary
PDF's facts pages do, keyed by the batch's number (R-LABEL-11). After the pick pages it lists each order
content of the whole day once, over every batch and group, with its orders, most orders first; contents with
as many orders keep the one-line ones before the mixed ones (R-LABEL-10). The pick pages keep their order, by
display name. It replaces D-LABEL-22, under which the one-line contents came first, by item and quantity.

**Why.** The owner's words (2026-10-29): to know how many orders are one item, two items or mixed items, the
contents the most orders share read first, as in a group PDF; the day's paper should name its input PDFs as a
batch's summary does. The order contents list is long, so it is the last part.

**Applies to.** [day summary](../labels/day-summary.md).

## D-LABEL-31 — Each group says the order of its labels under its bar

**Decision.** On a batch's summary PDF (of every account, or of one), under each group's bar, one line says
how its labels are ordered: *Labels:* and the group's own label order, or the rule's when it has none, in the
words of the Plan screen (*Labels: Total quantity High to low, then by Product name A to Z*); no field reads
*Labels: Read order* ([D-RULES-10](rules.md)). The order is the one the batch was saved with, from the rule kept in its
`day.toml` ([D-RULES-9](rules.md)). The line is a little smaller than a row, without a rule under it, and
wraps when long; it is not repeated under a *(continued)* bar. The [Summary](../ui/summary.md) screen shows
the same line under each group's head, muted. The day summary's order contents and the summary of several
dates have none: their contents come from many groups.

**Why.** The owner asked (2026-12-08) to add the label order rule to the summary page and PDF, and chose a
line under each group over one line on the facts page, since a group may have its own order. The line is made
once, with the summary's parts, so the screen and the PDF say the same; its words are checked against the
window's in the tests. It holds no digit, so the verifier still reads each bar's counts (V6).

**The rule's own order (2026-12-09).** The owner's words: in the summary view the sort rule's label order
was not shown yet; show it, and make the part less plain. The Sort rule section says the rule's order under
its bar, in the same words and size (*Labels: Read order*), and a group with an order of its own says it
after its filter. On the screen the section is a table under *Group*, *Filter*, *Label order* (the owner's
words, later that day: name the column Label order), the rule's line under its head as a group's; a group
without a filter reads *Every order left* and one without its own order *As the rule*, both faint. Its words
hold no count, so V6 still finds each group bar's.

**Applies to.** [summary PDF › The group pages](../labels/summary-pdf.md#the-group-pages),
[Summary](../ui/summary.md).

## D-LABEL-32 — The pick pages are one table; the day summary's inputs stand under each batch

**Decision.** The pick pages of every summary PDF (a batch's, the day summary, the summary of several dates)
are one table across the page, as the [Summary](../ui/summary.md) screen shows the picks: under the bar the
heads *Units*, *Item* and *Variant*, then each pick, its units in bold, the item's name and its variation in
columns of their own; every row prints its item's name, with a rule under each row, as the screen has it
since [D-UI-31](ui-screens.md#d-ui-31--one-row-a-variation-names-its-item-on-every-row) (first an item's
name once over its variations and a rule under each item). A row that does not fit at the foot of a page
starts on the next one. The table replaces the
two columns of a page, whose narrow variation column broke a variation over two or three lines and printed
an item's name again at the head of the second column. The day summary's inputs stand under a line in bold
for each batch, *Batch 14 · 1 file*, its files and its ledger (plain) 4 mm in, as the Summary screen shows
them, a batch on one page when it fits; the batch's number no longer keys each row. And a summary PDF has
one key column, as wide as its widest key, so the texts of every part stand in line: a batch whose group
codes are longer no longer moves its names out of line with the other batches'.

**Why.** The owner's words (2026-12-09): the day summary PDF's layout breaks so badly, obviously the pick
summary; it is way too ugly, improve the layout too. The owner left the layout to the agent. The screen's
pick table already read well ([D-UI-28](ui-screens.md)), so the paper takes it.

**Applies to.** [summary PDF](../labels/summary-pdf.md), [day summary](../labels/day-summary.md),
[range summary PDF](../labels/range-summary.md).
