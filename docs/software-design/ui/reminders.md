# Reminders

The orders the owner has to look out for, each with notes: an order whose label is not printed or not made
yet ([D-APP-73](../decisions/reminders.md)). **Reminders** in the title bar, after **Stats**, opens the list
over the current screen, in a panel as wide as Stats'. The same reminders stand on top of the
[Sort](sort.md) screen when a read holds their orders, and under their group PDF on the [Day](day.md) screen
once the batch is saved. They are kept in the data folder's [`app.toml`](../data/README.md#apptoml), so every
PC on the data folder has the same list.

```
┌ Reminders ──────────────────────────────────────────────────────────────────────────────────── [×] ┐
│ ┌────────────────────────────────────────────────────────────────────────────────────────────────┐ │
│ │ [Order ID          ] [Notes                                                        ]   [ Add ] │ │
│ │ A reminder looks for its order from the day you add it until 7 days after.                     │ │
│ └────────────────────────────────────────────────────────────────────────────────────────────────┘ │
│ 3 reminders · 1 not printed · 1 still looking   │ 1 selected [Delete]                              │
│ ┌────────────────────────────────────────────────────────────────────────────────────────────────┐ │
│ │ ☐  ORDER               LABEL ↓               NOTES                                             │ │
│ ├────────────────────────────────────────────────────────────────────────────────────────────────┤ │
│ │ ☐  Toko Contoh         Wed 7 Oct 09:12       Tue 6 Oct 14:26                       [ Open    ] │ │
│ │    580000000000000001  1-B Spion             [Add 2 spare bolts.              ]    [ Delete  ] │ │
│ │    (J&T) JY0000001234  Pages 6–7 (Not printed)                                      Details ▾  │ │
│ ├────────────────────────────────────────────────────────────────────────────────────────────────┤ │
│ │ ☑  Not found           Looking until         Tue 6 Oct 16:40                                   │ │
│ │    580000000000000009  Tue 13 Oct            [Black, not pink.                ]    [ Delete  ] │ │
│ ├────────────────────────────────────────────────────────────────────────────────────────────────┤ │
│ │ ☐  Toko Contoh         Mon 5 Oct 09:48       Sun 4 Oct 09:10                       [ Open    ] │ │
│ │    580000000000000014  2-SH1 Sarung          [Notes                           ]    [ Delete  ] │ │
│ │    (SPX) SPXID0000014  Page 7 (Printed)                                             Details ▴  │ │
│ │      ┌───────────────────────────────────────────────────────────────────────────────────────┐ │ │
│ │      │       ITEM                                                   VARIANT     SKU          │ │ │
│ │      │  ×1   Sarung Tangan Motor Full Finger                        Hitam       SRG-01       │ │ │
│ │      └───────────────────────────────────────────────────────────────────────────────────────┘ │ │
│ └────────────────────────────────────────────────────────────────────────────────────────────────┘ │
└────────────────────────────────────────────────────────────────────────────────────────────────────┘
```

The page has [Search](search.md)'s box on top and the line that counts, then a table: a tick, **Order**,
**Label**, **Notes** and the line's buttons, three lines a reminder. The line that counts and the heads stay
in view as the page scrolls. In a small window the columns stand closer.

- **Add**, or Enter in either box, adds the reminder; it is off while the *Order ID* is empty, and notes may
  be empty. The boxes are empty for the next one at once. An Order ID already in the list (spaces around it
  and upper or lower case do not count) adds nothing: *580000000000000014 is already in the list.* stands
  under the box while that Order ID is in it, the cursor goes to that order's notes, and what was typed stays in
  the boxes.
- **The dates a reminder is for** are the one it was added on and the 7 after it; the line under the boxes
  says so. An order saved before or later is *Not found*, and the Sort and Day screens do not show the
  reminder with it.
- **Order**: the shop (the account, in italics, for a label with no sender), the Order ID, then the courier in
  a chip and the tracking ID, as Search says them. The Order ID and the tracking ID are in the code font.
