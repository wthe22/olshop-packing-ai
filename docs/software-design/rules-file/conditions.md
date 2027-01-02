# Filter language

A label group's `filter` and a search are written in this language. It is for rules only: a field comes first and its
value after it, and whatever this page does not hold is a mistake, never guessed at
([D-RULES-12](../decisions/rules.md)).

## Examples

```
items.all(name.contains("sepatu"))
items.all(name.contains("sepatu") and name.contains("samping"))
items.all(name.contains("sepatu") and (variant == "" or variant.contains("hitam"))) and total_quantity == 1
items.any(name.contains("spion") or name.contains("knalpot"))
not items.any(name.contains("sepatu"))
items.any(display_name == "Spion Beat — Standard, honda" and quantity >= 2)
total_quantity == 1
tracking_id.starts_with("JY")
courier == "jnt-express"
courier.contains("J&T")
courier == ""
account == "Toko Alfa"
shop.contains("official")
ship_by < "2026-10-08"
```

## Grammar

```
filter     = or_expr
or_expr    = and_expr { "or" and_expr }
and_expr   = not_expr { "and" not_expr }
not_expr   = "not" not_expr | primary
primary    = "(" or_expr ")" | items | comparison
items      = "items" "." ( "all" | "any" ) "(" or_expr ")"
comparison = text_field ( "==" | "!=" ) string
           | text_field "." ( "contains" | "starts_with" ) "(" string ")"
           | number_field number_op integer
           | date_field number_op date
number_op  = "==" | "!=" | "<" | "<=" | ">" | ">="
string     = '"' { any character except '"' and '\' | '\"' | '\\' } '"'
integer    = digit { digit }
date       = '"' digit digit digit digit "-" digit digit "-" digit digit '"'
```

- A comparison is read whole, then `not`, then `and`, then `or`: `not a and b or c` = `((not a) and b) or c`.
- Keywords, field names and operators are case-insensitive. Spaces and line breaks are free.
- `!=` is the exact opposite of `==`, for every field. So `ship_by != "2026-10-08"` takes an order with no ship-by
  date too; `<`, `<=`, `>` and `>=` never take one.
- A text with no value is `""`: `courier == ""` takes the orders whose courier was not named, `tracking_id == ""`
  those with no tracking ID, `shop == ""` those whose label printed no sender.
- Text comparison ignores upper and lower case (`honda` = `HONDA`) and the spaces around the field's value. It
  does not ignore accents. On the product name and the Seller SKU it ignores every space, on both sides,
  so a name the instant label glued (`Standar |Penyangga`) matches as `Standar | Penyangga` does
  ([D-LABEL-30](../decisions/label.md)).
- `courier ==` and `courier !=` compare the courier's **code**, and their value must be a courier's code or `""`;
  `courier.contains` and `courier.starts_with` compare the courier's **name**, so `courier.contains("J&T")` takes
  J&T Express and J&T Cargo ([D-RULES-4](../decisions/rules.md)). A courier the rules no longer name is compared by
  its code.
- `order_id` is every Order ID of the label: a label of two orders passes when one of them does
  ([D-LABEL-37](../decisions/label.md)).
