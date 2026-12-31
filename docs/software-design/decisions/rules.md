# Decisions: the rules file

Where a record names a former question (`Q-…`), the owner accepted its default.

## D-RULES-12 — From v0.14 a filter is written with `==`, `.contains()` and `items.all( … )`, under `sort_rule_syntax`

**Decision.** For v0.14, not built: until it is, the [filter language](../rules-file/conditions.md) of today and
D-RULES-3 hold. The whole of it, with the files and the cases, is the draft
[sort-rule-filter-draft.md](../../reviews/sort-rule-filter-draft.md).

- A comparison is `field == "…"`, `field != "…"`, `field.contains("…")` or `field.starts_with("…")`, joined by
  `and`, `or` and `not`. A text with no value is `""`; `equals` and `is_empty` go.
- An item's fields stand inside `items.all( … )`, every item of the order passes, or `items.any( … )`, at least
  one passes. The conditions inside one pair of brackets are about the same item.
- An item's fields are `name`, `display_name`, `variant`, `sku` and `quantity`, in a filter and in a label order
  alike: `variant`, `sku` and `quantity` replace `variation`, `seller_sku` and `line_quantity`.
- It is strict: a field comes first and its value after it, `!=` is the exact opposite of `==` for every field,
  and whatever the language does not hold is a mistake, never guessed at. Nothing is in it for a need that is not
  there yet.
- `sort_rule_syntax`, one whole number in `config.toml` and in each date's `day.toml`, names how their filters
  and label orders are written: 1 is today's words, which no file names, 2 is this, and a file of the new format
  must name it. A later change of the syntax raises it and leaves the files' `schema` alone.
- A filter does not add up the quantity of the items that pass: "two or more sepatu in all, of several variants,
  in an order that holds something else too" cannot be said.
- The Sort rules screen is reworked with it; how its boxes say *every item* and *the same item* is drawn then.

