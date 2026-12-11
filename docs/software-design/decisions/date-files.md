# Decisions: a date's files

When a date's files are changed, missing or older than this version. The files themselves are
[D-APP-39](app.md); the step that writes them again is [21 Read labels again](../workflow/05-after-save.md#21-read-labels-again).

## D-APP-40 — A changed or missing file: Accept, Read only or Read labels again

**Decision.** `orders.csv` or `order-contents.toml` whose hash `day.toml` does not hold, or that is missing
while `day.toml` is there, is named on the Day screen. **Accept** (a changed file only) takes it as it is when
it is UTF-8 text, reads and agrees with the other two, for as long as the file stays as accepted (changed
again, it is asked about again); **Read only** writes nothing to the date until the program starts
again; **Read labels again** writes both files again from the stored inputs of the live batches. It replaces
D-APP-38's Rebuild and Ignore.

**Why.** The owner's answer to Q-APP-25 (2026-11-27): B, and read again when a file is missing too. With no
journal, the stored label PDFs are the second copy: an Order ID Excel broke is read again from its label.

**Applies to.** [save › When a date opens](../data/save.md#when-a-date-opens), [Day](../ui/day.md).

## D-APP-54 — Archive may delete the output PDFs only; the records stay the truth

**Decision.** The Archive page's foot has a choice beside **Archive**: *All PDFs* · *Output PDFs only*.
*Output PDFs only* deletes every PDF of the ticked dates but their label PDFs: the group PDFs, summary PDFs,
reprints and day summaries. *Automatic* always deletes every PDF. Nothing is stored to say so: a date that
is not archived and holds none of its live batches' outputs shows that its output PDFs were removed, and no
**⚠ missing** marks. **Open** and **Print** write a group PDF, summary PDF or reprint again from the label
PDFs and check it, as for a missing output. Search's **Open** on an order whose group PDF is not there shows
its label PDF at the order's first page. Reading labels again (Check data, **Fix**) checks the records
against the label PDFs and compares only the group PDFs still in the date folder.

**Why.** The owner (2026-12-11): "also for archive i think i need to add a way only to delete output pdfs.
and also this will affect some workflow like search, where output pdf is shown. if this happens, show input
pdf instead"; the answers: every output, the choice in the foot, a removed output written again when asked.
On Check data: "the main purpose of check / fix data is to fix records like orders.toml and
order-content.csv. output pdf is not important and can be reconstructed from day.toml at any time."

**Applies to.** [archive](../app/archive.md), [Archive](../ui/archive.md), [Day](../ui/day.md),
[Search](../ui/search.md), [reprint › A missing output](../app/reprint.md#a-missing-output),
[verification](../app/verification.md#what-it-checks-when-labels-are-read-again).

## D-APP-53 — Check data never gives up: each order is corrected where it was printed

**Decision.** Reading a date again on Check data, and its **Fix**, never stop at what the rules do not know.
Each saved order keeps its group, pages and printing order and takes every other field from its label. A
courier logo or tag the rules do not know is listed under its date and asked about with **Name**, as reading
labels asks (the same prompt); until it is named its orders keep their saved courier. A shop no account lists
keeps the saved one. The page also lists each saved value that opens but does not make sense (stray spaces,
a courier not in the rules, a shop in no account, no items, quantity 0, pages outside the label PDF,
weight 0 g), by order; and a date of an older format, which **Fix** writes as this version does. A value the
labels give is put right by **Fix**; the others are only listed. The logo prompt, everywhere, shows the label
page the logo or tag is on.

**Why.** The owner (2026-12-10): "why stop at unknown courier? it doent make sense to simply give up. i
clearly want every data to be consistent"; the check against the latest format on this page; "when asking
about a logo, can the pdf page also be shown?".

**Applies to.** [Check data](../ui/check-data.md), [the logo prompt](../ui/new-batch.md#the-logo-prompt),
[21 Read labels again](../workflow/05-after-save.md#21-read-labels-again).

## D-APP-52 — Check data is a page of its own: what differs from the labels, and Fix

**Decision.** **Check data** is a page opened from Settings, not a button of the Day screen. **Check** reads
every date's stored label PDFs again, newest first, writes nothing, and names each field of a saved order
that its label gives otherwise, with both values. **Fix** on a date and **Fix all** read the dates' labels
again ([21](../workflow/05-after-save.md#21-read-labels-again)), asked first. Nothing is stored about a check.
It replaces D-APP-41, whose button named only empty cells.

**Why.** The owner (2026-12-10): the Check button was unclear in what it does and how it helps; older dates
can hold what an older reader got wrong (a variant with a space inside a word, a tracking ID missing its
last letter), and the owner wants to see what differs and re-read: "just add a new page dedicated to check
data integrity so the uis are clean. check data, see whats different, then add option to
reconstruct/reread data. per date or all at once any is fine."

**Applies to.** [Check data](../ui/check-data.md), [Settings](../ui/settings.md),
[21 Read labels again](../workflow/05-after-save.md#21-read-labels-again).

## D-APP-43 — Archive deletes a date's PDFs and keeps its data; one page holds it

**Decision.** **Archive** deletes every PDF of a date folder and keeps its data files. A date is archived when
none of its live batches' inputs is there; nothing is stored to say so. Everything about archiving and
storage is on one [Archive](../ui/archive.md) page, opened from Settings: each date's size, ticks for one date
or a range (Shift+click), and *Automatic* for dates older than a number of days (`archive_after_days` of
`packing-app.toml`, off unless the owner sets it). The daily screens show only that a date is archived: a
muted panel row, one line on its Day screen, *archived* on its orders in Search. Today is never archived.
It replaces D-APP-42 (archive and sizes on the panel and in Settings).

**Why.** The owner's words (2026-11-27): an old date needs its orders and summaries, not its PDFs; the size of
each folder is not needed after every operation, so storage belongs on a page of its own, not spread over
the daily screens.

**Applies to.** [archive](../app/archive.md), [Archive page](../ui/archive.md), [panel](../ui/panel.md),
[Day](../ui/day.md).
