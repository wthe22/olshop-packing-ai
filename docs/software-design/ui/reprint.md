# Reprint

The labels a printer skipped or spoiled, printed again until each one is right. The owner has just printed a
group PDF and holds the paper. A spoiled label shows its Order ID and tracking ID, a skipped one only the labels
printed before and after it; which page each is, the owner may not know. **Reprint** on the [Day](day.md) screen
opens the page over it, for the open date, with the Day screen's chip: *today*, or *2 days ago*.

```
┌ Reprint · Wed, 7 Oct (today) ─────────────────────────────────────────────── [×] ┐
│ ┌──────────────────────────┐ ┌──────────────────────────┐ ┌────────────────────┐ │
│ │ Batch 2    Pages Printed │ │                          │ │ Search             │ │
│ │ ▌2-A Sepatu    35   Sent │ │                          │ │ [1234      1 of 2] │ │
│ │  2-Z Lainnya   41    —   │ │                          │ │ |‹ ‹ [9] / 35 › ›| │ │
│ │ Batch 1                  │ │                          │ │ 2610030000EF [Add] │ │
│ │  1-A Sepatu   180    ✓   │ │                          │ │ JY0000001234       │ │
│ │  1-B Spion     36    ✓   │ │  the page, drawn whole,  │ ├────────────────────┤ │
│ │  1-Z Lainnya  402    ✓   │ │  over the whole height   │ │ Pages to reprint   │ │
│ └──────────────────────────┘ │                          │ │ [-3, 7, 11-1][Add] │ │
│                              │                          │ │ ‹  ›  ×            │ │
│                              │                          │ │ (1–3 ×) (7 ×)      │ │
│                              │                          │ │ (11–12 ×)          │ │
│                              │                          │ ├────────────────────┤ │
│                              │                          │ │ 6 pages    [Print] │ │
│                              └──────────────────────────┘ └────────────────────┘ │
└──────────────────────────────────────────────────────────────────────────────────┘
```

What the owner does: picks the PDF; types the pages, or finds each by its label, its number or its neighbour,
looks at it and adds it; presses **Print**, goes through the list page by page with the paper in hand, takes off what
came out right, and presses **Print** again for the rest, until nothing is left.

- **The sizes.** The owner works in the program's window (about 1026 × 700) as often as maximized, so the page
  opens over the whole height of the window, the bar's too, and nothing in it scrolls. It has three columns with
  clear room between them: the list, the page shown, and what is typed and pressed. The page shown is the largest
  and stands in the middle, as tall as the window allows; the list is a slim side bar, just wide enough for its
  names on one line beside the scroll bar, so only a very long one breaks; its codes are small chips. Only a list longer
  than its room scrolls, in its own place: the PDFs from about 20 lines on, or the chips from about 7 rows on.
- **The list** holds the date's group PDFs under their batch, the newest on top, as the Day screen, one picked
  at a time. A group PDF that shows *⚠ missing* or *PDF deleted* there is not in it. Each line has its code (`2-A`)
  and its name in columns, so the names start under each other; a line parts one batch from the next. At the right,
  under *Printed*, stands a green ✓ when the group PDF is ticked **Printed** on the Day screen, *Sent* when it only
  shows *Sent 10:42* there (**Print** was pressed, the tick is not set; the time is in its tooltip), and a dash when
  neither. Before that stand its pages, numbers under each other and apart from the scroll bar, with *Pages* over them once. None is picked at
  first: *Choose the PDF that did not print properly.*
- **Search**: the box *Order or tracking ID* finds a page by its label, in the PDF picked only, so the owner is sure it
  is the right one:
  - A part of an ID is enough, such as its last digits; spaces and upper or lower case do not count. The page is
    shown while the owner types. *1 of 2* in the box says that more than one label has it; Enter, or a press on it,
    shows the next one.
  - *Not in this PDF* says that no label has it. The page shown stays, but **Add** is off, as it is not the one
    sought; showing another page empties the box.
  - **‹** and **›** show the page before and the page after, for a label that never came out: the owner finds the
    one printed before it and presses **›**. The keys **←** and **→** do the same, and are named in their tooltips. In
    a box they move the caret, as in any program, and turn no page; right after a PDF is picked the caret is in the
    Search box, so a click outside the boxes comes first. Under a question or the viewer they turn nothing. They go
    through the PDF, never through the list.
  - **|‹** and **›|** at the two ends of the row show the PDF's first and last page. They are off on that page, and
    have no key.
  - The number between them, *9 / 35*, is a box: a page typed there is shown while the owner types. What is no
    page of the PDF, *41* of 35, stays there marked red, and **Add** is off, as the page shown is not the one meant;
    showing another page puts its number there again.
  - **Add** makes the page shown a chip. It is off while the page is in the list. The box last typed in is then ready
    for the next one.
  - Under them the page's Order ID (both of a [label of two orders](../labels/reading.md#a-label-of-two-orders), one under the other; **Search**
    finds it by either) and tracking ID, as saved, a line each, with **Add** at their right, over the one of the
    pages typed: the row of the arrows has no room for it in a small window. A label that fills more than one page
    has them after it, *Pages 4–5*, as the page after its first is still the same label.