- **Label** of a found order: the date and time its batch was last saved, which opens that date's Day screen;
  its group and the group's name; its page, and *Not printed* or *Printed* in a chip, the **Printed** tick of
  its group PDF on the [Day](day.md) screen. An order printed on several dates shows the newest.
- **Not found**: no batch prints it on the dates the reminder is for. *Not found* stands in the shop's place,
  and *Label* says *Looking until*, with the last of those dates under it; once that date has passed,
  **Stopped looking** and the date. The line that counts names the two apart. While the order is looked for
  ([Found](#found)) neither is said.
- **That date's files cannot be read now**: the Order ID and the date alone.
- **Notes**: above the box, when the reminder was added, *Thu 8 Oct 14:26*, the year in its tooltip. New notes
  keep it. A reminder made by 0.11.0-alpha.10 has none, and is for every date. The box is one line and grows
  with its text; a pasted line break becomes a space. Enter, or leaving the box, saves them; `Esc` puts the
  saved ones back. When they cannot be saved, the reason stands under the boxes on top and what was typed stays: *The
  notes were not saved: 580000000000000014 is no longer in the list.* once another copy of the app deleted it.
- **The buttons**, one under another: **Open**, **Delete** and **Details**. A line with no order has **Delete**
  alone, on its second line.
- **Open** is Search's: the group PDF at the label's page, or the input PDF once the group PDF was deleted. On
  a date with all PDFs deleted it is greyed, *PDF deleted* its tooltip.
- **Details** opens the order's items under the line, and closes them: a framed table of its own, a small step
  in from the order, not on the list's columns. Its heads are **Item**, **Variant** and **SKU**, the quantity has
  none, as the contents opened on [Sort](sort.md) and [Day](day.md); a line an item, and the **Total** Search
  would show.
- **The order of the list**: a click on *Order*, *Label* or *Notes* sorts by the Order ID, the label or when
  the reminder was added, and another turns it around. *Label* starts with the ones found and not printed,
  then the ones not found, the newest made first, then the newest date; *Notes* with the oldest; *Order* with
  the lowest. The page opens sorted by *Label*. Their tooltips say it: *Sort by Order ID*, *Sort by print status,
  then date*, *Sort by date added*.
- A [label of two orders](../labels/reading.md#a-label-of-two-orders) is found by either of its Order IDs; the line shows the one typed.
- A wrong **Order ID** is deleted and added again.
- **Delete** asks "Delete the reminder for `<Order ID>`?" — "Notes will be deleted." [Delete] [Cancel]. Only the owner takes a reminder off the list.
- **Several at once**: each line has a tick, the heads one for all, and **Shift** ticks the lines between. While
  some are ticked *2 selected* with a **Delete** stands beside the line that counts, away from the lines' own,
  which asks once: "Delete 2 reminders?"
- With none: *No reminders yet.*
- **Read-only** shows the list, **Open** and **Details**, without the boxes, the ticks and **Delete**, the notes
  as text. An `app.toml` that does not read, or is of a newer format, is said in the list's place, and is never
  written over ([Messages](messages.md#opening)); the Sort and Day screens then show no reminder.

## Found

**Found means printed in a live batch.** A copy left out does not count. A reminder keeps `found_date` only;
the batch, the group and the pages are read from that date's files each time they are shown.

| When | The reminder |
|---|---|
| A batch is saved or amended, a **Fix** gives an order its Order ID, an interrupted change is finished | Each reminder that is for the date and whose order the date prints now is found on it ([04 Save](../workflow/04-save.md#15-move-the-rest-in)) |
| **Add** | Its order is looked for on the dates the reminder is for, the newest first |
| The list opens and an order is not on its date any more (a revert, an amend without it) | It is looked for again the same way, and is *Not found* when no date prints it. Its notes stay |

The list reads the files of each different `found_date` once, and the rules files for the
couriers' names and the accounts. Looking through the dates reads them from
disk one at a time, on its own thread, and the page stays usable meanwhile.
