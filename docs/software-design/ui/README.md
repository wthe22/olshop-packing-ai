# PC app screens

The screens of the PC app ([app/](../app/README.md)). One window, designed for the owner's workstation: a
15-inch 1920 × 1080 screen at 125 % scaling, so a full window is about 1536 × 800 points. Every screen also
works on a 1366 × 768 screen at 125 % (about 1093 × 580): it wraps and stacks rather than squeezing a
column. Sketches show the English texts and made-up names, IDs and counts.

| Screen | Content |
|---|---|
| [Panel](panel.md) | The side panel: the dates of every account |
| [Day](day.md) | The start screen: the batches of the open date, printed ticks, revert, amend, the day summary and the files card |
| [Reprint](reprint.md) | The pages of a group PDF the printer skipped or spoiled, printed again until each is right |
| [New batch](new-batch.md) | Choosing the label files, reading them with the stops under their file, the logo and shop prompts |
| [Repeated orders](duplicates.md) | The orders that appear more than once in a batch, settled on the New batch file list: a file printed again, and the copy that stays |
| [Sort](sort.md) | The sort rule, the label groups, the per-batch changes (*Custom*) and Save |
| [Messages](messages.md) | Every stop message and warning, and what to do |
| [Sort rules](sort-rules.md) | The boxes editor for the sort rules of `config.toml` |
| [Summary](summary.md) | A batch's or the open date's summary in the app, without a PDF |
| [Search](search.md) | Finding saved orders, their trace, and **Open** |
| [Stats](range-summary.md) | The orders of a week, a month or every date: figures, orders per day, accounts, couriers, items |
| [Reminders](reminders.md) | The orders to look out for, each with its notes and where it is printed |
| [Shops](shops.md) | The accounts with their shops, and the separators of item names |
| [Cleanup](archive.md) | Old dates without their PDFs: each date's size, deleting PDFs by hand and on its own |
| [Parse rules](parse-rules.md) | How labels are read, from `parser.toml`: the couriers, the Order ID, the ship-by date, the packing list |
| [Settings](settings.md) | The theme, the data folder, *About* and the changelog |
| [Check data](check-data.md) | Every date's saved orders against their labels read again: what differs, **Fix** and **Fix all** |
| [Start](start.md) | The first start: the data folder |

## Daily use in one picture

```
 Day ──[New batch]──► New batch ──[Read labels]──► (reading…) ──► Sort ──[Save batch]──► (writing, verifying)
  ▲                    choose files                    sort rule, adjust groups                 │
  └──────────────────────────────── back to the Day screen, new batch shown ◄───────────────────┘
 From the Day screen: [Open] a file to print it · the printed tick · [Reprint] · [Amend] / [Revert] the newest batch ·
 [Search] · [Stats] · [Reminders] · [More]: [Shops], [Sort rules], [Parse rules], [Settings] · the panel: another date
 Between (reading…) and Sort: the logo prompt, the shop prompt for a shop no account lists, and Repeated
 orders when an order appears twice.
```

A normal batch: **New batch** → **Add files** → **Read labels** → (the plan is the sort rule, as every day)
**Save batch** → **Open** each group PDF to print.

## Window frame

```
┌────────────────────────────────────────────────────────────────────────────────────────┐
│ [▯] ◈ Packing v0.13                             Search   Stats   Reminders   ⋯ More    │
├───────────────────────────────────────────────────────────────────────┬──────────────┬─┤
│                               (the current screen)                    │ Shops        │ │
│                                                                       │ Sort rules   │ │
│                                                                       │ Parse rules  │ │
│                                                                       │ Settings     │ │
│                                                                       └──────────────┘ │
└────────────────────────────────────────────────────────────────────────────────────────┘
```

