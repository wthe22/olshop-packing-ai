# Changing the last batch, a date's data, the sort rules or the accounts

## Revert and amend the last batch

Only the newest batch of a date can be changed — a later batch depends on the ones before it.

- **Revert** — undo the last batch. It asks: "Revert batch 2? Input PDFs will be deleted from the data folder. Save a copy?"
  [Save] [Discard] [Cancel]. **Save** asks where to keep them; close that window to leave the batch as it
  is. The batch's input PDFs (the files it was read from, not its group PDFs or summaries) go into a new
  folder there, such as `2026-10-07 batch 2 reverted 14.05`, which the green line names; the app never reads
  them again, so keep or delete them as you like. The input PDFs leave the date's folder either way. Its
  orders count as not saved again, and the next batch takes its number and its input numbers. If a file is
  open in a PDF viewer, the app names the file to close and changes nothing.
- **Amend** — "I fixed a sort rule, do the last batch again". It asks: "Amend batch 2? Editing the current batch will create new labels. The current labels will be lost. Continue?" [Amend] [Cancel]. The batch's own label files are
  read again from the date's folder, with the sort rule of that name as it is now (or as it was
  saved, when no rule has that name any more), the same copies of repeated orders kept, and the **Sort**
  screen opens titled *Amend batch 2*; **Save batch** writes it again. Print it again after saving.
  - A *Custom - Batch 2* batch is read again with the groups it was saved with.
  - **Back** (top) shows the batch's files; add files
    with **Add files**, take one off with **×** (its orders stay unsaved for a later batch), then
    **Read labels** again.
  - **Cancel amend** leaves the batch as it was, and asks nothing. **Cancel** on the file list asks first.
  - The batch written again starts with its printed ticks cleared.

## Checking a date's data

A date's orders live in `orders.csv` and `order-contents.toml` beside its `day.toml`. The labels are
stored too, so the app can always read them again.

- **Check data**, in **Settings** › Data, **View**: a page that checks every date against its labels.
  **Check all** reads each date's labels again, newest first, and changes nothing; a row's **Check** reads
  that date alone. A date shows "No
  differences", or "2 orders differ ▸": click it to see each field, the saved value and the label's
  (`Variant: Chrome,Yamah a → Chrome,Yamaha`). "No label order" marks a batch, and the **Sort rules** row
  a rule, saved before v0.10: it prints in the old order until fixed. **Fix** on a row, or **Fix all** at
  the foot, asks first, then reads those dates' labels again and writes the old order in where none is
  saved. Each order stays in its group and on its pages; only its fields are corrected. **Stop** ends a
  check after the date it is on; **Check all** again carries on where it stopped.
  - "1 unknown courier logo": **Name** asks which courier it is, with the label page shown. Until then its
    orders keep their saved courier. Naming checks nothing: the date says "1 courier logo named: check again", and
    its **Check** reads it with the answer.
  - "2 warnings": saved values that look wrong (extra spaces, quantity 0, …), listed by order.
  - "2 pages read differently now": a page that reads as an order now but was left out (print it by
    hand), or a saved order whose page reads as something else now. **Fix** leaves these as they are.
  - An Order ID an older version read wrong shows as `Order ID: … → …`, and **Fix** puts it right.
  - "Data in an older format": **Fix** updates the date.
- **A yellow card** says when `orders.csv` (or `order-contents.toml`) was changed outside the program, for
  example saved by Excel, or is missing. A changed file is used as it is, and the next save to the date
  writes it again. **Read labels again** writes it again from the labels; **Read only** shows the date as
  it is and changes nothing in it until the app starts again.
- **Read labels again** asks first: "Read labels again? Every batch of this date is read again from its
  stored input PDFs, and orders.csv and order-contents.toml are written again. The group PDFs, Sent marks
  and Printed ticks stay." [Read]. A window shows how far it is ("Reading labels: PDF 2 of 5, page 3
  of 24"). It writes nothing when the labels no longer give the group PDFs already printed ("The labels
  were not read again: the group PDFs do not match. Nothing was written."); a group PDF that was deleted
  or deleted is not needed. It also writes nothing when a label file is missing
  or changed, or when a batch now reads differently ("Batch 2 cannot be read again", with why).

## Sort rules

![The Sort rules screen](images/07-sort-rules.png)

**More** › **Sort rules** in the title bar, or **Edit** beside the rule on the Sort screen, opens the sort rules of
`config.toml`, a file in the data folder. A sort rule is a list of label groups in order: an
order goes into the first group it matches; the last group has no filter and takes all other orders.

