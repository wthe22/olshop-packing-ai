# Messages and settings

## The messages you will meet

A **stop** ends the step and writes nothing. A **warning** is counted on the **Warnings** card; the batch
can still be saved. The full list is in [the screens' messages](../software-design/ui/messages.md).

| Message | What to do |
|---|---|
| **Not a PDF**, **Password protected**, **Damaged PDF** on a file | Click the mark: it says what to do. Take the file off to read the others. |
| **Same file as file `<f>`** | Remove one of them. |
| **Used in batch `<b>`** | This file was already saved in batch `<b>`. Remove it to continue. |
| **parser.toml has a mistake** | Fix the line it names (**Show** opens the folder), then read again. |
| **parser.toml 1.0 could not be migrated** | The file is from an older version (v0.10.0-alpha.15 or before) and its new form fails the check named after it. Rename `parser.toml` (**Show** opens its folder), for example to `parser-old.toml`, and start Packing again: it writes a new one, and logos you named before are asked about again. |
| **`<n>` orders have no packing list** | You downloaded plain labels: those orders go to the rest group with no items. Download again with **Shipping label + Packing slip** if you need them sorted. |
| **Cannot read `<n>` pages** | Those pages are left out: open **Details** to see which, and print them by hand from the input PDF. |
| **`<n>` orders already saved in batch `<b>`, left out** | Those labels were done in an earlier batch of this date. Take the file off if you did not mean to read it again. |
| **Every order is left out, so there is nothing to save.** | Every order of the files was saved already. Nothing to do. |
| **`<n>` orders repeated: the copies in file `<f>` left out** | The copy of each order was settled on the file list ([Repeated orders](02-a-day.md#repeated-orders)). *All `<n>` orders repeated* means a whole file is a download printed again: only the first file's copies are kept. |
| **Cannot read all info of `<n>` orders** | No tracking ID or courier: they are sorted as usual, but a filter on courier or tracking ID will not find them. |
| **Packing list total does not add up** | Check that order when you pack it. |
| **`<file>` is open in another program.** | Close the program that has it open (the PDF viewer, or Excel for a file saved by **Export**), then press the button again. |
| **The data folder cannot be opened** | The folder was not found: press **Choose another folder** and pick it where it is now, or connect its drive and start Packing again. If it cannot be written, or `parser.toml`, `config.toml` or `app.toml` has an error (its line and column are named): **Open in Read-only** to look at the data; fix the cause, then start Packing again ([When the data folder cannot be opened](01-setup.md#when-the-data-folder-cannot-be-opened)). |
| **An unexpected error occurred** | Packing stopped in the middle: **View Batch** opens the page, which asks to try again ([When a change did not finish](01-setup.md#when-a-change-did-not-finish)). |
| **Some dates are in an older format** | Dates saved by an older Packing: **Migrate** brings them up to date, or **Open in Read-only** to look at them as they are ([When some dates are in an older format](01-setup.md#when-some-dates-are-in-an-older-format)). *The parse rules are in an older format* and *Some files are in an older format* ask the same about `parser.toml` and the sort rules of `config.toml`, the old file kept as `parser 1.0.toml` or `config 2.0.toml`. |
| **Sort rule `<name>` has an error** | Fix the rule in **Sort rules**. |
| **Another copy of the app (`<PC>`) is still saving to the data folder, so nothing was changed** | Another PC is saving a big batch: try again in a moment. |
| **Nothing was saved: another copy of the app changed this date** | Someone else saved or reverted a batch: read the labels again. |
| **This folder also holds data of an older version, v0.1** | The data of the old version stays where it is and is not read. |
| **orders.csv was changed outside the app: it is used as it is** / **is missing** | Nothing, or **Read labels again** or **Read only**; a missing file needs **Read labels again** ([Checking a date's data](03-changes.md#checking-a-dates-data)). |

When the checker finds something while saving, a dialog lists the errors and the warnings apart, with
**Save anyway** and **Cancel** ([Saving and the check](02b-saving.md#saving-and-the-check)).
A file written again or a read of the labels again that the checker refuses keeps nothing and
says why.

## Settings

![Settings](images/09-settings.png)

Open **More** › **Settings** in the title bar. Each row is a setting at the left and its control at the right.

- **Theme** — **Light**, **Dark** or **System** (follows Windows).
- **Data folder** — where the dates of every account are kept (the default is `packing-data` beside
  the program). **Change** asks "The data folder will change to `<folder>`. Data in `<old>` will not be
  moved." and opens that folder; nothing is moved. **Open** shows it in Explorer.
- **Unknown settings** — shown only when `packing-app.toml`, `parser.toml`, `config.toml` or `app.toml` holds a key
  this version does not know (a typing slip such as `enabeld`, say): the file, the line and the key. The key stays
  in the file and does nothing; fix or delete it in the file if it was a slip.
- **Delete output PDFs of dates older than** a number of days (31 to begin with), **Disabled** or **Enabled**. When
  enabled, each start deletes the output PDFs of those dates; their input PDFs and orders stay, so **Open** and
  **Print** make an output PDF again. Enabling it, or a lower number, asks first when it would delete any
  at once ([Cleaning up old dates](#cleaning-up-old-dates)). It is kept in the data folder's `app.toml`,
  so every PC on that folder does the same.
- **Check data** — **View** opens the page that checks every date's orders against their labels and
  fixes the ones that differ, and the label orders saved before v0.10
  ([Checking a date's data](03-changes.md#checking-a-dates-data)).
- The accounts and their shops are on the **Shops** page ([Shops](03-changes.md#shops)), not here.
- How labels are read is on **More** › **Parse rules** in the title bar, a tab each: **Couriers**, A–Z with each
  one's *Courier ID* (rename one, **Delete**, grey while a sort rule uses it; **New courier**, its name and
  its ID only, its label profiles added after); **Label profiles**, each courier with its
  profiles under it, their tracking IDs, keywords and logo counts side by side to compare (in **Edit**, a courier's **+**
  adds one; the *Enabled* switch on top, **Delete**, **Reset**); **Order ID** and **Ship by** (`%d/%m/%Y`),
  tried from the top, and **Packing list**, its headings. A courier's first profile is *Default*. The two
  tables are viewed or edited: **View** shows them, their text free to copy; **Edit** puts the form beside
  the list of them, the next one a press away. **Save** keeps the form open; **View** goes back to the
  table; **Reset** puts the boxes back as saved. In **Edit** a profile's logos show their hash: a wrong
  logo answer is undone with the logo's **×** (the next read asks about it again), and a logo is moved
  to another profile with **Move to**. **Not couriers**, at the end of the list, holds the buying
  channels' strips the same way.
- **About** — what the program does, its version (**v0.9.0-alpha.2**), the time it was built, the PDFium version
  and the schema version of each file the program keeps: `day.toml`, `orders.csv`, `order-contents.toml`,
  `parser.toml`, `config.toml`, `app.toml` and `packing-app.toml`. **View Changelog** opens what changed in each
  build of this version, newest first: each change under the page it touches, tagged New, Improved, Fixed,
  Changed or Removed, and Action needed when it asks you for a step once. A version marked Migration saves dates
  the version before cannot open: copy the data folder before you update, and update every PC together.
  **Close** returns to Settings.

There are no other settings but the Cleanup page's: the sort rule you used last is preselected, a summary is
always made from the saved orders, and the couriers live in `parser.toml` and the sort rules in `config.toml`, both in the data folder.

The app is in English. Every screen text is in one file, so another language can be added.

## Cleaning up old dates

An old date needs its orders, not its PDFs. **Cleanup** (the trash icon beside *Dates* at the top of the
panel) deletes the PDFs the date's records name: its input PDFs (the downloads) and its output PDFs (the group
PDFs). Every other file stays and counts under *Other*: backups, copies, summaries you saved
yourself. `Esc` closes the page. Deleting old output PDFs on its own is a setting (above).

- **Dates** — every date, newest first, by month, with its orders and its size by part: *Inputs* and
  *Outputs* (the size, the number of PDFs small under it), *Data*, *Other* and *Total*; a folded month adds
  them up. The data folder's size stands at the right (*3.2 GB in total*). A date whose PDFs were all deleted
  says *All PDFs deleted*; one whose output PDFs were deleted, *Output PDFs deleted*. A date with a PDF to
  delete has a tick: **Shift**+click ticks every date between the last tick and this one, and a month's tick
  ticks or clears its dates.
- The foot names the dates ticked, which they are and the size of their PDFs (*1 date selected · 26 Nov 2026 ·
  58 MB of PDFs*; dates apart show as *24–26 Nov, 28 Nov*), with two buttons:
- **Delete Output PDFs** keeps the input PDFs and deletes the output PDFs. **Open** and **Print** make an
  output PDF again from its input PDFs, and Search's **Open** shows the input PDF at the order's page.
- **Delete All PDFs** deletes every PDF of the dates. Both ask first, with the dates, the number of PDFs and
  their size, what still works and what no longer does, and **Delete** or **Cancel**.
- In read-only mode the page shows the dates and sizes only.

- What stays: the date's orders, its order contents and each batch's facts. The Day screen still shows
  the batches with their groups, counts, Sent times, Printed ticks, warnings and **Left out**; **Day summary**
  and an account's summary still work; Search still finds the orders.
- What goes with **Delete All PDFs**: the date can no longer be printed, amended, reverted or read
  again. Each output PDF row on the Day screen says *PDF deleted*, with no **Amend**, **Revert** or
  **+ New batch**; in Search its orders show the mark.
- Today is never cleaned up, and neither is a date with nothing saved.
- A PDF open in a viewer cannot be deleted: it is named and stays. Close the viewer, then delete the PDFs of
  its date again. After **Delete All PDFs** the date's input PDFs stay until then too.
- More than one date shows its progress.
