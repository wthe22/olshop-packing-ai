# The config file: `config.toml`

The accounts, the sort rules and the separators of item names ([D-APP-30](../decisions/app-features.md),
[D-APP-27](../decisions/accounts.md)). In the data folder; see [the two files](README.md) for how it is
written, edited and checked. Its courier filters name the couriers of [`parser.toml`](parser.md).

## Schema

```
Root {
  schema: String // "3.0"
  sort_rule_syntax: u32 // 2: how each filter and order_by is written (conditions.md, Versions of the language)
  item_name_separators: List<String> // none of only spaces; missing: [" | "]
  accounts: List<Account> // in the order they were made; missing: none
  sort_rules: List<SortRule> // missing: the built-in rule `default`
}

Account {
  name: String // 1–40 characters, a file name; unique, case ignored (accounts.md, Names)
  shops: List<String> // each in one account only
}

SortRule {
  name: String // unique
  enabled: bool // default true; false: kept, not offered on the Sort screen; at least one rule is on
  order_by: LabelOrder // required; [] is the read order
  groups: List<GroupRule>
}

GroupRule {
  code: String // 1-3 letters or digits, unique in the rule
  name: String // unique in the rule
  filter: Option<String> // none: takes every order left; only the last group
  order_by: Option<LabelOrder> // none: the rule's
}

LabelOrder = List<String> // "field asc" or "field desc" ("field" alone: asc); each field once
```

The names are those of a batch's snapshot in `day.toml` ([files](../data/files.md#daytoml)).

## Item names

```toml
item_name_separators = [" | ", " / "]
```

An item's name is shown up to the first of these found in it, and trimmed: *Spion Beat | Kaca Spion Motor* is
*Spion Beat* ([D-RULES-11](../decisions/rules.md)). Each is matched as written, spaces included, so `" / "`
leaves *Baut 1/2* whole. An empty list shows whole names. A separator that is empty or only spaces is an error
at its place in the file.

- It holds for every place that shows short names: the Sort and Day screens, the summaries and their PDFs,
  Check data's list of items, and `display_name` in a [filter](conditions.md#fields) and a label order.
- The orders keep the whole name, so old dates follow a change too. Search and its CSV show whole names.
- [Shops](../ui/shops.md), *Item names*, writes the key at the top of the file, after `schema`.

## Accounts

```toml
[[accounts]]
name = "Toko Alfa"
shops = ["Toko Alfa", "Toko Alfa Official"]
```

The Shops page and the shop prompt write them ([accounts](../app/accounts.md)); they are written
before the sort rules. The bundled copy lists none.

## Sort rules

```toml
[[sort_rules]]
name = "default"
order_by = ["total_quantity desc", "distinct_items desc", "name asc"]

[[sort_rules.groups]]
code = "A"
name = "Sepatu"
filter = 'items.all(name.contains("sepatu"))'
order_by = ["ship_by asc", "name asc"]

[[sort_rules.groups]]
code = "B"
name = "Spion & Knalpot"
filter = '''
not items.any(name.contains("sepatu"))
and items.any(name.contains("spion") or name.contains("knalpot"))
'''

[[sort_rules.groups]]
code = "Z"
name = "Lainnya"

[[sort_rules]]
name = "promo 11.11"
enabled = false
order_by = []

[[sort_rules.groups]]
code = "Z"
name = "Lainnya"
```

- A sort rule's groups apply in file order; an order goes to the **first** group whose filter matches
  ([groups](../labels/groups.md)). `'…'` is a TOML literal string and `'''…'''` spans lines, so the
  filter's double quotes need no escaping.
