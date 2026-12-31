# Parse rules

How labels are read, from the data folder's `parser.toml` ([parser](../rules-file/parser.md)), edited
without typing the file: the couriers, their label profiles, the Order ID, the ship-by date and the
packing list ([D-UI-40](../decisions/ui-screens.md), [D-UI-42](../decisions/ui-screens.md),
[D-UI-43](../decisions/ui-screens.md), [D-UI-44](../decisions/ui-screens.md), [D-UI-48](../decisions/ui-screens.md), [D-APP-62](../decisions/app.md),
[D-APP-64](../decisions/app.md)). **Parse rules** under **More** in the title bar opens it over the current screen,
beside **Sort rules**: on a big screen a centred panel as wide as the list beside a full form
([D-UI-45](../decisions/ui.md)).

**What the owner does here.** Comes after a read named a label wrongly or not at all, or after a platform
changed its labels: to change one label profile (a tracking ID, a keyword), rename or add a courier, or
switch a profile off to try another; seldom to change the Order ID, ship-by or packing-list rules. Looks
first for a courier, then compares its profiles: how each reads the tracking ID, its keywords, its logos.
Reads a courier's ID, which saved orders and a sort rule's text name it by, and adds a courier before any
label of it has come: its name and its ID, its profiles later.
It holds about 15 couriers, 20 label profiles and a few rules of each list. A courier's first profile is
*Default*; others of the same courier are told apart by the names the owner gives them.

**How it is drawn.** A tab for each part, so each part fits the screen alone: many of one kind are a table
with column heads, as Cleanup and Check data; a list of rules is its rows of boxes, edited in place, as a
Sort rule's groups. The couriers and the label profiles are viewed or edited, by **View** / **Edit** at the
right of the tabs: viewed, they are tables whose text can be selected and copied, with no button at all (a
row opens nothing; adding a courier or a profile is in **Edit**); edited, a form stands in the table's place, in the same tab, never in a dialog over the page, with the list
of every courier or profile beside it.

```
┌ Parse rules ───────────────────────────────────────────────────────────────────── [×] ┐
│ [Couriers] [Label profiles] [Order ID] [Ship by] [Packing list]               [View] [Edit]│
│ ┌──────────────────────────────────────────────────────────────────────────────────────┐│
│ │ COURIER            COURIER ID       LABEL PROFILES                                    ││
│ │ Gojek              gojek            (Default)                                         ││
│ │ Grab               grab             None                                              ││
│ │ J&T Express        jnt-express      (Default) (Web)                                   ││
│ │ …, a row each courier of parser.toml, A–Z                                             ││
│ └──────────────────────────────────────────────────────────────────────────────────────┘│
└─────────────────────────────────────────────────────────────────────────────────────────┘
```

