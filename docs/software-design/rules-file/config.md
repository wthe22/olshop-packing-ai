# The config file: `config.toml`

The accounts, the sort rules and deleting old output PDFs ([D-APP-30](../decisions/app-features.md),
[D-APP-27](../decisions/accounts.md), [D-APP-57](../decisions/date-files.md)). In the data folder; see [the two files](README.md) for how it is
written, edited and checked. Its courier filters name the couriers of [`parser.toml`](parser.md).

## Schema

```
Root {
  schema: String // X.Y version, starts at 1.0
  delete_output_pdfs_after_days: Option<u16> // at least 1; missing: off
  accounts: List<Account> // in the order they were made; missing: none
  label_sort_rules: List<LabelSortRule> // missing: the built-in rule `default`
}

Account {
  name: String // 1–40 characters, a file name; unique, case ignored (accounts.md, Names)
  shops: List<String> // each in one account only
}

LabelSortRule {
  name: String // unique
  enabled: bool // default true; false: kept, not offered on the Plan screen; at least one rule is on
  label_order: LabelOrder // [] is the read order; no key (before v0.10): the legacy order ["content_orders desc", "order_content asc"]
  label_groups: List<LabelGroupRule>
}

LabelGroupRule {
  code: String // 1-3 letters or digits, unique in the rule
  name: String // unique in the rule
  filter: Option<String> // none: takes every order left; only the last group
  label_order: Option<LabelOrder> // none: the rule's
}

LabelOrder = List<String> // "field asc" or "field desc" ("field" alone: asc); at least one, each field once
```

## Deleting old output PDFs

```toml
delete_output_pdfs_after_days = 30
```

Each start deletes the output PDFs of the dates older than this many days; their input PDFs and orders
stay ([cleanup](../app/archive.md#cleaning-up)). Settings writes and removes it; 0 is an error at its
place. Missing: nothing is deleted on its own. The bundled copy has none.

## Accounts

```toml
[[accounts]]
name = "Toko Alfa"
shops = ["Toko Alfa", "Toko Alfa Official"]
```

The accounts screen and the shop prompt write them ([accounts](../app/accounts.md)); they are written
before the sort rules. The bundled copy lists none.

## Sort rules

```toml
[[label_sort_rules]]
name = "default"
label_order = ["total_quantity desc", "distinct_items desc", "name asc"]

[[label_sort_rules.label_groups]]
code = "A"
name = "Sepatu"
filter = 'name contains "sepatu"'
label_order = ["ship_by asc", "name asc"]

[[label_sort_rules.label_groups]]
code = "B"
name = "Spion & Knalpot"
filter = '''
not name contains "sepatu"
and (name contains "spion" or name contains "knalpot")
'''

[[label_sort_rules.label_groups]]
code = "Z"
name = "Lainnya"

[[label_sort_rules]]
name = "promo 11.11"
enabled = false

[[label_sort_rules.label_groups]]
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
  `order_content`, the content as text. A group's `label_order` replaces the rule's for that group. An
  empty list is the **read order**: the labels print as read ([D-RULES-10](../decisions/rules.md)). The app
  writes every rule's order, `[]` included. A rule without the key, written before v0.10, uses the
  **legacy order**, `["content_orders desc", "order_content asc"]`, until [Check data](../ui/check-data.md)
  writes it in. An unknown field, a word other than `asc` or `desc` or a field twice is an error at its
  place in the file.
- The bundled copy holds no rule. A config with none stands in with the built-in rule `default`: one group
  `Z Lainnya`, no filter, for every order. It is written into the file when the owner first edits the rules.
- **Which rule a batch uses** is chosen on the [Plan](../ui/plan.md#the-sort-rule) screen among the rules
  that are on; the rule of the data folder's newest batch, on whichever date, is preselected
  ([D-RULES-7](../decisions/rules.md)).
- **A rule that is off** (`enabled = false`) is kept with its groups and is not offered on the Plan screen; an
  amend of a batch saved with it still uses it. The Sort rules screen switches it; on is written as no key
  ([D-RULES-5](../decisions/rules.md)).
- **A saved batch keeps a snapshot** of its rule in its `day.toml`, so its outputs stay traceable
  whatever the file says later. An **amend** uses the rule of the same name as it is now, so a corrected
  filter applies; when no rule has that name any more, it uses the snapshot ([D-RULES-2](../decisions/rules.md)).
- **Rename** changes the name here only; old batches keep theirs in `day.toml`.
