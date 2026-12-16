# Parse rules

How labels are read, from the data folder's `parser.toml` ([parser](../rules-file/parser.md)), edited
without typing the file: the couriers, their label profiles, the Order ID, the ship-by date and the
packing list ([D-UI-40](../decisions/ui-screens.md), [D-UI-42](../decisions/ui-screens.md),
[D-APP-62](../decisions/app.md)). **Parse rules** in the title bar opens it over the current screen, beside
**Sort rules**.

**What the owner does here.** Comes after a read named a label wrongly or not at all, or after a platform
changed its labels: to change one label profile (a tracking ID, a keyword), rename or add a courier, or
switch a profile off to try another; seldom to change the Order ID, ship-by or packing-list rules. Looks
first for a courier or a profile by its name. It holds about 15 couriers, 20 label profiles and a few rules
of each list. Two profiles of one courier are told apart by the names the owner gives them.

**How it is drawn.** A tab for each part, so each part fits the screen alone: many of one kind are a table
with column heads, as Cleanup and Check data; a list of rules is its rows of boxes, edited in place, as a
Sort rule's groups. A courier or a profile is edited in place of its table, in the same tab, never in a
dialog over the page.

```
┌ Parse rules ───────────────────────────────────────────────────────────────────── [×] ┐
│ [Couriers] [Label profiles] [Order ID] [Ship by] [Packing list]                         │
│ The names orders show. A label gets its courier from a label profile.                   │
│ ┌──────────────────────────────────────────────────────────────────────────────────────┐│
│ │ COURIER            LABEL PROFILES                                                     ││
│ │ J&T Express        (J&T Express) (J&T web)                                   [Change] ││
│ │ Gojek              (Gojek instant)                                           [Change] ││
│ │ Grab               None                                                      [Change] ││
│ │ …, a row each courier of parser.toml                                                  ││
│ │ + New courier                                                                         ││
│ └──────────────────────────────────────────────────────────────────────────────────────┘│
└─────────────────────────────────────────────────────────────────────────────────────────┘
```

| Tab | Line under the tabs | Card |
|---|---|---|
| Couriers | *The names orders show. A label gets its courier from a label profile.* | **Courier** and **Label profiles** (a chip each profile that names it, a disabled one dashed and faint with *Disabled* as its tooltip; *None* when none), each with **Change**, in file order; **+ New courier** in the card's foot |
| Label profiles | *One for each label layout of a courier. A label gets that courier when its logo and tracking ID fit.* | **Label profile** and **Courier**, each with **Change**, in the couriers' order, a courier's profiles together; a disabled profile greyed, *Disabled* beside its name; **+ New profile** in the foot. Under the card, only when there are any, a row *Not couriers: 5 images*, *The buying channels' strips, never asked about.* with **Forget** |
| Order ID | *Tried from the top. With Read after, the ID right after those words.* | The [rule rows](#rule-rows): **Read after**, **Pattern**, **Description** |
| Ship by | *Tried from the top: the date right after those words, in its format: %d day, %m month, %Y year.* | The rule rows: **Read after**, **Format**, **Description**; a format that does not read a whole date is refused on **Save** |
| Packing list | *A page headed by one of these, with no courier logo, is the shop's packing list, not a label.* | A box each heading, **×** and **+ Add** |

The tabs keep their place while their card changes. **Change**, **+ New courier** and **+ New profile** put
the form in the card's place, with the courier's or profile's name (*New courier*, *New profile*) in place of
the line under the tabs; **Cancel**, **Save** and the tab itself bring the table back. A tab left with
unsaved changes, by another tab or its own, asks first: *Discard the changes?* — *They are not saved yet and
will be lost.* [Discard] [Cancel]. Esc in a courier or profile form is **Cancel**.

Each **Save**, **Forget** and **Delete** writes `parser.toml` at once; the next read uses it. A batch already
read keeps the rules it was read with. The file is edited in place: the owner's comments, everything the
change does not touch, and keys a newer copy wrote stay as written. An edit the file would refuse is said
over the form's foot and nothing is written. Read-only: the tabs work; every other button is off and every
box is shut.

Every form's foot is the same band, kept in view at the screen's foot: **Delete** at the left where there is
one, then *Unsaved changes* while there are, **Cancel** and **Save**, grey while nothing is changed. The
forms are as wide as the screen up to a cap, so a wide screen keeps them readable.

## The courier form

```
│ Name          [Grab                                    ]                      │
│ [Delete]                                  Unsaved changes  [Cancel]  [Save]   │
```

- **Name**: what orders show. **+ New courier** also has **Tracking ID**, as on the logo prompt
  ([D-UI-38](../decisions/ui-screens.md)) but optional: the pattern of the new label profile's tracking ID.
  The courier goes after the others, with a label profile of its name.
- **Delete**, only for a courier that is written, asks *Delete Grab?* — *Orders saved with it show grab
  instead of its name.* (with *Its 2 label profiles go too.* first when it has any) [Delete] [Cancel], then
  takes the courier and its profiles out of the file. It is grey while a sort rule picks the courier
  (`courier equals`), with *Sort rule harian picks it* as its tooltip.
- **Save** writes the name; its code stays, so saved orders and sort rules keep it.

## The profile form

Whether the profile is read stands on top, apart from what it reads, as a Sort rule's switch does:

```
│ (●─) Enabled  Labels are read with it.                                        │
│───────────────────────────────────────────────────────────────────────────────│
│ Name          [Gojek instant                     ]                            │
│ Courier       [Gojek                           ▾ ]                            │
│ Tracking IDs  Tried from the top. With Read after, the ID right after those … │
│ READ AFTER          PATTERN                   DESCRIPTION                     │
│ [Anywhere        ] [[A-Z]{2}\d{4}|\d{2}…  ] [                  ] ↑ ↓ ×        │
│ + Add                                                                         │
│ Keywords      Words that name the courier on a label with no logo, matched …  │
│ [GKS                                                               ] ×        │
│ + Add                                                                         │
│ Logos         The logos named for it when labels were read. × forgets one: …  │
│ [red J&T, 975x377 px                                               ] ×        │
│ [Delete]                                  Unsaved changes  [Cancel]  [Save]   │
```

- **The switch**: *Enabled* — *Labels are read with it.*; *Disabled* — *Labels are read as if it were not
  there, and its logos are asked about again.* For trying a profile out. **Save** writes it with the rest.
- **Name**: unique, whatever its case; the logo prompt's buttons show it.
- **Courier**: the courier it names.
- **Tracking IDs**: the [rule rows](#rule-rows), **Read after** empty: anywhere on the label.
- **Keywords**: words that name the courier on a label with no logo, each matched whole and as written, a
  box each, **×** and **+ Add**.
- **Logos**: only when it has any, a box each for its description (the hash is not shown), **×** to
  forget it: the next read asks about it again.
- **Delete**, only for a profile that is written, asks *Delete Gojek instant?* — *Its courier stays. The next
  read asks about its logos again.* [Delete] [Cancel].

## Rule rows

Rules tried from the top, a row each, under heads in capitals: **Read after** (empty, showing *Anywhere*:
anywhere on the label), **Pattern** (a regex; *Not a regex* under it while it is not one) or **Format** (a
strptime date format), and **Description** (the owner's note), with **↑** **↓** to move a row, **×** to take
it out and **+ Add** for another. A row moved or changed keeps the keys a newer copy wrote in it. An empty
row is left out. A list that would be empty is refused over the foot: *Keep at least one.*