- `shop` compares the name read on the label, `account` the account that lists that shop now
  ([accounts](../app/accounts.md#the-account-of-an-order), [D-RULES-6](../decisions/rules.md)).
- A date is written year-month-day ([D-APP-21](../decisions/app-features.md)).
- Errors give line and column and say what to type, e.g.
  `line 2, column 5: After name, type one of these: ==, !=, .contains("…"), .starts_with("…").` Inside
  `config.toml` the line and column are those of the file, not of the filter text, and the group is named:
  `config.toml, line 24, column 25: Group A: Type the text in quotes, like name.contains("…")`

## The items of an order

An order has one or more items. An item's fields stand only inside `items.all( … )` or `items.any( … )`, and an
order's fields only outside them.

| Filter | Takes an order when |
|---|---|
| `items.all( … )` | it has items, and **every item** passes what is in the brackets |
| `items.any( … )` | **at least one item** passes what is in the brackets |
| `not items.any( … )` | no item passes |

- The conditions inside one pair of brackets are about **the same item**:
  `items.any(name.contains("sepatu") and quantity == 2)` takes an order with two of one sepatu;
  `items.any(name.contains("sepatu")) and items.any(quantity == 2)` also one with one sepatu and two of something else.
- `items.all` and `items.any` cannot be inside each other.
- A filter does not add up the quantity of the items that pass: *two or more sepatu in all, of several variants, in an
  order that holds something else too* cannot be said. `total_quantity` is of the whole order.

## Fields

| Field | Type | Of | Source | Value |
|---|---|---|---|---|
| `name` | text | item | slip | Full product name |
| `display_name` | text | item | — | Product name up to the first of [`item_name_separators`](config.md#item-names), trimmed; then ` — ` and the variant, which is left out when empty |
| `variant` | text | item | slip | The variant (empty for `Default`) |
| `sku` | text | item | slip | The Seller SKU; often empty |
| `quantity` | number | item | slip | Quantity of one item |
| `total_quantity` | number | order | slip | The units of the order: the sum of its items' quantities, on every slip (the Shopee-style slip prints no `Qty Total`; the printed total is only checked against this sum) |
| `distinct_items` | number | order | — | Number of different items of the order |
| `courier` | text | order | label | The courier's **code** in `parser.toml` (`jnt-express`) for `==` and `!=`, its **name** (`J&T Express`) for `.contains` and `.starts_with`; empty when no courier is named ([courier](../labels/courier.md)) |
| `order_id` | text | order | label | The Order IDs the label prints |
| `account` | text | order | label | The order's account: the one that lists the shop on its label now; `No account` when none does or the label has no sender |
| `shop` | text | order | label | The listed shop name found on the label, else the sender as read when no account lists it; empty when it printed no sender |
| `tracking_id` | text | order | label | The tracking ID (also the barcode and QR value) |
| `ship_by` | date | order | label | `ship_by_date` ([reading](../labels/reading.md)) |
| `address` | text | order | label | The receiver's province, city and district as printed, joined by `, ` (`JAWA BARAT, KOTA CONTOH`); empty when none is printed ([D-RULES-8](../decisions/rules.md)) |

A field not in this table is an error with line and column. A [label order](config.md#sort-rules) uses the same names.

## Versions of the language

`sort_rule_syntax`, one whole number in `config.toml` ([config](config.md#versions)) and in each date's `day.toml`
([files](../data/files.md#daytoml)), says how the filters and the label orders of that file are written. This page is
2. Syntax 1 is what v0.13.0-alpha.13 and older wrote, and no file names it. It is never run: a filter of it is rewritten in the
words of this page, by **Migrate** on disk and wherever else such a file is read in memory, and takes the same orders.

| Syntax 1 | Syntax 2 |
|---|---|
| `courier equals "jnt-express"` | `courier == "jnt-express"` |
| `courier is_empty` | `courier == ""` |
| `not courier is_empty` | `courier != ""` |
| `total_quantity = 1` | `total_quantity == 1` |
| `name contains "sepatu"` | `items.any(name.contains("sepatu"))` |
| `not name contains "sepatu"` | `not items.any(name.contains("sepatu"))` |
| `name contains "spion" or name contains "knalpot"` | `items.any(name.contains("spion") or name.contains("knalpot"))` |
| `name contains "sepatu" and variation contains "hitam"` | `items.any(name.contains("sepatu")) and items.any(variant.contains("hitam"))` |
| `ship_by != "2026-10-08"` | `(ship_by < "2026-10-08" or ship_by > "2026-10-08")` |
| `variation`, `seller_sku`, `line_quantity` | `variant`, `sku`, `quantity` |

A syntax above the one this version knows is of a newer version of the app: such a `config.toml` is not read, and such
a date opens for viewing only.

## How the app edits filters

The app shows a filter as rows of `field · operator · value` inside boxes, picked from lists, so the owner rarely types
([Sort rules](../ui/sort-rules.md#a-group)). For *equals* a courier is picked by name and stored by code, and an account
is picked from the accounts of `config.toml`; for *contains* and *starts with* part of a name is typed.
The text above is what is stored. Printing a filter always uses lowercase keywords, one space around
operators and parentheses only where needed, so the same filter always gives the same text.