- **The page shown** is drawn whole and sharp. A press on it opens the PDF there in the [app's viewer](day.md).
  *Page 9 cannot be shown here. Click to open it in the viewer.* stands in its place when it cannot be drawn: the
  viewer draws it its own way, and makes a PDF that is gone again first. Picking a PDF shows its page 1; adding
  typed pages shows the first of them, and a press on a chip's number shows its page.
- **Pages to reprint**: its box takes single pages and ranges, separated by commas or spaces: *7*; *11-12*; *30-*, from page 30 to the
  end; *-3*, pages 1 to 3. **Add**, or Enter, makes each a **chip**: its number, or the first and last of its
  range (*30–35*), with a **×** beside it. A space at one side of a dash only, *30- 7*, parts what would run
  backwards: 30 to the end, and 7. The chips stand in page order, and the box is empty for the next ones.
- A page is its place in the PDF, counted from 1, as the PDF viewer and the print preview count them.
- When one thing typed is wrong none of it is added; the text stays, and the reason stands under the box until the owner
  types there again, a page the PDF does not have before one that is listed twice. Each line says *Nothing was added.*,
  as only one part is named; after **Print**, *Nothing was printed.*:

  | Typed | Said |
  |---|---|
  | *abc*, *0*, *1-2-3* | *abc is not a page or a range of pages. Nothing was added.* |
  | *41* or *41-*, in a PDF of 35 pages | *There is no page 41: this PDF has 35 pages. Nothing was added.* |
  | *13-6* | *13-6 is in the wrong order. Nothing was added. Type 6-13.* |
  | *9, 9*, or *7, 5-* | *Page 9 is typed twice. Nothing was added.* |
  | *7*, or *7, 9*, while *7* is a chip | *Page 7 is already in the list. Nothing was added.* |
  | *12*, while *11–12* is a chip; *10-12* names page 11 | *Page 12 is already in the list, in 11–12. Nothing was added.* |

- **Print** makes one PDF of every page in the list, in page order, and opens the print preview over it, as the
  Day screen's **Print** does. What is still in the box is added first; when it is wrong, nothing is printed. A
  group PDF that is not in the folder is made again first, already when it is picked, to show its pages ([a
  missing output](../app/search.md#a-missing-output)). Each page is checked against the group PDF's before the
  preview opens ([verification](../app/verification.md#what-it-checks-at-a-reprint)); one that differs prints
  nothing, and why stands under the box.
- **‹** and **›** over the chips, the same arrows as under **Search**, go through the pages of the list, each page of
  a range too, and show them, to compare with the paper. From a page that is not in the list they go to the nearest one
  of it. They are off at the ends of the list. They stand, with the **×** beside them, over the chips, so they do not
  move as chips come and go, and are there while the list has a page.
- The chip that holds the page shown is marked, in the colours of the PDF picked at the left. No chip is while the page
  shown is not in the list.
- The **×** beside the arrows takes the page shown off the list: it printed properly. The next page of the list is
  then shown. After the last one the page shown stays, and this **×** is off, so it never comes to stand on a page already
  looked at. A range loses that page only: 32 taken out of *30–35* leaves *30–31* and *33–35*. It is off while the page
  shown is not in the list, and while what is typed in **Search** or as the page number is not the page shown.
- The **×** on a chip takes the whole chip off: those pages printed properly.
- The preview does not say what came out of the printer, so only the owner takes pages off. The next page, or the next
  chip, comes under the pointer, so the second press of a double click on either **×** takes nothing off.
- The foot counts what **Print** prints, the box's pages too, *6 pages*.
- **Mark as done** stands in place of **Print** while the list and the box are empty, so also right after a PDF is
  picked: it sets the [**Printed** tick](day.md) of the PDF, whose ✓ the list shows at once, and the page stays open for
  the next PDF. On a PDF that is ticked the button is **Mark as not done**, which takes the tick off; a PDF that was
  sent then shows *Sent* again. The second press of a double click does nothing. On a past date whose
  [**Read only**](day.md) is on it is off, as the tick is there. A tick that could not be written stays as it was, and
  why stands under the box.
- **Leaving**, by the page's **×**, `Esc`, a click beside it or another PDF of the list, asks while a page is
  left, the box's pages too: "Discard the pages to reprint?" — "6 pages of 2-A are still in the list. The list will be
  lost." [Discard] [Cancel].
- **Nothing of the list is kept.** It is gone when the page closes, and printing from it changes neither the *Sent*
  mark nor the **Printed** tick: only the owner's press on **Mark as done** or **Mark as not done** does.
- **The button** stands in the Day screen's bar, as printing errors are rare and a row's room is for daily use.
  It is off while no group PDF of the date can be printed, and is not there where **Print** is not: in
  read-only mode, on a date made read only, and on a date with all PDFs deleted. On a past date whose
  [**Read only**](day.md) is on it works, but lists no PDF that would have to be made again.
