# Saving, printing and several batches

Continues [A day's batches](02-a-day.md#a-normal-batch-step-by-step).

## Saving and the check

**Save batch** copies the label files into the date's folder, writes the group PDFs, and then a separate checker reads every written page back and compares it with the
source pages and the plan: a doubled, missing, swapped or foreign page is caught before you print.
The stage and a progress bar show while it runs (*Copying the input PDFs*, *Writing file 2 of 3*, *Checking the output PDFs*, *Saving*).

When the checker finds something, a dialog lists the errors and the warnings apart:

- **Save anyway** saves the batch; its card then shows "Saved with 2 errors ▸" until it is amended or
  reverted.
- **Cancel** keeps the batch on the Sort screen.

## After saving

![The Day screen after saving](images/05-day.png)

The new batch is on top with a green line "Batch 3 saved: 3 group PDFs." **Print** or
**Open** each group PDF and print them. Press **Summary** to see the summary, made from the saved orders;
**Save to PDF** there saves it where you choose. Its first page lists
the labels per courier by name, the accounts of the batch with their orders and units, the warnings, the
label files read (each with its orders, how many of them share a label with another, its pages left out, and the errors and warnings that
name it, under it) and the sort rule with how its labels are ordered and each group's filter; then each
group's order contents, numbered `A-1`, `A-2`, … in the
order the group PDF prints them, under a line that says how the group's labels are ordered ("Labels: Read
order", or the order you set in words); then what to take from stock. The Summary screen shows the same
line under each group.

- **3 copies left out ▸** on a card opens a table of each copy left out, its file and pages, and the copy
  kept (or *batch 1's copy* for an order saved earlier in another batch), then any pages in no copy and why.
  Each open list has a small head, so two open lists stay apart. **1 input PDF missing ▸** lists the input PDFs gone from the
  date's folder (an amend cannot use them) or changed since they were saved (used as they are).
- A group PDF that is gone from the date's folder shows **Print** and **Open** greyed: press one and the
  file is made again from the stored input PDFs, checked like the original, then opened. *⚠ missing* with no
  button says an input PDF it is made from is gone or changed. *PDF deleted* says the date's PDFs were
  deleted on the Cleanup page.

## When the printer skips or spoils pages

Say a group PDF has 35 pages, and pages 7, 9, 11 and 12 did not come out, and 26 and 27 are smeared.

1. Press **Reprint** at the top of the Day screen and pick the group PDF.
2. Type the pages under **Pages to reprint**, `7, 9, 11-12, 26-27`, and press **Add**. Each page or
   range stands under the box with a **×**.
3. Press **Print**, then compare the paper with the pages of the list: press the first one's number to show it, and go
   on with the **›** over the list. When a page came out right, press the **×** beside the **›**; the next one is shown. The
   **×** on a range takes all of it off at once.
4. Press **Print** again for what is left, until the list is empty. Then press **Mark as done**: it is the **Printed**
   tick of the Day screen. **Mark as not done** takes it back.

There, `30-` is page 30 to the end and `-3` is pages 1 to 3. The page numbers are those of the PDF, as the
print preview shows them.

When you do not know the page, find it by its label: type its Order ID or tracking ID, or only the last
digits, under **Search**. The picture beside it shows the page found. For a label that never came out, find
the one printed before it and press **›**; the keys **←** and **→** do the same once you click outside the boxes.
The arrows with a bar, **|‹** and **›|**, go to the first and the last page. To go to another, type its number between
the arrows. Press **Add** beside the page's IDs to put the page shown in the list; press the picture to open it in the
viewer.

When only part of a range came out, take those pages off one by one: the rest of the range stays. Closing the
page, or picking another PDF, while pages are left asks first, and forgets them.

## Several batches a day

Do the same for each download; the batches of a date are numbered 1, 2, 3, one count for every account together. An order saved in a batch of
the date is left out of every later batch of that date, so reading a file again saves nothing twice.
