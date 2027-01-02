# Sort rules

Edit the sort rules of `config.toml` ([rules file](../rules-file/README.md)) without typing the
filter language: each filter is made from boxes. A text view is there for typing a filter instead. On a big
screen it is a centred panel as wide as a group's widest boxes, so a group's buttons and **Save** stand by
them ([D-UI-45](../decisions/ui.md)).

```
┌ Sort rules ───────────────────────────────────────────────────────────────────────── × ┐
│ ┌─────────┬────────────────────┬────────────────────────┐                               │
│ │ default │ harian  last used  │ promo 11.11  disabled  │  + New rule                   │
│ └─────────┴────────────────────┴────────────────────────┘                               │
│ ┌────────────────────────────────────────────────────────────────────────────────────┐ │
│ │ (●━) Enabled  Can be picked for a new batch.                    [Rename]   [Delete] │ │
│ │ LABEL ORDER                                                                         │ │
│ │ 1 Sort by [Total quantity  ▾] (High to low|Low to high)  ↑ ↓ ×                      │ │
│ │ 2 Then by [Product name    ▾] (A to Z|Z to A)            ↑ ↓ ×                      │ │
│ │ + Then by                                                                           │ │
│ ├────────────────────────────────────────────────────────────────────────────────────┤ │
│ │ GROUPS  An order goes into the first group it matches.              IN BATCH 3      │ │
│ ├────────────────────────────────────────────────────────────────────────────────────┤ │
│ │ [A] [Sepatu          ] [Boxes|Text]  ↑ ↓ 🗑                                      130 │ │
│ │      [All of these ▾]  + Condition  + Condition group  + Item conditions            │ │
│ │      ┌──────────────────────────────────────────────────────────────────────┐       │ │
│ │      │ [Every item ▾] [matches all of these ▾]  + Condition  + Condit…  × │       │ │
│ │      │ [Product name ▾] [contains ▾] [sepatu           ] ×                  │       │ │
│ │      │ [Variant      ▾] [contains ▾] [hitam            ] ×                  │       │ │
│ │      └──────────────────────────────────────────────────────────────────────┘       │ │
│ │      [Total quantity ▾] [= ▾] [1  ] ×                                               │ │
│ │      [✓] Own label order                                                            │ │
│ │          1 Sort by [Ship by ▾] (Earliest first|Latest first)  ↑ ↓ ×                 │ │
│ │          + Then by                                                                  │ │
│ ├────────────────────────────────────────────────────────────────────────────────────┤ │
│ │ [B] [Spion & Knalpot ] [Boxes|Text]  ↑ ↓ 🗑                                       20 │ │
│ │      … (a box inside a box: [Any of these ▾] …)                                     │ │
│ ├────────────────────────────────────────────────────────────────────────────────────┤ │
│ │ [Z] [Lainnya         ]               ↑ ↓ 🗑                                      106 │ │
│ │      [✓] No filter: takes all other orders                                          │ │
│ │      [ ] Own label order  Same as the rule: Total quantity High to low, then by …   │ │
│ ├────────────────────────────────────────────────────────────────────────────────────┤ │
│ │ + New group                                                                         │ │
│ └────────────────────────────────────────────────────────────────────────────────────┘ │
│ Edit file as text                                 Unsaved changes  [Cancel]  [Save]    │
└────────────────────────────────────────────────────────────────────────────────────────┘
```

## The rules

- **The tabs** at the top are the rules of the file, in file order, side by side as Settings' theme
  choice; the rule shown is raised. The rule of the data folder's newest batch carries *last used*; a rule
  that is switched off carries *disabled* and its name is faint. **+ New rule** asks for a name in a line
  under the tabs and adds a rule with one group `Z Lainnya` and no filter, or, with **Copy this rule** ticked,
  a copy of the rule shown; a new rule and a copy start enabled. A name equal to another rule's, or one that starts with *Custom* and a dash
  (*Custom - Batch 3*, the name of a rule changed for one batch, [D-RULES-7](../decisions/rules.md)), is refused
  under the line; upper and lower case count as the same. *Custom Parts* is a name like any other.