**Why.** The owner's words (2026-12-31, 2027-01-01): "it isnt robust enough to filter some items. e.g. "orders
that contains only XXX, as long as all items is XXX", then also per item case"; "i want to use .contains(), x and
y", "i dont like <attr> <op> <value> its hard to check", "i mean hard to check in code, not ui", "it should be
simpler, since this is only for rules, not a full blown language"; "its better to make it consistent. if its a
string then just == """; "is it also possible to like a item to .contains(A) and .contains (B)? i will need that
filter … depending on the shop's listing. not every shop has the same method of listing"; "the syntax itself needs
to be versioned, maybe as sort_rule_syntax = N. no minor since usually any changes will cause previous parser to
scream error"; "if there is == then why not != and the negation not? i mean it's pretty much a standard thing to
have"; "yes rename them, original one is totally ugly"; "the main focus is on building a robust expression syntax, a
solid foundation for the future, extensibility", "not that i need those weird programming-like features now, so
I'll leave it for the future to decide. now just improve it the best that we can, while not gambling on future
needs", "speculating i mean"; "this will be for next version, v0.14. ui would also
probably need to be reworked". In the owner's 53 dates, 322 of 31,639 orders have two or more items; 173 of them
hold only sepatu and were all printed in the group with no filter, as 231 of the 348 saved filters use
`distinct_items = 1` in place of *only*.

The agent's, shown in chat and in the draft, of which the owner said "okay i think this is decent for now": the
words `items.all` and `items.any`, an item's fields without a prefix, the rewrite of every saved filter by the
start's **Migrate**, `config.toml` 3.0 and `day.toml` 4.1. Adding up one kind of item's quantity
was asked about and left out, at most 47 of the 31,639 orders; the owner: "i have thought of some weird cases too
but i think it's out of scope for now. it needs a proper programming language for that".

**Changes.** D-RULES-3, when it is built: `courier == ""` says what `courier is_empty` says. [D-APP-34](versions.md)
does not fit the syntax: its second number is for a change an older version passes over, and a word of a filter
cannot be passed over.

**Applies to.** The draft, until v0.14 writes it into [config](../rules-file/config.md), the
[filter language](../rules-file/conditions.md), [files](../data/files.md), [start](../ui/start.md) and
[Sort rules](../ui/sort-rules.md).

## D-RULES-11 — An item's name is shown up to the first of the separators in `config.toml`

**Decision.** `item_name_separators` in `config.toml` lists the texts an item's name is cut at where it is
shown. Each is matched exactly as written, its spaces included; the one that comes first in the name cuts it.
A file without the key cuts at `" | "`. An empty list shows whole names. It is set on
[Shops](../ui/shops.md), *Item names*, or in the file. The orders keep the whole name, so a change shows at once on
old dates too.

**Why.** The owner's words (2026-12-21): "the item name separator, currently is |. i want it at config.toml";
"some shops have / some use | so i want it to be configurable"; "i most likely would want " | " and " / ", not
"|" only for separator. so 1/2 isnt mistaken as separator"; "by default i would use " | " only, as the current
rule". In the owner's data `" | "` cuts every name where `|` did (75 names, none changed).

**Changes.** [D-APP-74](reminders.md)'s point 2 puts a setting on the data into `app.toml`. This one goes into
`config.toml` at the owner's word: a sort rule's `display_name` reads the same cut.

**Applies to.** [config](../rules-file/config.md#item-names), [filter language](../rules-file/conditions.md#fields),
[Shops](../ui/shops.md), [Summary](../ui/summary.md), [summary PDF](../labels/summary-pdf.md).

## D-RULES-7 — The sort rule is chosen after reading; a plan changed for one batch is *Custom - Batch n*

**Decision.** The sort rule is chosen on the Sort screen, after the labels are read; choosing another one
builds the plan again. The rule of the data folder's newest batch is preselected, on whichever date it was
saved; a rule that is off is never preselected (D-RULES-5). A group unticked on the Sort screen (the one
change made there since [D-UI-50](ui-screens.md)) makes the plan *Custom - Batch 3* (the batch's number): it never changes `config.toml`, and the batch
is saved with its groups as they are under that name. No rule may take a name that starts with *Custom* and a
dash (*Custom - …*, *Custom-…*, spaces or not); *Custom Parts* or *Custom XXX - YYY* is a rule's name. A
*Custom* batch is not a rule used: the next batch preselects the rule of the newest batch saved under a rule's
name. It replaces D-RULES-1 (chosen on New batch, before reading) and the Sort screen's *Also add to the
sort rule*.

**Why.** The owner's words (2026-11-27): a rule chosen before reading cannot be changed once the counts show,
which makes no sense; a group changed for one batch must not edit the rule. Nothing new is stored to remember
the last choice: the newest batch already says it. The name *Custom - Batch n* is the owner's (2026-11-29), and
so is keeping only *Custom* with a dash for it (2026-11-29).

**Applies to.** [Sort › The sort rule](../ui/sort.md#the-sort-rule), [Sort rules](../ui/sort-rules.md).

## D-RULES-2 — A sort rule can be renamed; a saved batch keeps its snapshot

**Decision.** **Rename** changes the name in `config.toml` only. An amend uses the rule of the batch's
recorded name as it is now; when no rule has that name any more, the snapshot in the batch's `day.toml`.

**Why.** Q-RULES-2's default — the rename follows the batches, so an old batch can always be amended — needs a
rename to rewrite stored batches, and a saved batch is never rewritten. This gives the same outcome: nothing is
ever missing, and a renamed rule amends with the groups the batch had.

**Applies to.** [rules file](../rules-file/config.md#sort-rules), [Sort rules](../ui/sort-rules.md), [05 After the save](../workflow/05-after-save.md#18-amend-newest-live-batch-only).

## D-RULES-3 — `is_empty` takes the orders with no courier or no tracking ID

**Decision.** The filter language has `<text field> is_empty` (R-RULES-3). On screen it is *is unknown* for
Courier and Tracking ID, *is empty* for the other text fields, and takes no value. `courier equals` still takes a
courier's code only.

**Why.** An unnamed courier is stored empty, and an empty `equals` value is refused as the ID of no courier; a
word of its own reads plainly in the file and on screen.

**Applies to.** [Filter language](../rules-file/conditions.md), [Sort rules](../ui/sort-rules.md).

## D-RULES-4 — A typed courier is compared with the couriers' names, a picked one by code

**Decision.** `courier contains` and `courier starts_with` compare the courier's **name** in
`parser.toml` (the code when the rules no longer name it), so `courier contains "J&T"` takes J&T
Express and J&T Cargo; `courier equals` compares the **code** (R-RULES-4). On screen *equals* picks one courier
from the list by name and the other operators take typed text, in Sort rules, Search and the Sort screen's
one-off group alike.

**Why.** The owner's words: only *equals* needs the list; typing part of a name must find every courier of
that name. The names are what the owner sees everywhere; the code stays the one exact key.

**Applies to.** [Filter language](../rules-file/conditions.md#fields), [Sort rules](../ui/sort-rules.md),
[Search](../ui/search.md).

## D-RULES-5 — A sort rule can be switched off

**Decision.** A sort rule is **on** or **off** (R-RULES-6): `enabled = false` in `config.toml`,
no key when on. The Sort screen offers only the rules that are on; a rule that is off keeps its groups, can be
edited, renamed and deleted, and an amend of a batch saved with it still reads with it. At least one rule
is on: the only one cannot be switched off or deleted, and a file with every rule off fails its check.

**Why.** The owner asked for it: a rule not in use leaves the list of rules offered without being deleted, so it
can be switched on again as it was, and an old batch saved with it can still be amended.

**Applies to.** [rules file](../rules-file/config.md#sort-rules), [Sort rules](../ui/sort-rules.md),
[Sort › The sort rule](../ui/sort.md#the-sort-rule).

## D-RULES-6 — Account and shop are fields of the filter language

**Decision.** `account` and `shop` are text fields of the filter language (Q-RULES-3), so Search narrows to one
account or shop and a sort rule may take one account's orders. *Account equals* picks an account on the
screens; `shop is_empty` takes the orders whose label printed no sender.

**Why.** One language for Search and the sort rules, as for every other field; a second way to filter Search
would be more code for less.

**Applies to.** [filter language](../rules-file/conditions.md#fields), [Search](../ui/search.md).

## D-RULES-8 — `address` is a field of the filter language

**Decision.** `address` is an order-level text field: the receiver's province, city and district as the label
prints them, joined by `, `. Search finds orders by it, and a sort rule may use it like any other field.
The street address is not read or stored.

**Why.** The owner's choice (2026-12-01): searching by address with the area already stored needs no new
data and no migration.

**Applies to.** [filter language](../rules-file/conditions.md#fields), [Search](../ui/search.md).

## D-RULES-9 — A sort rule sets the order of the labels; a group may set its own

**Decision.** A sort rule has a **label order**: a chain of fields, each *ascending* or *descending*. The
first field orders the labels inside a group PDF; each next field orders only the labels the fields before
it left tied; labels still tied keep their reading position. Nothing else is added: the chain shown is the
whole order. A group may set a label order of its own, which replaces the rule's for that group; a group
without one, and the rest group `?`, use the rule's. The fields are the filter language's, *Orders of the
same content* (the orders of the group with that content) and *Order content* (the content as text, item by
item, each by name, variation, quantity, then Seller SKU; upper case before lower case; a quantity as a
number). No field at all is the **read order** ([D-RULES-10](#d-rules-10--no-label-order-is-the-read-order-older-data-gets-the-legacy-order-from-check-data)). A field of the order, such as *Ship
by* or *Courier*, may split the orders of one content apart: each run of one content is then a row of its
own on the screens and in the summary PDF (`A-1`, `A-2`, …). An order with no value for a field (no
courier, no ship-by date) comes after those with one, in either direction. An item field compares an
order's items one by one, in the order content's order; text compares with upper and lower case the same.

The editor shows the order as numbered rows, one field a row: *Sort by*, then *Then by*, the field, its
direction as a two-way switch (a number's *High to low* first), the row moved up or down or removed, and
**Then by** for one more. The label orders are changed on Sort rules only; the Sort screen no longer
changes them for one batch ([D-UI-50](ui-screens.md)). A saved batch keeps its label orders in its rule's
snapshot in `day.toml`, so an amend of a batch whose rule is gone sorts as it was saved. In both files the
order is written as text, `label_order = ["total_quantity desc", "name asc"]`; a file without the key is
D-RULES-10's.

**Why.** The owner's words (2026-12-08): sort a group's labels by total quantity descending, then different
items descending, then the item name ascending, the first the main sort and the next ones sub-sorts. The
owner's answers of the same day: set per group; with the order's fields too, not only the items'; kept in
the batch's snapshot; the rule's order the main one, a group's the override, both changeable for one batch
on the Sort screen. One sort compares the fields in turn, which gives the same order as sorting by the
last field first and again by each field before it with a stable sort, in one pass. The owner's words of
the same day, after seeing it: the editor was ugly; the order of before is the legacy order, and it could
not be built from the other fields. The owner's answers: ties after the chosen fields keep only their
reading position; the editor as rows.

**Applies to.** [config](../rules-file/config.md#sort-rules), [groups](../labels/groups.md#a-group-pdf),
[03 Plan](../workflow/03-plan.md#10-order-contents-and-file-names), [Sort rules](../ui/sort-rules.md),
[Sort](../ui/sort.md), [files](../data/files.md).

## D-RULES-10 — No label order is the read order; older data gets the legacy order from Check data

**Changed by [D-APP-71](date-files.md#d-app-71--a-date-is-six-files-fix-puts-values-right-and-never-what-was-printed):** the date files' migration writes the legacy order into a batch's rule with none, and `config.toml` 2.0's migration into a sort rule with none; every rule then has its order, so Check data no longer names or fixes one without.

**Decision.** A label order of no field is the **read order**: the labels print as they were read. The
editor allows it (its last row removed), shows *Read order: the labels print as they were read.* and
**Sort by** to add a field; a new sort rule and the built-in rule start with it. It is written
`label_order = []`, in `config.toml` and in a batch's rule in `day.toml`; every rule and batch saved from
v0.10 writes its order. The **legacy order**, the order of before v0.10, is *Orders of the same content*
high to low, then *Order content* A to Z. A sort rule or a saved batch whose file has no `label_order`
(written before v0.10) still prints in it. The [Check data](../ui/check-data.md) page names them, and **Fix**
writes the legacy order into them, so every file says its order; nothing is asked at start and no schema
changes. **Use legacy order** is gone, and no screen calls an order *Legacy order*: it reads in words.
v0.9 cannot open a date or a `config.toml` holding a read order, so every PC is updated together. It
replaces D-RULES-9's default and its migration at start.

**Why.** The owner's answers (2026-12-10): no label order named *Read order*, "basically no label
ordering"; remove **Use legacy order**; the legacy order added to older data by the Check data page "so all
data is consistent", not at start; v0.9 not opening a read order is fine with every PC updated together.

**Applies to.** [config](../rules-file/config.md#sort-rules), [groups](../labels/groups.md#a-group-pdf),
[Sort rules](../ui/sort-rules.md), [Sort](../ui/sort.md), [Check data](../ui/check-data.md),
[files](../data/files.md).
