# Reminders

The orders the owner has to look out for, each with notes: an order whose label is not printed or not made
yet ([D-APP-73](../decisions/reminders.md)). **Reminders** in the title bar, after **Stats**, opens the list
over the current screen, in a panel as wide as Stats'. The same reminders stand on top of the
[Sort](sort.md) screen when a read holds their orders, and under their group PDF on the [Day](day.md) screen
once the batch is saved. They are kept in the data folder's [`app.toml`](../data/README.md#apptoml), so every
PC on the data folder has the same list.

```
┌ Reminders ─────────────────────────────────────────────────────────────────────────── [×] ┐
│ [Order ID          ] [Notes                                                      ] [ Add ] │
│ ┌───────────────────────────────────────────────────────────────────────────────────────┐ │
│ │ ORDER ID            ORDER                               NOTES                         │ │
│ │ 580000000000000001  Not found                           Buyer wants black, not pink.  │ │
│ │                                                         Check before packing.  [Edit] [×] │
│ │ [580000000000000014] Not found                         [Add bubble wrap.] [Save] [Cancel] │
│ │ 580000000000000009  Found  Tue, 6 Oct  3-A  p. 41       Send the receipt inside. [Edit] [×] │
│ │ 2610030000EFGH      Found  Sat, 3 Oct  1-B  p. 7–8      Two colours in one parcel. [Edit] [×] │
│ └───────────────────────────────────────────────────────────────────────────────────────┘ │
└───────────────────────────────────────────────────────────────────────────────────────────┘
```

- **Add**, or Enter in either box, adds the line; it is off while the *Order ID* is empty, and notes may be
  empty. The boxes are empty for the next one at once. An Order ID already in the list (spaces around it and
  upper or lower case do not count) adds nothing: *580000000000000014 is already in the list.* stands under
  the boxes, that order's line opens for editing with the cursor after its notes, and what was typed stays
  in the boxes.
- **Order** says where the order is:
  - **Not found**: no batch prints it.
  - *Found* with the date, the batch and group (*3-A*) and the page: a live batch prints it. The date opens
    that date's Day screen. The page opens the PDF there as **Open** on [Search](search.md) does: the group
    PDF, or the input PDF once the group PDF was deleted; *PDF deleted* stands in its place on a date with all
    PDFs deleted. An order printed on several dates shows the newest.
  - Empty while the order is looked for ([Found](#found)).
  - *Found* with its date alone, when that date's files cannot be read now.
- **The order of the lines**: not found first, then the newest date first.
- **Notes** are one line of text that wraps; the box grows with it, and a pasted line break becomes a space.
- **Edit** turns the line's Order ID and notes into boxes in its place, with **Save** (or Enter) and
  **Cancel** (or `Esc`); several lines may be open at once. Another Order ID is looked for again; one another
  line has is refused, the reason under the box.
- **×** asks "Delete the reminder for `<Order ID>`?" — "Its notes go with it. Saved labels are not changed."
  [Delete] [Cancel]. Only the owner takes a reminder off the list.
- With none: *No reminders yet.*
- **Read-only** shows the list, without the boxes, **Edit** and **×**. An `app.toml` that does not read, or
  is of a newer format, is said in the list's place, and is never written over
  ([Messages](messages.md#opening)); the Sort and Day screens then show no reminder.

## Found

**Found means printed in a live batch.** A copy left out does not count. A reminder keeps `found_date` only;
the batch, the group and the pages are read from that date's files each time they are shown.

| When | The reminder |
|---|---|
| A batch is saved or amended, a **Fix** gives an order its Order ID, a **Resume** finishes a change | Each reminder whose order the date prints now is found on that date ([04 Save](../workflow/04-save.md#15-move-the-rest-in)) |
| **Add**, or **Edit** to another Order ID | Its order is looked for on every date, the newest first |
| The list opens and an order is not on its date any more (a revert, an amend without it) | It is looked for again the same way, and is *Not found* when no date prints it. Its notes stay |

The list reads the `pages.csv` of each different `found_date` once. Looking through the dates reads them from
disk one at a time, on its own thread, and the page stays usable meanwhile.
