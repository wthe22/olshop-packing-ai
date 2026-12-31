# Sort rule filters: the draft

**Nothing is left to answer here. [Q3](#questions) waits for the rework of the Sort rules screen.** For v0.14, not
built. The
design in force is [the filter language](../software-design/rules-file/conditions.md).

## In short

| | Today | The draft |
|---|---|---|
| A condition | `courier equals "jnt"` | `courier == "jnt"` |
| No value | `courier is_empty` | `courier == ""` |
| On an item | `name contains "spion"` | `items.any(name.contains("spion"))` |
| Only | cannot be said | `items.all(name.contains("sepatu"))` |
| The same item | cannot be said | `items.all(name.contains("sepatu") and variant.contains("hitam"))` |

- `items.all( … )`: every item of the order passes. `items.any( … )`: at least one item passes. Conditions inside
  one pair of brackets are about the same item, and an item's fields stand only there.
- Every saved filter is rewritten once by the **Migrate** the start already asks. Every order still goes to the
  group it goes to today. To take the orders of several items, the owner then writes the groups again.
- `sort_rule_syntax = 2` in `config.toml` and in each date says how its rules are written. It is one whole number.
  Today's words are 1, which no file names: the files of today have no such line. In the new format the line
  must stand there; a file without it has a mistake.
- The boxes of Sort rules get a way to say *every item* and *the same item*. They are drawn again with the screen,
  which is reworked for v0.14 too ([Q3](#questions)). Search stays as today.
- Not picked: a kind of item given a name once in a rule, and groups that name it. It saves writing one condition
  in three groups, and adds a second list to keep in every rule:
  `Sepatu hitam = name.contains("sepatu") and variant.contains("hitam")`, then a group's filter `only "Sepatu hitam"`.

## Questions

**Waits for the screen's rework. Q3. How the boxes say it.** In the boxes of today, *Product name contains spion*
is a row on its own and means at least one item. Whether such a row stays, or every row on an item's field stands
in a box *Every item* or *Any item*, is drawn with the Sort rules screen for v0.14. No saved text depends on it.

## The files

### What a `filter` holds

```
An order's fields   courier   order_id   tracking_id   account   shop   address   ship_by
                    total_quantity   distinct_items
An item's fields    name   display_name   variant   sku   quantity
                    only inside items.all( … ) or items.any( … )

Text                ==   !=   .contains("…")   .starts_with("…")          no value: == ""
Number, date        ==   !=   <   <=   >   >=                             a date: "2026-12-31"
Items               items.all( … )   the order has items, and every one passes
                    items.any( … )   at least one item passes
Joined by           and   or   not   ( )                a comparison is read whole, then not, then and, then or
```

That is all of it, and it is strict:

- A field comes first and its value after it: a text in quotes, a whole number, or a date in quotes.
- Whatever the list does not hold is a mistake in red; the app never guesses what was meant. So a filter reads
  one way only, and a later version can give a new word a meaning without changing a saved filter.
- Nothing is in it for a need that is not there yet. A filter does not add up the quantity of the items that
  pass: "two or more sepatu in all, of several variants, in an order that holds something else too" cannot be
  said, which is at most 47 of the owner's 31,639 orders. The owner: "i think it's out of scope for now".
- `variant`, `sku` and `quantity` replace today's `variation`, `seller_sku` and `line_quantity`, in a filter and
  in a label order (`order_by`) alike.
- What a comparison means stays as today: upper and lower case are the same, the spaces of a product name and of
  a Seller SKU are ignored, `courier ==` compares the courier's ID and `courier.contains` its name.
- One change of meaning: `!=` is the exact opposite of `==` for every field, so `ship_by != "…"` also takes an
  order with no ship-by date. Today it does not; no saved filter names `ship_by`.

The rest of today's words:

| Today | The draft |
|---|---|
| `courier contains "J&T"` | `courier.contains("J&T")` |
| `tracking_id starts_with "JY"` | `tracking_id.starts_with("JY")` |
| `not tracking_id is_empty` | `tracking_id != ""` |
| `total_quantity = 1` | `total_quantity == 1` |
| `ship_by < "2026-10-08"` | the same |

### `config.toml`

Each filter of a rule: today, as **Migrate** writes it, and as the owner may write it again afterwards.

```
A    today           courier is_empty or courier equals "gojek"
     after Migrate   courier == "" or courier == "gojek"

SH   today           distinct_items = 1 and name contains "sepatu" and (variation is_empty or variation contains "hitam")
     after Migrate   distinct_items == 1 and items.any(name.contains("sepatu")) and items.any(variant == "" or variant.contains("hitam"))
     written again   items.all(name.contains("sepatu") and (variant == "" or variant.contains("hitam")))

SP   today           distinct_items = 1 and name contains "sepatu"
     after Migrate   distinct_items == 1 and items.any(name.contains("sepatu"))
     written again   items.all(name.contains("sepatu") and variant.contains("pink"))

SC   written again   items.all(name.contains("sepatu"))
                     a new group, every other order of only sepatu: several colours, or a colour no group names

M    today           name contains "spion" or name contains "knalpot"
     after Migrate   items.any(name.contains("spion") or name.contains("knalpot"))
```

- **After Migrate** only `schema`, the new line `sort_rule_syntax`, the filters and the three names in a label
  order change; every other line, the comments and the order of the file stay.
- **Written again** is what the owner types on Sort rules to take the orders of several items out of *Lainnya*; a
  single sepatu of a colour no group names then goes from *SP* to *SC*. In the owner's 53 dates, 322 of 31,639
  orders (1%) have two or more items; 173 of them hold only sepatu, and all 173 were printed in the group with no
  filter.

The file as **Migrate** writes it:

```toml
schema = "3.0"
sort_rule_syntax = 2

[[accounts]]
name = "Toko Alfa"
shops = ["Toko Alfa", "Toko Alfa Official"]

[[sort_rules]]
name = "harian"
order_by = ["total_quantity desc", "order_content asc", "courier asc"]

[[sort_rules.groups]]
code = "A"
name = "Kurir khusus"
filter = 'courier == "" or courier == "gojek"'
order_by = ["courier asc", "total_quantity desc"]

[[sort_rules.groups]]
code = "SH"
name = "Sepatu Hitam"
filter = 'distinct_items == 1 and items.any(name.contains("sepatu")) and items.any(variant == "" or variant.contains("hitam"))'

[[sort_rules.groups]]
code = "SP"
name = "Sepatu Pink"
filter = 'distinct_items == 1 and items.any(name.contains("sepatu"))'

[[sort_rules.groups]]
code = "M"
name = "Spion & Knalpot"
filter = 'items.any(name.contains("spion") or name.contains("knalpot"))'

[[sort_rules.groups]]
code = "Z"
name = "Lainnya"
```

**The hardest case to come:** two types of sepatu, two colours each, and shops that list them differently. A
group like this one takes the place of *SH*. Toko Alfa writes the type in the product name and leaves the variant
empty for hitam, as today; Toko Beta puts all under one product and writes type and colour in the variant. A
filter may run over several lines, as today.

```toml
[[sort_rules.groups]]
code = "SSH"
name = "Samping Hitam"
filter = '''
(account == "Toko Alfa" and items.all(name.contains("sepatu") and name.contains("samping")
  and (variant == "" or variant.contains("hitam"))))
or
(account == "Toko Beta" and items.all(name.contains("sepatu") and variant.contains("samping")
  and variant.contains("hitam")))
'''
```

The type is looked for where that account writes it. A product name that holds both types (*Sepatu Samping /
Berdiri*) would pass a filter that looks for *samping* in the name, whichever type the variant says.

### `day.toml`

A date keeps a copy of each rule a batch used. The copy is rewritten the same way; nothing else of the date
changes.

| Line | Today (format 4.0) | After Migrate (format 4.1) |
|---|---|---|
| `schema` | `"4.0"` | `"4.1"` |
| `sort_rule_syntax` | no such line | `2` |
| `[[sort_rules.1.groups]]` `filter` | `'name contains "sepatu"'` | `'items.any(name.contains("sepatu"))'` |
| `[sort_rules.1]` `order_by` | `["ship_by asc", "variation asc"]` | `["ship_by asc", "variant asc"]` |

## Cases

### The first start after the update

```
Start Packing
 │
 ├─ config.toml or a date is in today's format ──► the card of today: Some files are in an older format
 │    │
 │    ├─ Migrate ──► every saved filter rewritten, the old config.toml kept as config 2.0.toml ──► saved
 │    │    │         today: the same card and the same press, as at the update to 0.11
 │    │    │         costs: one press, and a wait while the dates are written again
 │    │    │         asked for by: "i dont like <attr> <op> <value> its hard to check"
 │    │    └─ a date that is damaged, or that another PC is writing ──► stays as it is, named on the card (as today)
 │    │
 │    └─ Open in Read-only ──► the rules show in the new words, the dates as they are, nothing is written (as today)
 │
 ├─ a file names a higher sort_rule_syntax than this version knows (a later version wrote it)
 │         ──► refused: saved by a newer version, update the app (as today for a newer file)
 │         today: told by the file's schema alone; costs: one line more in two files
 │         asked for by: "the syntax itself needs to be versioned, maybe as sort_rule_syntax = N"
 │
 └─ every file is already in the new format ──► the Day screen
```

### Sort rules, a group's filter

The group *SH* in the boxes, today and written again. A sketch only: the screen is reworked for v0.14 and drawn
for the owner's look then ([Q3](#questions)).

```
TODAY                                    THE DRAFT
[SH] Sepatu Hitam                        [SH] Sepatu Hitam
All of these                             Every item
  Different items  =  1                    Product name  contains  sepatu
  Product name  contains  sepatu           Any of these
  Any of these                               Variant  is empty
    Variant  is empty                        Variant  contains  hitam
    Variant  contains  hitam
```

```
Open a group
 │
 ├─ Boxes
 │    └─ rows said to be about every item, or about the same item (Q3)
 │              ──► saved as items.all( … ) or items.any( … )
 │              today: cannot be said; a rule uses distinct_items = 1 in their place (231 of the 348 saved
 │                     filters)
 │              costs: one thing more to know in the boxes
 │              asked for by: "orders that contains only XXX, as long as all items is XXX", "per item case"
 │
 ├─ Text
 │    ├─ a filter made of the list under What a filter holds ──► Boxes shows it, Save ──► saved
 │    ├─ name, or another field of an item, outside items.all( ) and items.any( ) ──► a mistake in red
 │    ├─ courier, or another field of the order, inside them ──► a mistake in red
 │    ├─ the words of today (name contains "x", equals, is_empty, a single =) ──► a mistake in red
 │    ├─ courier == with a value that is no courier's ID ──► a mistake in red (as today)
 │    └─ anything else the list does not hold: a value before its field, two fields compared with each other,
 │       adding up the quantity of the items that pass ──► a mistake in red
 │
 └─ Edit file as text ──► the same mistakes, with their line and column (as today)
```

A mistake in red says what to type and greys **Save**, as today.

### Sort, the plan of a batch

```
Pick the rule
 │
 ├─ an order of one item ──► items.all and items.any say the same ──► its group, as today
 ├─ an order of several items ──► items.all: every one passes; items.any: one is enough ──► its group
 └─ an order whose packing list was not read, so it has no item
              ──► items.all and items.any are both false for it ──► the group it goes to today, with its
                  warning (as today)
```

### Day, an amend of the newest batch, and Check data's Fix

```
Amend ──► the rule of the same name as it is now; when the name is gone, the batch's own copy (as today)
Fix   ──► the batch's own copy (as today)
```

### Search

```
The boxes, as today
```

### A PC that still runs an older version

```
Open the data folder after Migrate ──► refused: the data folder does not open there, update the app
```

## To remember

- **The way a filter is written**, the list under [What a filter holds](#what-a-filter-holds): "i want to use
  .contains(), x and y", "it should be simpler, since this is only for rules, not a full blown language".
- **A way to say *every item* and *the same item* in the boxes**, drawn with the screen: "orders that contains only
  XXX, as long as all items is XXX", "then also per item case", "a item to .contains(A) and .contains (B)".
- **`sort_rule_syntax`**, one whole number in `config.toml` and in each date: "the syntax itself needs to be
  versioned, maybe as sort_rule_syntax = N. no minor since usually any changes will cause previous parser to scream
  error". A later change of the syntax raises it and leaves `schema` alone.
- **After Migrate, an older version shows nothing of this data folder.** Every PC is updated first. The card's
  note says so today: *Older versions may not be able to use them afterwards.* `config.toml`'s `schema` goes to 3.0
  this once, as an older version would pass over the new line and call every filter a mistake.
- **[D-APP-34](../software-design/decisions/versions.md) does not fit the syntax.** It gives a file's format
  two numbers, the second for a change an older version passes over. A filter cannot be passed over, so the syntax
  has one number.
- **[D-RULES-3](../software-design/decisions/rules.md) changes.** It made `is_empty` the way to say that a label
  named no courier, so that `equals` always took a courier's ID. The owner's words now: "its better to make it
  consistent. if its a string then just == """. So `courier == ""` says it. In the boxes the choice still reads *is
  unknown* (Courier, Tracking ID) or *is empty*.
- **The rule that each comparison on an item's field looks at the items on its own** ([filter
  language](../software-design/rules-file/conditions.md#item-level-fields)) is no longer a rule of the text: there
  it is written out, as `items.any( … )`. It was made for one comparison on one field, and does not fit two
  conditions on one item. Whether a row on its own in the boxes keeps it is drawn with the screen
  ([Q3](#questions)).
