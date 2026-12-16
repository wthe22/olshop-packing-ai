# UI log

How many of the owner's looks each screen took, why, and what was tried. It is read so that the next screen
takes fewer ([UI rules](ui-rules.md#few-looks)), so it keeps history, unlike the other docs. What a screen is
now is in [software-design/ui/](../software-design/ui/README.md).

**A look** is one message of the owner's, or a run of them, that asks for changes to a screen already shown. Two
or fewer is the goal; four or more is a failure. **Why a look was needed:**

| Cause | Means |
|---|---|
| looks | Ugly, crowded, out of proportion, not lined up |
| job | Order, grouping, what is shown or what a press does: not thought through before building |
| hard data | Fine with easy data, broken with long words or many rows |
| lost | Something that could be read or done before was gone |
| words | A label or message against the words rules, or the owner's words read wrongly |
| wish | Something new the owner thought of on seeing it. Not a fault |

| Screen | Version | Looks | Main cause | State |
|---|---|---|---|---|
| [Parse rules](#parse-rules) | 0.10 | 1 | looks, job | **Open:** ugly ([R-UI-60](../reviews/ui.md)) |
| [Warnings after a read](#warnings-after-a-read) | 0.10 | 1 | looks, job | **Open:** not as expected ([R-UI-61](../reviews/ui.md)) |
| [Repeated orders](#repeated-orders) | 0.10 | 1 | job | Reworked, nothing said since |
| [Summary, the picks](#summary-the-picks) | 0.9 | 5 | looks | Accepted |
| [PDF viewer](#pdf-viewer) | 0.9 | 2 | looks, words | Accepted |

The 0.9 entries are counted from the commits and [the decisions](../software-design/decisions/ui-screens.md): the
messages themselves are gone, so a look may be missing.

## Parse rules

Built in 0.10.0-alpha.14, its boxes redone in alpha.16. Look 1 (2026-12-16): *"i think the parser page looks ugly,
some other dialog uis are fine"*.

What the pictures show (the builder's reading, not the owner's words):

- It was drawn from the file: one group for each part of `parser.toml`. The same ten couriers stand twice, under
  *Couriers* and again under *Label profiles*.
- It copies Settings, which is for a few different settings. Here are ten rows alike, with the same line under
  nearly each (*1 label profile*) and the same **Change** a whole screen away from the name.
- Seven rows fill the small screen; the rest is below. What the owner comes for, a courier that is not read, is
  not marked.

## Warnings after a read

The card on New batch and Sort, built in 0.10.0-alpha.12
([D-UI-39](../software-design/decisions/ui-screens.md)). Asked for beforehand: *"WHEN SHOWING WARNINGS OR ERROR,
NEVER SHOW A WALL OF TEXT OR MESSY TEXT. IT HAS TO BE DISPLAYED NICELY."* Look 1 (2026-12-16): *"it isnt like what
i expected. looks ugly at first glance, but i need to look more into it"*.

What the pictures show (the builder's reading, not the owner's words):

- The owner's typed list became a bulleted list, up to eight whole lines in amber, none more important than another.
- The counts stand inside the sentences, some at the start and some in the middle, so they cannot be compared.
- **Details** opens a table that scrolls inside a page that scrolls, and no line of the summary leads to its rows.
- The file list does not say which file has the problems.

## Repeated orders

Look 1 (2026-12-14): what each choice meant was unclear, *"the ui itself is a bit confusing"*, and *"this ui doesnt
fit well for both cases. it needs rework"*. Settled on the file list instead
([D-UI-35](../software-design/decisions/ui-screens.md)).

## Summary, the picks

All in one evening, 2026-12-09 ([D-UI-31](../software-design/decisions/ui-screens.md)).

| # | The owner asked for | Cause | Built |
|---|---|---|---|
| 1 | The table looks ugly, a better layout | looks | Variations in boxes side by side, 502219f |
| 2 | Harder to see than the table: the table back, the item's name on every row | looks, lost | 88320b1 |
| 3 | An opened item's variations too far from their units: like a tree | looks | With lines from the item, 5390cff |
| 4 | A tree without the lines | words | Indented only, 6bbfd92 |
| 5 | Cards of the variations, drawn on the owner's asking: uglier than expected | wish | Dropped, the table kept |

**Not to be drawn again:** variations in boxes side by side; lines from an item to its variations; a card for each
variation; a blank under a repeated item's name.

**What would have saved the most:** pictures of three arrangements in the first answer, not one build at a time.

## PDF viewer

0.9.0-alpha.6 to alpha.9 ([D-UI-26](../software-design/decisions/ui-screens.md)).

| # | The owner asked for | Cause | Built |
|---|---|---|---|
| 1 | Just wide enough for the page, not the whole window; the button *Open with default app* | looks, words | 6f8c6e2 |
| 2 | A little wider: on a label's width **Print** was only in the ⋯ menu | lost | 8724074 |
