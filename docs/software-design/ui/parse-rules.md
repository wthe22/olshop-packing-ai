# Parse rules

How labels are read, from the data folder's `parser.toml` ([parser](../rules-file/parser.md)), edited
without typing the file: the couriers, the Order ID, the ship-by date and the packing list
([D-UI-40](../decisions/ui-screens.md)). **Parse rules** in the title bar opens it over the current screen,
beside **Sort rules**. It looks like Settings: groups of rows, each the rule at the left and its button at
the right.

```
┌ Parse rules ──────────────────────────────────────────────────────────────────────── [×] ┐
│ COURIERS                                                                                  │
│ ┌───────────────────────────────────────────────────────────────────────────────────────┐ │
│ │ J&T Express                                                                  [Change] │ │
│ │ J[XY]\d{10} · Prints jet.co.id · 1 logo                                               │ │
│ │ Gojek                                                                        [Change] │ │
│ │ [A-Z]{2}\d{4}|\d{2}[A-Z]{2} · Read after Kode Pengambilan · Prints GKS                │ │
│ │ Grab                                                                         [Change] │ │
│ │ No tracking ID                                                                        │ │
│ │ …, a row each courier of parser.toml                                                  │ │
│ │ Not couriers: 5 images                                                       [Forget] │ │
│ │ The buying channels' strips, never asked about.                                       │ │
│ │ A label's courier is named when its logo and its tracking ID both fit.          [Add] │ │
│ └───────────────────────────────────────────────────────────────────────────────────────┘ │
│ ORDER ID                                                                                  │
│ │ Anywhere on the page                                                         [Change] │ │
│ │ 5\d{17}                                                                               │ │
│ │ After a caption                                                              [Change] │ │
│ │ Order ID \d{18} · No. Pesanan \d{6}[0-9A-Z]{8}                                        │ │
│ SHIP BY                                                                                   │
│ │ Read after                                                                   [Change] │ │
│ │ In transit by · Batas Kirim                                                           │ │
│ PACKING LIST                                                                              │
│ │ Pages that print                                                             [Change] │ │
│ │ Packing List                                                                          │ │
└───────────────────────────────────────────────────────────────────────────────────────────┘
```

| Group | Row | Button |
|---|---|---|
| Couriers | Each courier, in file order: its name, and under it its tracking-ID form, *Read after* its caption, *Prints* its words and its count of logos, joined by ` · `; *No tracking ID* when it has no form | **Change** opens [the courier form](#the-courier-form) |
| Couriers | *Not couriers: 5 images*, *The buying channels' strips, never asked about.* Only when there is one | **Forget** asks *Forget the 5 images that are not couriers?* — *The next read asks about each of them again.* [Forget] [Cancel], then takes them out of the file |
| Couriers | *A label's courier is named when its logo and its tracking ID both fit.* | **Add** opens the courier form empty and adds the courier after the others. Its logos come from the [logo prompt](new-batch.md#the-logo-prompt) |
| Order ID | *Anywhere on the page*: the forms a token of the label must fit whole, tried in order | **Change** opens [a list form](#the-list-forms) |
| Order ID | *After a caption*: each caption and the form of the ID printed after it | **Change** opens a list form of pairs |
| Ship by | *Read after*: the captions the ship-by date is printed after | **Change** opens a list form |
| Packing list | *Pages that print*: the words that make a page the shop's packing list, not a label | **Change** opens a list form |

Each **Save** and each **Forget** or **Delete** writes `parser.toml` at once; the next read uses it. A
batch already read keeps the rules it was read with. The file is edited in place: the owner's comments and
everything the change does not touch stay as written. An edit the file would refuse is said in the form
and nothing is written. Read-only: every button is off.

## The courier form

The form the logo prompt's **New courier** opens ([D-UI-38](../decisions/ui-screens.md)), with more
boxes here:

```
┌ Change Gojek ────────────────────────────────────────────┐
│ Name          [Gojek                                   ]  │
│ Tracking ID   [[A-Z]{2}\d{4}|\d{2}[A-Z]{2}             ]  │
│               A regex the whole tracking ID fits: …       │
│ Read after    [Kode Pengambilan                        ]  │
│               Empty: anywhere on the label.               │
│ Prints        [GKS                                   ] ×  │
│               + Add                                       │
│ Logos         2                                [Forget]   │
│ [Delete]                               [Save]  [Cancel]   │
└───────────────────────────────────────────────────────────┘
```

- **Name** and **Tracking ID** as on the logo prompt; a courier with a form keeps one, since its logos
  name it only with a form.
- **Read after**: the caption its tracking ID is printed after (`tracking_caption`); empty, the ID is
  read anywhere on the label. A caption needs a tracking ID.
- **Prints**: words the label prints that name this courier with its tracking ID (`text`), a box each,
  **×** to take one out, **+ Add** for another.
- **Logos**: how many logos and shapes name it, with **Forget**, only on **Change** and when it has any.
  **Forget** asks *Forget Gojek's 2 logos?* — *The next read asks about them again.* [Forget] [Cancel].
- **Delete**, only on **Change**, asks *Delete Grab?* — *Orders saved with it show grab instead of its
  name.* [Delete] [Cancel], then takes the courier and its rules out of the file. It is grey while a sort
  rule picks the courier (`courier equals`), with *Sort rule harian picks it* as its tooltip.
- **Save** writes the name, the form, the caption and the words; its code and logos stay, so saved
  orders and sort rules keep it. Esc closes the form only.

## The list forms

One form for each list: its title (*Order ID anywhere on the page*, *Order ID after a caption*, *Ship
by*, *Packing list*), a line saying what the list does, a box each entry with **×**, **+ Add**, and
**Save** and **Cancel**. A form box (a regex) says *Not a regex* under it while it is not one. An empty
box is left out. A list that would be empty is refused under the boxes: *Keep at least one.* The two
Order ID lists count together: one of them may be empty.