- **The label order** sorts the labels inside each group PDF ([groups](../labels/groups.md#a-group-pdf),
  [D-RULES-9](../decisions/rules.md)): the first field decides, each next one orders what the ones before
  left tied, and orders still tied keep their reading position. Its fields are those of the [filter
  language](conditions.md#fields), `content_orders`, the orders of the group with the same content, and
  `order_content`, the content as text. A group's `order_by` replaces the rule's for that group. An
  empty list is the **read order**: the labels print as read ([D-RULES-10](../decisions/rules.md)). Every
  rule has its `order_by`, `[]` included: a rule without it is an error at its place (*The sort rule harian
  has no order_by line.*). An unknown field, a word other than `asc` or `desc` or a field twice is an error at
  its place in the file.
- The bundled copy holds no rule. A config with none stands in with the built-in rule `default`: one group
  `Z Lainnya`, no filter, for every order. It is written into the file when the owner first edits the rules.
- **Which rule a batch uses** is chosen on the [Sort](../ui/sort.md#the-sort-rule) screen among the rules
  that are on; the rule of the data folder's newest batch, on whichever date, is preselected
  ([D-RULES-7](../decisions/rules.md)).
- **A rule that is off** (`enabled = false`) is kept with its groups and is not offered on the Sort screen; an
  amend of a batch saved with it still uses it. The Sort rules screen switches it; on is written as no key
  ([D-RULES-5](../decisions/rules.md)).
- **A saved batch keeps a snapshot** of its rule in its `day.toml`, so its outputs stay traceable
  whatever the file says later. An **amend** uses the rule of the same name as it is now, so a corrected
  filter applies; when no rule has that name any more, it uses the snapshot ([D-RULES-2](../decisions/rules.md)).
- **Rename** changes the name here only; old batches keep theirs in `day.toml`.

## Versions

The file begins with two lines:

```toml
schema = "3.0"
sort_rule_syntax = 2
```

A file of 3.x is read whatever its minor: a key this copy does not know is passed over
([D-APP-34](../decisions/versions.md)). `sort_rule_syntax` names how its filters and label orders are written
([filter language](conditions.md#versions-of-the-language)), and a later change of that language raises it alone
([D-RULES-12](../decisions/rules.md)). A file without the line has a mistake, *The line sort_rule_syntax = 2 is missing.
Add it under schema.*; a number above 2 is refused as saved by a newer version of the app, as a schema of 4.0 is.

| Format | Saved by | Differs in |
|---|---|---|
| 2.x | v0.11.0-alpha.4 to v0.13.0-alpha.13 | its filters and label orders are written in syntax 1 |
| 1.x | v0.11.0-alpha.3 and older | the same, and the sort rules' parts are named `label_sort_rules`, `label_groups` and `label_order` ([D-APP-71](../decisions/date-files.md#d-app-71--a-date-is-six-files-fix-puts-values-right-and-never-what-was-printed)) |

- A file of either is read as its 3.0 form in memory, so every screen works. An edit of it is refused: *config.toml is
  of format 2.0: Packing migrates it when it starts.*
- It is migrated at start, asked first with `parser.toml` and the dates of an older schema
  ([start](../ui/start.md#older-dates)), after `parser.toml`, whose couriers its filters name. The old file is
  kept beside it as `config 2.0.toml` (`config 2.0 (2).toml`, … when that name is taken; never overwritten),
  and the 3.0 file is written with its accounts, comments and lines as they were: only the first two lines, each
  filter and the three renamed fields of a label order change. A filter of several lines becomes one line.
- From 1.x, the parts of the sort rules get their names of today too, and a rule
  with no label order gets the legacy order, `["content_orders desc", "order_content asc"]`
  ([D-RULES-10](../decisions/rules.md)). Its `delete_output_pdfs_after_days` moves to
  [`app.toml`](../data/README.md#apptoml), which is written first, so a stop between the two loses nothing;
  until then a 1.x file's number is the one used. An `app.toml` that cannot take it leaves `config.toml` as
  it is, with the reason.
- One that cannot be converted, or whose 3.0 form fails a check, stays as it is; New batch shows it as a
  rules fault, *config.toml 2.0 could not be migrated: …* and the reason.
- A `delete_output_pdfs_after_days` in a file of 2.x or 3.x (v0.11.0-alpha.4 to alpha.9 wrote it there) is a key this
  version does not know: kept, not used, and named in Settings
  ([Unknown settings](../ui/settings.md)). The setting is off until it is turned on again.
