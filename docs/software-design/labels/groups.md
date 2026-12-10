# Label groups and group PDFs

## The plan

- A batch is sorted by the **sort rule** chosen for it ([rules file](../rules-file/README.md)). Each of its
  **label group rules**, in file order, takes the orders its `filter` matches **from what is left** after
  the groups before it; a rule with no `filter` takes every order left, so it must be last.
- **The rest**: when the last rule has a filter, or is skipped for this batch, the orders left form one
  more group, code `?`, name *Uncategorised*.
- A group that takes no order gets no file.
- A sort rule whose only group has no filter puts every order into one group PDF; the Sort rules and Plan
  screens then say *No groups yet: all orders go into one PDF* ([D-UI-4](../decisions/ui.md)).

## A group PDF

- **Order contents**: inside a group PDF, orders with the same **order content** — their lines as
  (product name, variation, quantity, Seller SKU), sorted — are consecutive ([D-APP-20](../decisions/app-features.md),
  [D-LABEL-15](../decisions/label.md)) when the label order keeps them so, as the legacy order does. The printed
  `Qty Total` is kept with the order ([files](../data/files.md)); the Seller SKU is part of the content, so
  it splits one.
- **Label order**: the orders are sorted by the group's label order, or the rule's when the group has none
  ([D-RULES-9](../decisions/rules.md)): the first field decides, each next one orders what the ones before
  left tied, an order with no value for a field after those with one, in either direction. An item field
  compares an order's items one by one in its content's order; text compares with upper and lower case the
  same. `order_content` compares the content as text in line order, name first (upper case before lower
  case; a quantity compares as a number). Orders still tied keep their **reading position**: the input's
  place in the batch, then the page. The read order, no field, keeps that position alone; a rule saved
  before v0.10 with no label order uses the **legacy order**, `["content_orders desc", "order_content
  asc"]`: the orders of the same content, most first, then the content as text
  ([D-RULES-10](../decisions/rules.md)).
- **Runs**: the orders next to each other with the same content are one run. A field of the order (*Ship
  by*, *Courier*, …) may split one content into several runs.
- **Pages**: every page of each order's written copy, unchanged and in its order.
- The screens list a group's runs in printing order; the [summary PDF](summary-pdf.md#the-group-pages)
  numbers them in their group, `A-1`, `A-2`, … ([D-LABEL-19](../decisions/summaries.md)).

## File names

- **Group PDF**: `{batch}-{code} {name} x{count}.pdf`, e.g. `2-A Sepatu x88.pdf`; `count` is the group's
  orders. **Summary PDF**: `{batch} Summary.pdf` ([summary PDF](summary-pdf.md)). **Reprint**:
  `Reprint {n} x{count}.pdf` ([reprint](../app/reprint.md#reprint)).
- A suggested name follows the default file-name rule ([data](../data/README.md#types-versions-and-names)):
  `Spion & Knalpot` gives `2-B Spion Knalpot x35.pdf`. The batch number in front makes *sort by name*
  printing order. The rest group `?` has no code in its name, since Windows does not allow `?`:
  `2 Uncategorised x12.pdf`.
- The owner may change a group PDF's name on the Plan screen; it must be a valid Windows file name and unique
  in the batch (upper and lower case count as the same).

## The already-saved guard

An order saved in a live batch of the same date, of any account, is left out of a new batch, all its copies
listed as left out with the batch that saved it, and listed in a warning with its tracking ID, batch,
group and time ([03 Plan](../workflow/03-plan.md#7-orders-already-saved)).
