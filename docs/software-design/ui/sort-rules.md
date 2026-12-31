# Sort rules

Edit the sort rules of `config.toml` ([rules file](../rules-file/README.md)) without typing the
filter language: each filter is made from boxes. A text view is there for typing a filter instead. On a big
screen it is a centred panel as wide as a group's widest boxes, so a group's buttons and **Save** stand by
them ([D-UI-45](../decisions/ui.md)).

```
┌ Sort rules ───────────────────────────────────────────────────────────────────────── × ┐
│ ┌─────────┬────────────────────┬───────────────────┐                                    │
│ │ default │ harian  last used  │ promo 11.11  off  │  + New rule                        │
│ └─────────┴────────────────────┴───────────────────┘                                    │
│ ┌────────────────────────────────────────────────────────────────────────────────────┐ │
│ │ (●━) On  The Sort screen offers this rule.                       [Rename]   [Delete]      │ │
│ │ LABEL ORDER  The label order in each group PDF, unless the group has its own order. │ │
│ │ 1 Sort by [Total quantity  ▾] (High to low|Low to high)  ↑ ↓ ×                      │ │
│ │ 2 Then by [Product name    ▾] (A to Z|Z to A)            ↑ ↓ ×                      │ │
│ │ + Then by                                                                           │ │
│ ├────────────────────────────────────────────────────────────────────────────────────┤ │
│ │ GROUP  Order matters: an order goes to the first group …            IN BATCH 3      │ │
│ ├────────────────────────────────────────────────────────────────────────────────────┤ │
│ │ [A] [Sepatu          ] [Boxes|Text]  ↑ ↓ 🗑                                      130 │ │
│ │      All of these ▾  [ ] not                                                        │ │
│ │      [Product name ▾] [contains ▾] [sepatu              ]  [ ] not  ×               │ │
│ │      [+ condition] [+ group]                                                        │ │
│ │      [✓] Own label order                                                            │ │
│ │          1 Sort by [Ship by ▾] (Earliest first|Latest first)  ↑ ↓ ×                 │ │
│ │          + Then by                                                                  │ │
│ ├────────────────────────────────────────────────────────────────────────────────────┤ │
│ │ [B] [Spion & Knalpot ] [Boxes|Text]  ↑ ↓ 🗑                                       20 │ │
│ │      All of these ▾ … (a box inside a box: Any of these ▾ …)                        │ │
│ ├────────────────────────────────────────────────────────────────────────────────────┤ │
│ │ [Z] [Lainnya         ]               ↑ ↓ 🗑                                      106 │ │
│ │      [✓] No filter: takes the rest                                                  │ │
│ │      [ ] Own label order  Labels as the rule: Total quantity High to low, then by … │ │
│ ├────────────────────────────────────────────────────────────────────────────────────┤ │
│ │ + Add group                                                                         │ │
│ └────────────────────────────────────────────────────────────────────────────────────┘ │
│ Edit file as text                                 Unsaved changes  [Cancel]  [Save]    │
└────────────────────────────────────────────────────────────────────────────────────────┘
```

## The rules

- **The tabs** at the top are the rules of the file, in file order, side by side as Settings' theme
  choice; the rule shown is raised. The rule of the data folder's newest batch carries *last used*; a rule
  that is switched off carries *off* and its name is faint. **+ New rule** asks for a name in a line
  under the tabs and adds a rule with one group `Z Lainnya` and no filter, or *a copy of* the rule shown;
  a new rule and a copy start on. A name equal to another rule's, or one that starts with *Custom* and a dash
  (*Custom - Batch 3*, the name of a plan changed for one batch, [D-RULES-7](../decisions/rules.md)), is refused
  under the line; upper and lower case count as the same. *Custom Parts* is a name like any other.
