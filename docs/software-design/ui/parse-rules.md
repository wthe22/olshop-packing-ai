# Parse rules

How labels are read, from the data folder's `parser.toml` ([parser](../rules-file/parser.md)), edited
without typing the file: the couriers, their label profiles, the Order ID, the ship-by date and the
packing list ([D-UI-40](../decisions/ui-screens.md), [D-APP-62](../decisions/app.md)). **Parse rules** in
the title bar opens it over the current screen, beside **Sort rules**. It looks like Settings: groups of
rows, each the rule at the left and its button at the right.

```
┌ Parse rules ──────────────────────────────────────────────────────────────────────── [×] ┐
│ COURIERS                                                                                  │
│ │ J&T Express                                                                  [Change] │ │
│ │ 1 label profile                                                                       │ │
│ │ Grab                                                                         [Change] │ │
│ │ No label profile                                                                      │ │
│ │ …, a row each courier of parser.toml                                                  │ │
│ │ What orders show. Its label profiles name it on a label.                        [Add] │ │
│ LABEL PROFILES                                                                            │
│ │ J&T Express                                                                  [Change] │ │
│ │ J[XY]\d{10} · J&T Express · Keywords jet.co.id · 1 logo                               │ │
│ │ Gojek instant                                                                [Change] │ │
│ │ after Kode Pengambilan [A-Z]{2}\d{4}|\d{2}[A-Z]{2} · Gojek · Keywords GKS             │ │
│ │ J&T test  Off                                                                [Change] │ │
│ │ …, a row each label profile of parser.toml                                            │ │
│ │ Not couriers: 5 images                                                       [Forget] │ │
│ │ The buying channels' strips, never asked about.                                       │ │
│ │ One label layout each: a label is named when its logo and its tracking ID…      [Add] │ │
│ ORDER ID                                                                                  │
│ │ Tried in order                                                               [Change] │ │
│ │ 5\d{17} · Order ID \d{18} · No. Pesanan \d{6}[0-9A-Z]{8}                              │ │
│ SHIP BY                                                                                   │
│ │ Tried in order                                                               [Change] │ │
│ │ In transit by %d/%m/%Y · Batas Kirim %d-%m-%Y                                         │ │
│ PACKING LIST                                                                              │
│ │ Pages headed                                                                 [Change] │ │
│ │ Packing List                                                                          │ │
└───────────────────────────────────────────────────────────────────────────────────────────┘
```

| Group | Row | Button |
|---|---|---|
| Couriers | Each courier, in file order: its name, and under it how many label profiles name it | **Change** opens [the courier form](#the-courier-form) |
| Couriers | *What orders show. Its label profiles name it on a label.* | **Add** opens the courier form empty: the courier goes after the others, with a label profile of its name |
| Label profiles | Each profile, in file order: its name, *Off* beside it when it is off, and under it its tracking IDs (*after* the caption, then the pattern), its courier, *Keywords* and its count of logos, joined by ` · `; *No tracking ID* when it has none | **Change** opens [the profile form](#the-profile-form) |
| Label profiles | *Not couriers: 5 images*, *The buying channels' strips, never asked about.* Only when there is one | **Forget** asks *Forget the 5 images that are not couriers?* — *The next read asks about each of them again.* [Forget] [Cancel], then takes them out of the file |
| Label profiles | *One label layout each: a label is named when its logo and its tracking ID both fit.* | **Add** opens the profile form empty. Its logos come from the [logo prompt](new-batch.md#the-logo-prompt) |
| Order ID | *Tried in order*: each rule, its caption first | **Change** opens [a list form](#the-list-forms) |
| Ship by | *Tried in order*: each caption and the strptime format of the date printed after it | **Change** opens a list form |
| Packing list | *Pages headed*: the headings that make a page the shop's packing list, not a label | **Change** opens a list form |

Each **Save** and each **Forget** or **Delete** writes `parser.toml` at once; the next read uses it. A
batch already read keeps the rules it was read with. The file is edited in place: the owner's comments,
everything the change does not touch, and keys a newer copy wrote stay as written. An edit the file would
refuse is said in the form and nothing is written. Read-only: every button is off.

## The courier form

The form the logo prompt's **New courier** opens ([D-UI-38](../decisions/ui-screens.md)):

```
┌ Change Grab ──────────────────────────────────────────────┐
│ Name          [Grab                                    ]  │
│ [Delete]                               [Save]  [Cancel]   │
└───────────────────────────────────────────────────────────┘
```

- **Name**: what orders show. **Add** also has **Tracking ID**, as on the logo prompt but optional: the
  pattern of the new label profile's tracking ID.
- **Delete**, only on **Change**, asks *Delete Grab?* — *Orders saved with it show grab instead of its
  name.* (with *Its 2 label profiles go too.* first when it has any) [Delete] [Cancel], then takes the
  courier and its profiles out of the file. It is grey while a sort rule picks the courier (`courier
  equals`), with *Sort rule harian picks it* as its tooltip.
- **Save** writes the name; its code stays, so saved orders and sort rules keep it. Esc closes the form
  only.

## The profile form

```
┌ Change Gojek instant ──────────────────────────────────────────────────────┐
│ Name          [Gojek instant                                            ]  │
│ Courier       [Gojek                                                  ▾ ]  │
│ Use           (On)( Off )                                                  │
│               Off: labels are read as if it were not there, and its logos… │
│ Tracking IDs                                                               │
│ Tried in order. With Read after, the ID right after those words; …         │
│ Read after          Pattern                   Description                  │
│ [Kode Pengambilan] [[A-Z]{2}\d{4}|\d{2}…  ] [                  ] ↑ ↓ ×     │
│ + Add                                                                      │
│ Keywords                                                                   │
│ [GKS                                                               ] ×     │
│ + Add                                                                      │
│ Logos                                                                      │
│ [red J&T, 975x377 px                                               ] ×     │
│ [Delete]                                               [Save]  [Cancel]    │
└────────────────────────────────────────────────────────────────────────────┘
```

- **Name**: unique, whatever its case; the logo prompt's buttons show it.
- **Courier**: the courier it names.
- **Use**: *On* or *Off*. Off reads the profile as if it were not written: it names nothing and its logos
  are asked about again; for trying a profile out.
- **Tracking IDs**: rules tried in order, a row each: **Read after** (empty: anywhere on the label),
  **Pattern** (a regex; *Not a regex* under it while it is not one) and **Description** (the owner's
  note), with **↑** **↓** to move a row, **×** to take it out and **+ Add** for another. A row moved or
  changed keeps the keys a newer copy wrote in it.
- **Keywords**: words on the label that name the courier where no logo can, each matched whole and as
  written, a box each, **×** and **+ Add**.
- **Logos**: only when it has any, a box each for its description (the hash is not shown), **×** to
  forget it: the next read asks about it again.
- **Delete**, only on **Change**, asks *Delete Gojek instant?* — *Its courier stays. The next read asks
  about its logos again.* [Delete] [Cancel].
- **Save** writes the profile; Esc closes the form only.

## The list forms

One form for each list: its title (*Order ID*, *Ship by*, *Packing list*), a line saying what the list
does, and **Save** and **Cancel**. The Order ID and ship-by forms are rows as the profile's tracking IDs:
**Read after**, **Pattern** or **Format**, **Description**, **↑** **↓** **×** and **+ Add**; a ship-by
format (`%d/%m/%Y`) that does not read a whole date is refused on **Save**. The packing list is a box
each heading. An empty row is left out. A list that would be empty is refused under the boxes: *Keep at
least one.*
