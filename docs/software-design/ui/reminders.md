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
│ 4 reminders · 2 not found                                                                          │
│   Order ID             Created            Label ↓                                                  │
│ ┌────────────────────────────────────────────────────────────────────────────────────────────────┐ │
│ │ 580000000000000001   Thu, 8 Oct 14:26   Not found                                   [Edit] [×] │ │
│ │ ────────────────────────────────────────────────────────────────────────────────────────────── │ │
│ │ Buyer wants black, not pink. Check before packing.                                             │ │
│ └────────────────────────────────────────────────────────────────────────────────────────────────┘ │
│ ┌────────────────────────────────────────────────────────────────────────────────────────────────┐ │
│ │ [580000000000000014] Wed, 7 Oct 09:10   Not found                              [Save] [Cancel] │ │
│ │ ────────────────────────────────────────────────────────────────────────────────────────────── │ │
│ │ [Add bubble wrap.                                                                            ] │ │
│ └────────────────────────────────────────────────────────────────────────────────────────────────┘ │
│ ┌────────────────────────────────────────────────────────────────────────────────────────────────┐ │
│ │ 580000000000000009   Mon, 5 Oct 16:40   Tue, 6 Oct 3-A Sepatu page 41        [Open] [Edit] [×] │ │
│ └────────────────────────────────────────────────────────────────────────────────────────────────┘ │
│ ┌────────────────────────────────────────────────────────────────────────────────────────────────┐ │
│ │ 2610030000EFGH       Fri, 2 Oct 08:05   Sat, 3 Oct 1-B Tas pages 7–8    PDF deleted [Edit] [×] │ │
│ └────────────────────────────────────────────────────────────────────────────────────────────────┘ │
└────────────────────────────────────────────────────────────────────────────────────────────────────┘
```

The page is made of [Search](search.md)'s parts: the box on top, the line that counts, and a card for each
reminder under one line of heads, its notes across the card.

- **Add**, or Enter in either box, adds the reminder; it is off while the *Order ID* is empty, and notes may
  be empty. The boxes are empty for the next one at once. An Order ID already in the list (spaces around it
  and upper or lower case do not count) adds nothing: *580000000000000014 is already in the list.* stands
  under the box, that order's card opens for editing with the cursor after its notes, and what was typed
  stays in the boxes.
- **The dates a reminder is for** are the one it was added on and the 7 after it; the line under the boxes
  says so. An order saved before or later is *Not found*, and the Sort and Day screens do not show the
  reminder with it. After those days a reminder not found stays *Not found*: *Created* tells the owner it can
  be deleted.
- **Created**: when it was added, *Thu, 8 Oct 14:26*, the year in its tooltip. An edit keeps it. A reminder
  made by 0.11.0-alpha.10 has none: *Created* is empty, and it is for every date.
- **Label** says where the order's label is:
  - The date, the batch and group (*3-A*), the group's name and the page, as Search says them: a live batch
    prints it. The date opens that date's Day screen. An order printed on several dates shows the newest.
  - **Not found**: no batch prints it on the dates the reminder is for.
  - Empty while the order is looked for ([Found](#found)).
  - The date alone, when that date's files cannot be read now.
- **Open** is Search's: the group PDF at the label's page, or the input PDF once the group PDF was deleted. On
  a date with all PDFs deleted *PDF deleted* stands in its place, and *Label* still says the page.
- **The order of the cards**: a click on *Order ID*, *Created* or *Label* sorts by it, and another turns it
  around. *Label* starts with the ones not found, the newest made first, then the newest date; *Created* with the oldest; *Order ID*
  with the lowest. The page opens sorted by *Label*.
- **Notes** are one line of text that wraps; the box grows with it, and a pasted line break becomes a space.
- **Edit** turns the Order ID and the notes into boxes in the card, with **Save** (or Enter) and **Cancel**
  (or `Esc`); several cards may be open at once. Another Order ID is looked for again; one another reminder
  has is refused, the reason over the notes.
- **×** asks "Delete the reminder for `<Order ID>`?" — "Its notes go with it. Saved labels are not changed."
  [Delete] [Cancel]. Only the owner takes a reminder off the list.
- With none: *No reminders yet.*
- **Read-only** shows the list and **Open**, without the boxes, **Edit** and **×**. An `app.toml` that does not read, or
  is of a newer format, is said in the list's place, and is never written over
  ([Messages](messages.md#opening)); the Sort and Day screens then show no reminder.

## Found

**Found means printed in a live batch.** A copy left out does not count. A reminder keeps `found_date` only;
the batch, the group and the pages are read from that date's files each time they are shown.

| When | The reminder |
|---|---|
| A batch is saved or amended, a **Fix** gives an order its Order ID, a **Resume** finishes a change | Each reminder that is for the date and whose order the date prints now is found on it ([04 Save](../workflow/04-save.md#15-move-the-rest-in)) |
| **Add**, or **Edit** to another Order ID | Its order is looked for on the dates the reminder is for, the newest first |
| The list opens and an order is not on its date any more (a revert, an amend without it) | It is looked for again the same way, and is *Not found* when no date prints it. Its notes stay |

The list reads the `pages.csv` of each different `found_date` once. Looking through the dates reads them from
disk one at a time, on its own thread, and the page stays usable meanwhile.