- **The tabs** at the top are your rules; click one to show it (from the Sort screen it opens on the
  batch's rule). *last used* marks the rule of your newest batch, the one the next batch starts on; *disabled*
  marks a rule that is switched off. **+ New rule** asks for a name (not one starting with *Custom -*,
  which is used for a rule changed for one batch; *Custom Parts* is fine) and starts with one group *Z Lainnya*,
  or, with **Copy this rule** ticked, as a copy of the rule shown.
- **The switch** at the top of the rule: **Enabled**, the rule can be picked for a new batch, on the Sort screen;
  **Disabled**, it is kept as it is but the Sort screen does not list it. Enable it again whenever it is needed; a
  batch saved with it can still be amended. One rule always stays enabled.
- **Rename** changes the name in place; saved batches keep the name they were saved with. **Delete**
  asks first; the last rule, and the only enabled rule, stay.
- Each group has a **code** (1–3 letters or digits), a **name** and a filter made of conditions. A condition is a field,
  a comparison and a value: *Product name · contains · sepatu*. Each comparison has its opposite in the same list, such as
  *does not contain*.
- The list over the conditions says how many of them an order must match: **All of these**, **Any of these**, **None of
  these** or **Not all of these**. **+ Condition** adds a condition, **+ Condition group** a box with a list of its own,
  and **×** removes one.
- **+ Item conditions** adds a box about the order's items. Its first list says which: **Every item**, **At least one
  item**, **No item** or **Not every item**. The conditions in it are about the same item. So *Every item · Product name
  contains sepatu* takes the orders that hold only sepatu, and *At least one item* with *Product name contains sepatu* and
  *Variant contains hitam* those with a black sepatu in them. A condition on an item outside such a box, such as *Product
  name contains sepatu*, takes an order when at least one item has it.
- **Courier · equals** lists the couriers by name, **Account · equals** your accounts;
  **Courier · contains** takes typed text and matches the names (`J&T` takes J&T Express and J&T Cargo).
  The product name and the Seller SKU are compared without spaces, so `Standar | Penyangga` also takes
  the name an instant label printed as `Standar |Penyangga`.
- **Courier · is unknown** takes the orders whose courier the app could not name, and **Tracking ID · is
  unknown** those whose tracking ID could not be read (an instant-service label's is its pickup code); *is known* takes
  the others. *Is empty* and *is not empty* do
  the same on the other text fields.
- **Label order**, under the switch, is the order of the labels inside each group PDF, one field a row:
  **Sort by** the first, **Then by** each next one, each with its direction (*High to low* or *Low to high*,
  *A to Z* or *Z to A*). The first field decides; the next ones only order the labels the fields before
  left tied, and labels still tied stay in the order they were read. For example *Total quantity High to
  low, then by Different items High to low, then by Product name A to Z*. **↑** and **↓** change which
  field comes first, **×** takes one away, **+ Then by** adds one. With none, it is **Read order**: the
  labels print as they were read; **+ Sort by** adds the first. A new rule starts with Read order.
- *Orders of the same content High to low* (the orders of the group with the same items, most first),
  *then by Order content A to Z* (the items as text) is the order the app used before v0.10. A rule saved
  before then keeps it: **Check data** in Settings writes it into the rule. Any field of a filter can be used
  too. A field such as *Ship by* or *Courier* can put orders with the same items apart; each part is then a
  row of its own in the summary PDF. Labels with no value for a field (no courier, no ship-by date) come last.
- **Own label order** under a group's filter gives that group its own order instead of the rule's.
- **In batch 3** is the count each group takes in the batch being prepared, so a change can be judged
  before saving.
- **Boxes | Text** beside a group switches its filter between the boxes and typed text; **Examples ▸**
  under the text lists some filters. **Edit file as text** shows the whole file, comments included.
- **Save** writes the file, keeping your comments and every filter you did not change; the batch being
  prepared follows the new rule, and its skips and file names stay where they still apply. *Unsaved
  changes* beside it says there is something to save. Leaving them, by another tab, by **×** or by closing
  Packing, asks first whether to save them: **Save**, **Discard** or **Cancel**.

Some filters as text (more in [the rules file](../software-design/rules-file/conditions.md)):

| You want | Filter |
|---|---|
| only sepatu in the order | `items.all(name.contains("sepatu"))` |
| a sepatu among its items | `items.any(name.contains("sepatu"))` |
| only sepatu samping, in the variant hitam | `items.all(name.contains("sepatu") and name.contains("samping") and variant.contains("hitam"))` |
| spion or knalpot, but no sepatu | `items.any(name.contains("spion") or name.contains("knalpot")) and not items.any(name.contains("sepatu"))` |
| orders of 3 items or more | `total_quantity >= 3` |
| everything sent by J&T Express | `courier == "jnt-express"` |
| everything sent by any J&T courier | `courier.contains("J&T")` |

## Shops

![The Shops page](images/11-shops.png)

**More** › **Shops** in the title bar opens a page with two tabs. **×**, a click beside it or `Esc` closes it; unsaved
changes are asked about first, as on Sort rules. An account's orders are on the
[Stats](05-search.md#how-much-was-packed-over-several-dates-stats) page, with that account chosen.

**Accounts** shows a row for each account: its name, and its shops, the sender's names (or phones) its labels
are sent by. **Edit**, at the right, opens the first account's form beside the list of every account; a press
on another opens it. Type in the boxes, then **Save** writes that account; **Reset** puts it back; **View** (or
`Esc`) shows the table again.

- **+ New account**, under the list, opens an empty form. With no account yet, the first read of labels asks
  ([The shop prompt](02-a-day.md#the-shop-prompt)).
- **A new name** counts for the orders saved before too: an order's account is always the one that lists its
  shop now.
- **+ Add shop** adds a shop and **×** takes one off. A name that is taken, or a shop listed twice or by
  another account, is told under its box and **Save** stays off.
- **Delete** asks first, then takes the account off: its saved orders go under **No account**, where Search
  still finds them; its shops are asked about again at the next read.

**Item names** lists the separators an item's name is cut at, for every shop: with `" | "`, *Spion Beat | Kaca
Spion* is shown as *Spion Beat*. The spaces count, so `" / "` leaves *1/2* whole. The saved orders keep the whole
name, so a change can always be taken back.