| Tab | Line under the tabs | Card |
|---|---|---|
| Couriers | None | **Courier**, **Courier ID** (mono, as the file and a sort rule's text write it) and **Label profiles** (a chip each profile that names it, a disabled one dashed and faint with *Disabled* as its tooltip; *None* when none), the couriers A–Z wherever the file has them |
| Label profiles | *One for each label layout of a courier.* | [The profiles' table](#the-profiles-table); with no courier yet, its one row says *No couriers yet. Add one on Couriers.*, *Couriers* a link that opens that tab. Under the card, always, a row *Not couriers: 5 images*, *Images on labels that are not courier logos.*, no button: they are edited in **Edit** ([Not couriers](#not-couriers)) |
| Order ID | *The patterns are tried from the top. If Text before is filled in, the ID is read right after that text.* | The [rule rows](#rule-rows): **Text before**, **Pattern**, **Description** |
| Ship by | *The rows are tried from the top. The date is read right after the text in Text before. In Format, %d is the day, %m the month, %Y the year.* | The rule rows: **Text before**, **Format**, **Description**; a format that does not read a whole date is refused on **Save** (*The format %d-%m does not give a whole date. Use day, month and year, like %d-%m-%Y.*) |
| Packing list | *A page with one of these headings and no courier logo is the shop's packing list, not a label.* | A box each heading, **×** and **+ Add** |

Every list and table of the page shows the couriers A–Z (case ignored, numbers in number order), the
profile form's **Courier** choice too; the file keeps its own order. The tabs keep their place while their card changes, and stay in view with **View** / **Edit** while the page scrolls, the table's column heads and the list beside a form under them. **Edit** opens the first courier or profile, as the
table lists them; in the list beside the form, **+ New courier** and a courier's **+** open a new one. What the form is
open for (*Grab*, *New courier*, *SPX · Hemat*, *SPX · New profile*) stands in place of the line under the
tabs. **Save** keeps the form open, drawn again as written, so the next change follows at once; **View**
brings the table back, and so does Esc in a form. Editing stays on from tab to tab: the other tab opens its
first one. A tab left, **View**, or another one opened, with unsaved changes asks first: *Save the
changes?* [Save] [Discard] [Cancel]. **View** and **Edit** are only on
the two tabs with a table; read-only, **Edit** is off, and only then: on empty parse rules **Edit** opens a
new courier on Couriers, and *Not couriers* on Label profiles ([D-UI-53](../decisions/ui-screens.md)).

Each **Save** and **Delete** writes `parser.toml` at once; the next read uses it. A batch already
read keeps the rules it was read with. The file is edited in place: the owner's comments, everything the
change does not touch, and keys a newer copy wrote stay as written. An edit the file would refuse is said
over the form's foot and nothing is written. Read-only: the tabs work; every other button is off and every
box is shut; **Edit**, **Save** and the **×** and **+ Add** of a list of boxes say *Read-only: the data can be viewed but
not changed.* on hover.

Every form's foot is the same band, kept in view at the screen's foot: **Delete** at the left where there is
one, then *Unsaved changes* while there are, **Reset** (the boxes back as the file has them, the form stays)
where there is something to put back, and **Save**, with no **Cancel** (**View** leaves); **Reset** and **Save** are grey while nothing is changed, **Save** saying *Nothing changed yet*
on hover. A list of rules shows its column heads only over rows. A list's tab has no table, so its
form has **Reset** and **Save** too. The forms are as wide as the screen up to a cap, so a wide screen keeps
them readable.

## The profiles' table

Made for comparing: every courier with its profiles under it, so a courier's layouts are read side by side,
column by column ([D-UI-43](../decisions/ui-screens.md)).

```
│ LABEL PROFILE       TRACKING ID                      KEYWORDS                     LOGOS │
│ J&T Express                                                                           │
│     Default         `J[XY]\d{10}`                     (jet.co.id)                      2 │
│     December        No. Resi: `JP\d{10}`              None                             1 │
│       Disabled                                                                          │
│     Shopee style    `JD\d{10}`                        None                             1 │
│                     No. Resi: `J[XY]\d{10}`                                            │
│ Grab  No label profile                                                                │
```

- **A courier's row**: its name in bold over its profiles, a stronger line above it, *No label profile*
  beside it when none names it. While its profiles scroll,
  it stays under the column heads, so the courier is never out of sight.
- **A profile's row**, indented under its courier, A–Z (case ignored, numbers in number order; the file keeps
  its own order): **Label profile** (its name; *Disabled*
  beside it and the whole row faint while it is off), **Tracking ID** (a line each rule, in order: the words
  it is read after and a colon, then the pattern as code, mono in a box; the pattern alone when read
  anywhere; the rule's description on hover; *None*), **Keywords** (a chip each; *None*) and **Logos** (how many, faint at 0). A row opens
  nothing: its text is there to select and copy.
- **The columns** keep set shares of the width, whatever their text: the name about a fifth, how the
  tracking ID is read about two fifths, the keywords the rest, the logo count narrow. A long name or
  pattern wraps inside its own column.

## Editing a profile

**Edit** turns the tab into the profile form with every courier and profile beside it, as the table lists
them: the one open marked and kept in view, a new one shown as *New profile* under its courier, *Disabled*
beside one that is off, and each courier's **+** at the right of its name (an icon alone, *Add a label
profile* on hover): a new profile of that courier, in the form. Pressing
another profile there opens it in one press. Under the couriers, set apart by a rule, *Not couriers* opens
[their form](#not-couriers) in the profile form's place. The page scrolls; the list stays in view beside the form, scrolling on its own when it is longer than
the screen, and the form's foot band stays at the bottom.

```
│ SPX · Hemat                                                                             │
│ ┌──────────────────┐ ┌──────────────────────────────────────────────────────────────┐ │
│ │ J&T Express  [+] │ │ (●─) Enabled  This profile is used to read labels.            │ │
│ │     Default      │ │ Name   [Hemat         ]  …  the profile form                 │ │
│ │ SPX          [+] │ │                                                              │ │
│ │ ▌   Hemat        │ │ [Delete]               Unsaved changes  [Reset]  [Save]      │ │
│ └──────────────────┘ └──────────────────────────────────────────────────────────────┘ │
```

## The courier form

**Edit** on the Couriers tab turns the tab into the courier form with every courier beside it, A–Z, the one open marked, *New courier* under them while a new one is open, and **+ New courier**
under the list.

```
│ ┌──────────────────┐ ┌──────────────────────────────────────────────────────────────┐ │
│ │ ▌ Grab           │ │ Name          [Grab                                    ]       │ │
│ │   J&T Express    │ │ Courier ID    grab                                             │ │
│ │ + New courier    │ │               Saved orders and sort rules use this ID for t… │ │
│ │                  │ │ [Delete]                    Unsaved changes  [Reset]  [Save]   │ │
│ │                  │ └──────────────────────────────────────────────────────────────┘ │
```

- **Name**: what orders show.
- **Courier ID**: the courier's `code`, which saved orders and sort rules name it by. A written courier
  shows it as text, mono, to read and copy, with *Saved orders and sort rules use this ID for the courier,
  so it cannot be changed.* under it. **+ New courier** has a box for it, mono, drafted from the name as
  it is typed (its letters and digits in lower case, each run of other signs a `-`, `-2`, `-3`, … past the
  IDs taken: `J&T Express` → `j-t-express`) until the owner types one; under it *Saved orders and sort
  rules use this ID for the courier. It cannot be changed later.*, or, in red, *Use only a to z, 0 to 9 and -* or
  *Another courier has this ID*, **Save** grey (*Fill in or fix the boxes first*) while it says one.
- **+ New courier** asks the name and the ID only: no tracking ID, and no label profile comes with it
  ([D-UI-48](../decisions/ui-screens.md)). The courier goes after the others in the file; its profiles are
  added on Label profiles, a courier's **+**.
- **Delete**, only for a courier that is written, asks *Delete Grab?* — *Saved orders will show the ID
  grab instead of the name Grab.* (with *Its 2 label profiles will also be deleted.* first when it has any) [Delete] [Cancel], then
  takes the courier and its profiles out of the file. It is grey while a sort rule picks the courier
  (`courier equals`), with *Used by the sort rule harian* as its tooltip.
- **Save** writes the name; its code stays, so saved orders and sort rules keep it. A new courier stays
  open after **Save**, now written.

## The profile form

Whether the profile is read stands on top, apart from what it reads, as a Sort rule's switch does:

```
│ (●─) Enabled  This profile is used to read labels.                            │
│───────────────────────────────────────────────────────────────────────────────│
│ Name          [Default                           ]                            │
│ Courier       [Gojek                           ▾ ]                            │
│ Tracking IDs  The patterns are tried from the top. If Text before is filled … │
│ TEXT BEFORE         PATTERN                   DESCRIPTION                     │
│ [Anywhere        ] [[A-Z]{2}\d{4}|\d{2}…  ] [                  ] ↑ ↓ ×        │
│ + Add                                                                         │
│ Keywords      Words that identify the courier when a label has no image at …  │
│ [GKS                                                               ] ×        │
│ + Add                                                                         │
│ Logos         Logos that identify this courier. If you remove one, the app …  │
│ HASH               DESCRIPTION                                                │
│ [39b9b7b9f61d0e7f] [red J&T, 975x377 px              ] [Move to ▾] ×          │
│ + Add                                                                         │
│ [Delete]                                   Unsaved changes  [Reset]  [Save]   │
```

- **The switch**: *Enabled* — *This profile is used to read labels.*; *Disabled* — *This profile is not used to read labels. The
  app will ask about its logos again.* For trying a profile out. **Save** writes it with the rest.
- **Name**: unique among its courier's profiles, whatever its case, so every courier may have a *Default*.
  A new profile of a courier with none of that name starts as *Default*, and **Save** is live as it opens:
  a new one is saved as it stands, with no change first (*Unsaved changes* and **Reset** wait for one). The logo prompt's buttons show the
  courier alone when it has one profile that is on, else the courier and the name: *SPX · Hemat*.
- **Courier**: the courier it names.
- **Tracking IDs**: the [rule rows](#rule-rows), **Text before** empty: anywhere on the label.
- **Keywords**: words that name the courier on a label with no image at its top at all (no logo and no
  shop strip: a strip counts as an image), each matched whole and as written, a box each, **×** and
  **+ Add**. The hint says so: *Words that identify the courier when a label has no image at the top. Type
  them exactly as printed.*
- **Logos**: a row each, under heads **Hash** (monospaced) and **Description**, **×** to forget one (the
  next read asks about it again) and **+ Add** for another, typed or pasted by its hash; shown even with
  none, so a new profile can get one. *Not a hash: 16 characters, 0 to 9 and a to f* across the row under
  a box that is not one, and **Save** is grey, *Fill in or fix the boxes first* on hover; a hash is written in
  small letters. **Move to** on each row (*The move is saved at once* on hover) lists the
  other profiles that are on, as the logo prompt names them, and *Not a courier*; a choice writes
  `parser.toml` at once, the logo leaving this profile with its description and joining that one, so a
  logo answered wrongly is put right in one choice ([D-UI-53](../decisions/ui-screens.md)). Unsaved
  changes are asked about first; a row whose hash is empty or not one has it grey, *Fill in a valid hash first* on hover. Two
  couriers' profiles that are on cannot hold one hash: it is refused over the foot until the other lets it go (*The logo
  "39b9b7b9f61d0e7f" is listed under both J&T Express · Default and SPX · Hemat. Remove it from one of them.*); one that is off holds it
  freely. The hash is shown only here, never in the viewed table.
- **Delete**, only for a profile that is written, asks *Delete Gojek · Default?* — *The courier Gojek will stay. The app will ask about this profile's logos again at the next read.* (the first sentence alone for a profile with no logo) [Delete] [Cancel].

## Not couriers

The images answered *Not a courier* (a buying channel's strip), opened from the end of the list beside the
profile form, titled *Not couriers*: *Images on labels that are not courier logos. If you remove one, the app will ask about it again.*, then the same logo rows as a profile's (**Hash**, **Description**,
**×**, **+ Add**, **Move to** listing the profiles that are on) and the foot band with **Reset** and
**Save**. Saved empty, every one is forgotten. A hash a courier's profile that is on holds is refused over
the foot.

## Rule rows

Rules tried from the top, a row each, under heads in capitals: **Text before** (empty, showing *Anywhere*:
anywhere on the label), **Pattern** (a regex; *Not a valid regex* under it while it is not one; one the back end
cannot use is refused over the foot with the reason, *The pattern (?=JY)\d+ cannot be used: look-ahead and look-behind
are not supported.*) or **Format** (a
strptime date format), and **Description** (the owner's note), with **↑** **↓** to move a row, **×** to take
it out and **+ Add** for another. A row moved or changed keeps the keys a newer copy wrote in it. An empty
row is left out. One with a box missing is refused over the foot, the box and its row named: *Fill in Pattern for
"Resi".*, *Fill in Format for "Batas Kirim".*, *Fill in Text before in the row with %d-%m-%Y.*, and a logo's *Fill in
Hash for "red strip".* A list that would be empty is refused too: *Keep at least one row.*

Under the rows of patterns (Order ID, a profile's tracking IDs), on their columns, *Example ID* under
**Text before**, its box under **Pattern**, and under **Description** *Paste an ID from a label to see which
pattern matches it.*, then *Matches the marked pattern.*, *Matches the 2 marked patterns.* or *No pattern matches
it.*; the box of each pattern that matches is shaded green. It is never saved, and Enter in it does nothing
([D-UI-53](../decisions/ui-screens.md)). A description longer than its box ends in …, shown whole on
hover.
