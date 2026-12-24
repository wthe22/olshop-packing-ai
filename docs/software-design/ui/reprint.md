# Reprint

The labels a printer skipped or spoiled, printed again until each one is right. The owner has just printed a
group PDF and holds the paper. A spoiled label shows its Order ID and tracking ID, a skipped one only the labels
printed before and after it; which page each is, the owner may not know. **Reprint** on the [Day](day.md) screen
opens the page over it, for the open date.

```
┌ Reprint · Wed, 7 Oct ─────────────────────────────────────────────────────────────── [×] ┐
│ ┌───────────────────────┐ ┌────────────────────────────────────────────────────────────┐ │
│ │ Batch 2         pages │ │ (2-A) Sepatu                                               │ │
│ │ ▌ 2-A Sepatu       35 │ ├────────────────────────────────────────────────────────────┤ │
│ │   2-Z Lainnya      41 │ │ [1234               1 of 2] Pages [7, 9, 11-12     ] [Add] │ │
│ │ Batch 1               │ │ ‹ Page 9 ›            [Add] (7 ×) (11–12 ×) (26–27 ×)      │ │
│ │   1-A Sepatu      180 │ │ 580000000000000001          Press × on what printed        │ │
│ │   1-B Spion &      36 │ │ JY0000001234                properly.                      │ │
│ │   1-Z Lainnya     402 │ │ ┌─────────────────────────┐                                │ │
│ └───────────────────────┘ │ │ the page, drawn whole   │                                │ │
│                           │ └─────────────────────────┘                                │ │
│                           ├────────────────────────────────────────────────────────────┤ │
│                           │ 5 pages to reprint                                 [Print] │ │
│                           └────────────────────────────────────────────────────────────┘ │
└──────────────────────────────────────────────────────────────────────────────────────────┘
```

What the owner does: picks the PDF; types the pages, or finds each by its label, looks at it and adds it; presses
**Print**, looks at the paper, takes off what came out right, and presses **Print** again for the rest, until
nothing is left.

- **The list** holds the date's group PDFs under their batch, the newest on top, as the Day screen, one picked
  at a time. A group PDF that shows *⚠ missing* or *PDF deleted* there is not in it. None is picked at first:
  *Choose the PDF that did not print properly.* At the right of
  each stand its pages, numbers under each other, with *pages* over them once.
- **The page shown**, beside the pages to reprint, so the owner is sure it is the right one:
  - **Order ID or tracking ID**, the box, finds a page by its label, in the PDF picked only. A part of an ID is
    enough, such as its last digits; spaces and upper or lower case do not count. The page is shown while the
    owner types. *1 of 2* in the box says that more than one label has it; Enter, or a press on it, shows the
    next one.
  - *Not in this PDF* says that no label has it. The page shown stays, but **Add** is off, as it is not the one
    sought; showing another page empties the box.
  - **‹** and **›** show the page before and the page after, for a label that never came out: the owner finds the
    one printed before it and presses **›**.
  - **Add** makes the page shown a chip. It is off while the page is in the list. The box is then ready for the
    next label.
  - Under them the page's Order ID and tracking ID, as saved. A label that fills more than one page has them after
    it, *Pages 4–5*, as the page after its first is still the same label.
  - Then the page drawn whole, as tall as the window has room for. A press on it opens the PDF there in the
    [app's viewer](day.md), to read it large. *Page 9 cannot be shown.* stands in its place when it cannot be
    drawn. Beside a long list of chips the page scrolls along, and a press on a chip brings its number and IDs into
    view.
  - Picking a PDF shows its page 1; adding typed pages shows the first of them, and a press on a chip's number
    shows its page.
- **Pages** takes single pages and ranges, *7, 9, 11-12*, separated by commas or spaces. **Add**, or Enter,
  makes each a **chip**: its number, or the first and last of its range, with a **×** beside it. The chips
  stand in page order, and the box is empty for the next ones.
- A page is its place in the PDF, counted from 1, as the PDF viewer and the print preview count them.
- When one thing typed is wrong none of it is added; the text stays, and the reason stands under the box, a
  page the PDF does not have before one that is listed twice:

  | Typed | Said |
  |---|---|
  | *abc*, *0*, *13-* | *13- is not a page or a range of pages.* |
  | *41*, in a PDF of 35 pages | *There is no page 41: this PDF has 35 pages.* |
  | *13-6* | *13-6 runs backwards: type 6-13.* |
  | *7*, while *7* is a chip | *Page 7 is already in the list.* |
  | *12*, while *11–12* is a chip | *Page 12 is already in 11–12: take that off first.* |

- **Print** makes one PDF of every page in the list, in page order, and opens the print preview over it, as the
  Day screen's **Print** does. What is still in the box is added first; when it is wrong, nothing is printed. A
  group PDF that is not in the folder is made again first, already when it is picked, to show its pages
  ([a missing output](../app/search.md#a-missing-output)).
  Each page is checked against the group PDF's before the preview opens
  ([verification](../app/verification.md#what-it-checks-at-a-reprint)); one that differs prints nothing, and why
  stands under the box.
- **×** takes its chip off: those pages printed properly. The preview does not say what came out of the printer,
  so only the owner takes a chip off. The next chip moves under the pointer, so the second press of a double
  click takes nothing off. Of a range that came out in part, the owner takes the range off and types
  what is left.
- The foot counts what **Print** prints, the box's pages too, *6 pages to reprint*, and at the end *No pages to
  reprint*.
- **Leaving**, by the page's **×**, `Esc`, a click beside it or another PDF of the list, asks while a page is
  left, the box's pages too: "Discard the pages to reprint?" — "6 pages of 2-A are still to reprint. The list is
  not kept." [Discard] [Cancel].
- **Nothing is kept.** The list is gone when the page closes, no file of the date is written, and neither the
  *Sent* mark nor the **Printed** tick changes: the owner ticks **Printed** on the Day screen once the group is
  done.
- **The button** stands in the Day screen's bar, as printing errors are rare and a row's room is for daily use.
  It is off while no group PDF of the date can be printed, and is not there where **Print** is not: in
  read-only mode, on a date made read only, and on a date with all PDFs deleted.