- **Opened with a batch** (**Edit** beside the Sort screen's rule) the screen shows the batch's rule and the
  counts are its counts. Opened from **More** in the title bar it shows the rule the next batch preselects.
- **Another tab**, or **+ New rule**, while the rule shown has unsaved changes asks first: *Save the
  changes to the sort rule harian?* [Save] [Discard] [Cancel] ([leaving what is not saved](README.md#questions-waits-and-how-things-are-written)).

## The rule's card

The rule shown is one card: its head is the rule, its rows the groups.

- **The switch** in the head: **On** — *The Sort screen offers this rule.* — or **Off** — *Kept, but New batch
  does not offer it.* It writes the file at once, and leaves the groups being edited as they are. The
  only rule that is on cannot be switched off, so New batch always has one
  ([D-RULES-5](../decisions/rules.md)); its switch is greyed with that reason as its tooltip.
- **Rename** turns the head into the name, edited in place, with **Rename** and **Cancel** (Enter and
  Esc); the groups being edited stay. Saved batches keep the name they recorded, and an amend of one whose
  name is gone uses its snapshot ([D-RULES-2](../decisions/rules.md)).
- **Delete** asks first. The last rule cannot be deleted, nor the only rule that is on: the button
  is greyed with the reason as its tooltip.
- **Label order**, under the head, is the order of the labels inside each group PDF of the rule, for the
  groups without one of their own ([D-RULES-9](../decisions/rules.md)): numbered rows, one field a row,
  *Sort by* then *Then by*, the field, and its direction as a two-way switch in the field's words: *High to
  low* / *Low to high* for a number, *A to Z* / *Z to A* for a text, *Earliest first* / *Latest first* for
  Ship by. **↑** and **↓** move a row (greyed at the ends), **×** takes it away, and **+ Then by** adds
  the first field not used yet. A field another row sorts by trades places with it, so each field is there
  once. The fields are *Orders of the same content*, *Order content* and the condition's. The hint says
  labels still tied stay in the order read. With no row, the order is the **read order**
  ([D-RULES-10](../decisions/rules.md)): the line reads *Read order: the labels print as they were read.*
  and **+ Sort by** adds the first field. A new rule starts with the read order; a rule that had no label order before v0.10 has the legacy
  order, written in by the migration ([config](../rules-file/config.md#versions)).
- **The column head** reads *Group*, the hint on order, and *In batch 3* over the counts while a draft
  is open. No draft → no counts.

## A group

- **A row** of the card is a group: its code (drawn as the blue group chip), its name (room for 40
  letters), **Boxes | Text** for its filter, then **↑ ↓** and **🗑** (asks first) right after it, in one
  column from group to group as the label order's rows have theirs, and at the right the count it takes in
  the open batch. The filter
  stands under the name, no wider than a line can be read in one glance (58 rem). The last
  group may have no filter: its tick **No filter: takes the rest** replaces the filter, and it stays last.
  **+ Add group** at the foot of the card adds one above it.
- **A box** is **All of these** (*and*) or **Any of these** (*or*), switched with its **▾**; it holds rows and
  other boxes. **+ condition** adds a row, **+ group** a box inside; **×** removes a row, **× group** a box.
  An empty box is an error: *A group has no conditions. Add one or remove the group.*, or *Add a
  condition.* for the outer one.
- **A condition** is one comparison, field · operator · value:
  - **Field**: Product name (`name`), Display name, Variation, Seller SKU, Item quantity, Total quantity,
    Different items (`distinct_items`), Courier, Order ID, Tracking ID, Ship by
    ([fields](../rules-file/conditions.md#fields)).
  - **Operator**: text — contains, equals, starts with, and *is unknown* (Courier, Tracking ID) or *is
    empty* (the other text fields), which takes no value; number and date — =, ≠, <, ≤, >, ≥.
  - **Value**: typed without quotes; a whole number for a number field; `2026-10-07` for Ship by, any other text
    refused with *Ship by needs a date typed as yyyy-mm-dd, for example 2026-12-31.* Courier
    *equals* is a list of the couriers by name, stored by code; Courier *contains* and *starts with* take
    typed text, matched against the couriers' names (`J&T` takes J&T Express and J&T Cargo,
    [D-RULES-4](../decisions/rules.md)). Switching between them carries the value over: a picked courier
    becomes its name, typed text picks the first courier whose name holds it. A wrong value is red with the
    language's message.
- **not** (per row and per box) reverses it: a row of B reads "name does not contain sepatu".
- **Own label order**, under the filter, gives the group a label order of its own, starting as the rule's,
  in the same rows under the tick; unticked, the line says the rule's in words: *Labels as the rule: Total
  quantity High to low, then by …*, or *Labels as the rule: Read order*.
- **Text** switches one group to its filter as text, checked while typing with line and column, with
  **Help: examples ▸** under it; **Boxes** switches back once the text has no error. Every valid text can be
  shown as boxes: nested boxes of one kind merge (`a and (b and c)` is one *All of these* box with three
  rows).
- **Boxes and text agree**: the boxes come from the engine's parser and go back through its printer
  ([program](../app/program.md)). A filter changed in boxes is written in the printer's one-line form; one
  not changed keeps its text exactly, line breaks included.
- **No groups yet**: a rule whose only group has no filter shows **No groups yet: all orders go into one
  PDF** under the column head ([D-UI-4](../decisions/ui.md)).

## The foot

The foot stays at the bottom of the screen, in view while the groups scroll.

- **Edit file as text** shows the whole of `config.toml` (comments included) for larger edits;
  the same checks apply, and the foot's **Cancel** returns to the card. Unsaved changes of the card are asked
  about before the text opens, and a text typed and not saved before it is left.
- *Unsaved changes* shows once a group or the label order differs from the file. **Save** is possible only then, and only
  when every group is valid. It writes `config.toml`, comments kept, and the open draft's plan
  is rebuilt; per-batch changes on the Sort screen are kept where they still apply (a label order changed
  for the batch stays; one left as the rule's follows the rule). **Cancel** (and the
  **×**, a click beside the screen, `Esc`) closes without saving.