- **Opened with a batch** (**Edit** beside the Sort screen's rule) the screen shows the batch's rule and the
  counts are its counts. Opened from **More** in the title bar it shows the rule the next batch preselects.
- **Another tab**, or **+ New rule**, while the rule shown has unsaved changes asks first: *Save the
  changes to the sort rule harian?* [Save] [Discard] [Cancel] ([leaving what is not saved](README.md#questions-waits-and-how-things-are-written)).

## The rule's card

The rule shown is one card: its head is the rule, its rows the groups.

- **The switch** in the head: **Enabled** — *Can be picked for a new batch.* — or **Disabled** — *Cannot be
  picked for a new batch.* The rule is picked on the Sort screen. The switch writes the file at once, and leaves
  the groups being edited as they are. The only enabled rule cannot be disabled, so a new batch always has one
  ([D-RULES-5](../decisions/rules.md)); its switch is greyed with the tooltip *This is the only enabled rule.
  Enable another one first.*, or, with no other rule, *This is the only rule. A new batch needs one.* In read-only
  mode the switch is greyed with that reason.
- **Rename** turns the head into the name, edited in place, with **Rename** and **Cancel** (Enter and
  Esc); the groups being edited stay. Saved batches keep the name they recorded, and an amend of one whose
  name is gone uses its snapshot ([D-RULES-2](../decisions/rules.md)).
- **Delete** asks first. The last rule cannot be deleted, nor the only enabled rule: the button
  is greyed with the switch's tooltip.
- **Label order**, under the head, is the order of the labels inside each group PDF of the rule, for the
  groups without one of their own ([D-RULES-9](../decisions/rules.md)): numbered rows, one field a row,
  *Sort by* then *Then by*, the field, and its direction as a two-way switch in the field's words: *High to
  low* / *Low to high* for a number, *A to Z* / *Z to A* for a text, *Earliest first* / *Latest first* for
  Ship by. **↑** and **↓** move a row (greyed at the ends), **×** takes it away, and **+ Then by** adds
  the first field not used yet. A field another row sorts by trades places with it, so each field is there
  once. The fields are *Orders of the same content*, *Order content* and the condition's. Labels still tied
  stay in the order read. With no row, the order is the **read order**
  ([D-RULES-10](../decisions/rules.md)): the line reads *Read order: the labels print as they were read.*
  and **+ Sort by** adds the first field. A new rule starts with the read order; a rule that had no label order before v0.10 has the legacy
  order, written in by the migration ([config](../rules-file/config.md#versions)).
- **The column head** reads *Group*, *An order goes into the first group it matches.*, and *In batch 3* over the
  counts while a draft is open. No draft → no counts.

## A group

- **A row** of the card is a group: its code (drawn as the blue group chip), its name (room for 40
  letters), **Boxes | Text** for its filter, then **↑ ↓** and **🗑** (asks first) right after it, in one
  column from group to group as the label order's rows have theirs, and at the right the count it takes in
  the open batch. The filter
  stands under the name, its boxes as wide as their rows, its text no wider than a line can be read in one
  glance (58 rem). The last
  group may have no filter: its tick **No filter: takes all other orders** replaces the filter, and it stays
  last: the arrow that would move another group past it is greyed with *The group with no filter stays last*.
  **+ New group** at the foot of the card adds one above it.
- **A box** says on its own line how its parts are joined: **All of these** (*and*), **Any of these** (*or*), **None of
  these** or **Not all of these**. It holds conditions and other boxes. What can be added to it stands on the same line:
  **+ Condition** adds a condition, **+ Condition group** a box with one condition to fill in, **+ Item conditions** a box
  about the order's items. **×** removes a condition or a box, and a box goes with its last condition. The outer box has
  no frame and no **×**; emptied, it is an error, *Add a condition.*
  Each × of a box stands in one column, and what is added gets the cursor in its value.
- **A box of item conditions** is about one and the same item. Its first list says which items of the order: **Every
  item**, **At least one item**, **No item** or **Not every item**. Once it holds two parts, a second list says how such an
  item matches them: **matches all of these** or **matches any of these**. Its conditions and the boxes inside it offer the
  fields of an item only, and it holds no other box of item conditions
  ([the items of an order](../rules-file/conditions.md#the-items-of-an-order)).
- **An item's field outside such a box** (*Product name contains sepatu* on its own) takes an order when at least one
  item has it, and *does not contain* when no item has it.
- **A condition** is one comparison, field · operator · value:
  - **Field**: of an item Product name (`name`), Display name, Variant, Seller SKU, Item quantity (`quantity`); of the
    order Total quantity, Different items (`distinct_items`), Courier, Account, Shop, Address, Order ID, Tracking ID,
    Ship by ([fields](../rules-file/conditions.md#fields)).
  - **Operator**: text — *contains*, *equals*, *starts with* and *is empty*, each with its opposite after it (*does not
    contain*, *does not equal*, *does not start with*, *is not empty*); on Courier and Tracking ID the last two read *is
    unknown* and *is known*. *Is empty* and its opposite take no value. Number and date — =, ≠, <, ≤, >, ≥.
  - **Value**: typed without quotes; a whole number for a number field; `2026-10-07` for Ship by, any other text
    refused with *Ship by needs a date typed as yyyy-mm-dd, for example 2026-12-31.* Courier
    *equals* is a list of the couriers by name, stored by code; Courier *contains* and *starts with* take
    typed text, matched against the couriers' names (`J&T` takes J&T Express and J&T Cargo,
    [D-RULES-4](../decisions/rules.md)). Switching between them carries the value over: a picked courier
    becomes its name, typed text picks the first courier whose name holds it. Account *equals* is a list of the
    accounts, *No account* last; an account the filter names and that is gone stands in the list too. A wrong value is red
    with the language's message.
- **A typed `not`** shows in the lists: on a text the opposite operator, on a number the opposite sign, on a box its
  opposite. A date `not` before or after one, and a `not` on an item's number outside a box of item conditions, have no
  opposite sign and show as a box *None of these* around the condition.
- **Own label order**, under the filter, gives the group a label order of its own, starting as the rule's,
  in the same rows under the tick; unticked, the line says the rule's in words: *Same as the rule: Total
  quantity High to low, then by …*, or *Same as the rule: Read order*.
- **Text** switches one group to its filter as text, checked while typing, a mistake said with its line and column
  ([the filter language](../rules-file/conditions.md#grammar)), with **Examples ▸** under it; **Boxes** switches
  back once the text has no mistake, greyed until then with *Fix the mistake in red first*. Every valid text can be
  shown as boxes: nested boxes of one kind merge (`a and (b and c)` is one *All of these* box with three
  rows).
- **Boxes and text agree**: the boxes come from the engine's parser and go back through its printer
  ([program](../app/program.md)). A filter changed in boxes is written in the printer's one-line form; one
  not changed keeps its text exactly, line breaks included.
- A rule whose only group has no filter shows **All orders go into one PDF** under the column head
  ([D-UI-4](../decisions/ui.md)).
- **A mistake** in the groups stands in red under the column head and names the group: *Group B has no condition.*,
  *Group B has no name.*, *Group Sepatu has no code. Type 1 to 3 letters or digits.*, *Two groups have the code X.*, *Two groups are named Sepatu.*, *The group code "ABCD" must
  be 1 to 3 letters or digits.*, *Group A: No courier has the ID "abc".*, *Group A:* and the mistake in its typed
  filter.

## The foot

The foot stays at the bottom of the screen, in view while the groups scroll.

- **Edit file as text** shows the whole of `config.toml` (comments included) for larger edits;
  the same checks apply, each said with its line and column in the file, and the foot's **Cancel** returns to the card. Unsaved changes of the card are asked
  about before the text opens, and a text typed and not saved before it is left.
- *Unsaved changes* shows once a group or the label order differs from the file. **Save** is possible only then, and only
  when every group is valid; greyed, its tooltip is *Nothing changed yet* or *Fix the mistake in red first*. It writes `config.toml`, comments kept, and the open draft's plan
  is rebuilt; per-batch changes on the Sort screen are kept where they still apply (a label order changed
  for the batch stays; one left as the rule's follows the rule). **Cancel** (and the
  **×**, a click beside the screen, `Esc`) closes the screen; unsaved changes are asked about first.