- **[▯]** shows or hides the [panel](panel.md) (also `Ctrl+B`).
- **Packing v0.13** is the window title and the title bar of every screen: the program's name and its version
  from the one place ([Settings › The version](settings.md#the-version)).
- **The open date** is the [Day](day.md) screen's title: it says where everything is saved. Changing the
  date while a draft is open asks first ("Discard the batch being prepared?").
- **Search**, **Stats** and **Reminders** stand in the title bar; **More**, at its end, opens a menu with the
  screens not used every day: **Shops**, **Sort rules**, **Parse rules** and **Settings**. The menu closes as
  [every menu](panel.md#the-panel) does. While one of the four is open, **More** has the open screen's colour.
- Each opens over the current screen; the **×**, a click beside it or `Esc` returns to it (an open draft is kept and
  recounted). The bar's buttons always show their words, as the window is never narrower than 1024 px, so they have no
  tooltip.
- The theme (**Light**, **Dark** or **System**) is chosen in [Settings](settings.md) ([D-UI-8](../decisions/ui.md)).

## The look

Warm neutrals in a light and a dark set, after Claude Code's own window ([D-UI-11](../decisions/ui.md)):
charcoal layers and cream text in the dark set, ivory and white in the light one. A clay-orange accent marks
the main button, the open date and the ticks; the logo's blue marks the group codes (`2-A`, `A`) and the
links; green is what is done (the **Printed** tick, a saved line); amber a warning;
red an error.
Content sits in **cards**: rounded, with a soft shadow, a shaded head where a card has one, a thin rule
between its rows. The title bar and the panel are the darkest layer (in the light set, the ivory one).

## Questions, waits and how things are written

- **A question** before an action that deletes or redoes something is the app's own dialog, never
  Windows' message box: a title that asks ("Amend batch 2?"), a text that says plainly what will
  happen and any side effect, the button that does it, a second one when there are two ways to do it,
  and **Cancel**. Enter answers with the first button, `Esc` with **Cancel**.
- **A warning** is a question before something is deleted, thrown away or put into a day that is not
  today, and the dialog of a check that failed: the warning icon stands before its title, no button
  stands out, and Enter answers with **Cancel**, so it is not passed by a press too soon. Nothing more:
  no colour over the dialog, no second question. A question that loses nothing (**Amend**, **Fix**,
  **Change folder**) has no icon, so the icon keeps its meaning.
- **The same icon** stands before *Problems* and *Warnings* of a read, the warnings, errors and missing
  inputs of a Day card, the *2 days ago* of a batch being made, a date's file that was changed or cannot be read, and a start that
  cannot go on as usual.
- **An error** of an action (a file open in another program, a folder that cannot be written) stands on
  a red bar over the title bar, in view wherever the screen is scrolled to and over the screens that
  open over it. It goes with its **×** and with the next action.
- **Leaving what is not saved** asks first, whichever way it is left: a batch being prepared, by another
  date or by closing the window; a form of Sort rules, Parse rules or Shops, by its tabs, **×**, `Esc`,
  a click beside it or closing the window; the pages of Reprint. A form asks *Save the changes?* [Save]
  [Discard] [Cancel], Enter answering **Save**. A save that is refused leaves nothing: the form stays and says
  why. With a box empty or wrong **Save** is off and the question says so (*The changes cannot be saved yet: a box is
  empty or wrong.*). A read of labels that ends under an open screen leaves it open.
- **A button** says what it does, in the owner's words: *Add*, *Save*, *Discard*, *Delete*, *Rename*. It
  never names its target (not *Add to Wed, 7 Oct*, not *Delete account*, not *Open order 3*): the title and
  the place say what it acts on (R-UI-51). Where its word could be read two ways beside another button, the
  button says how: *Open with default app* in the PDF viewer, beside the app's own *Open*
  ([D-UI-26](../decisions/ui-screens.md)).
- **A tooltip** is a label, worded as a button is. On an icon, a mark or a tick box with no word it says what a
  press does (*Mark as done*, *Remove from the list*); on a greyed control, why it is off and what to do (*Read
  only is on. To turn it off, use the switch at the bottom of the page*); a button whose own word says it has
  none, nor a switch, whose state stands in words beside it. It never
  says the file, the date, the page or the count under the pointer (not *Print 1-A Sepatu.pdf*, not *Delete page
  33*, not *Open Wed, 7 Oct 2026*): where the action alone is not clear, *this page*, *this date*, *this PDF*.
  The one name in a tooltip is the whole of a name cut short with *…*.
- **A wait**: a file the owner waits for (a summary saved, an output written again) shows a dialog with its
  line and a moving bar once it takes longer than a moment, over a backdrop that takes the clicks; a second
  click while it is written starts nothing.
- **Dates** read *Wed, 21 Oct* (*Wed, 21 Oct 2026* in the title bar); **a time** always carries its word
  (*saved 09:12*, *made 09:40*, *downloaded 11:02*), never a bare `09:12`.
- **A hash or a pattern** (a logo's hash, a tracking-ID form, the rules file) is set in monospace.
