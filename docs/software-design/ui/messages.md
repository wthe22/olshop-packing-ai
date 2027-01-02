# Messages

Every message says what happened and what to do. A **block** marks its file on the New batch list, short
until opened, and greys **Read labels** until the file is taken off; a **stop** ends the step with nothing
written; a **warning** is a line of the Warnings card, under the file list on New batch and on the Sort screen, and the
batch can still be saved ([D-APP-59](../decisions/app.md), [D-UI-49](../decisions/ui-screens.md)).

## Reading a batch

| Kind | When | Message |
|---|---|---|
| Not added | A dropped file that is no PDF | Under the list: *Not a PDF, not added: `<names>`* |
| Block | A file that does not start as a PDF | **Not a PDF** · Remove this file. |
| Block | A file locked by a password | **Password protected** · Open it in a PDF reader, save a copy without the password, and add that copy. |
| Block | A file that does not open | **Damaged PDF** · The download may not have finished. Download it again. |
| Block | The same bytes as a file above it | **Same file as file `<n>`** · Remove one of them. |
| Block | An input of a live batch of this date | **Used in batch `<b>`** · This file was already saved in batch `<b>`. Remove it to continue. |
| Block | Any of the above, under the list | *`<n>` files cannot be read. Remove them to read the labels.*; **Read labels**' tooltip *Remove the files marked in red first* |
| Stop | `parser.toml` or `config.toml` has a mistake | A card: **`<file>` has a mistake**, *Line `<n>`* and the line as written, the reason, *Fix this line, then read again.*, **Show** |
| Stop | `parser.toml` still holds `instant_tags` or lacks `[order_id] captioned`, `[ship_by] captions` or `[packing_list] text` | A card: **parser.toml needs new lines**, the line to take out, a short reason, the lines to add in a block, *Save the file, then read again.* ([D-APP-60](../decisions/app.md)) |
| Problem | A logo no rule knows | *`<n>` labels with an unknown logo* **Fix** ([the logo prompt](new-batch.md#the-logo-prompt)) |
| Problem | A label page with no Order ID | *`<n>` pages with no Order ID* **Fix** ([the read questions](new-batch.md#the-read-questions)) |
| Problem | No clue names the courier, or two do | *`<n>` labels with an unknown courier* **Fix**; its table's *Clues*: *Logo J&T Express, tracking ID matches SiCepat*, *No logo, tracking ID matches no courier* |
| Problem | No tracking ID read | *`<n>` labels with no tracking ID* **Fix** |
| Problem | A sender no account lists | *`<n>` labels from a shop with no account* **Fix** ([the shop prompt](new-batch.md#the-shop-prompt)) |
| Problem | Copies of one order that differ | *`<n>` orders whose copies differ* **Fix** ([the pick](new-batch.md#the-pick)) |
| Problem | A fix given, not yet read | Beside its row: *`<n>` fixed* |
| Warning | Pages left out | *`<n>` pages left out*; its table's *Why*: *Not a label*, *Another order's page* |
| Warning | Packing list pages | *`<n>` packing list pages left out* |
| Warning | Values typed or picked | *`<n>` labels with values entered by hand*; its table's *Entered*: *Order ID*, *Tracking ID*, *Courier* |
| Warning | A label without a packing slip | *`<n>` labels with no packing list* |
| Warning | The slip on the page after the label | *`<n>` labels with the packing list on the next page* |
| Warning | A page kept with an order that is not a label | *`<n>` labels with an unknown page after them*; its table's *Unknown page*: *p. `<p>`*; under the table: *Add the shop's packing-list heading in Parse rules, Packing list.* |
| Warning | No area read | *`<n>` labels with no delivery area* |
| Warning | No ship-by date read | *`<n>` labels with no ship-by date*; under the table: *Add the words printed before the date, and its format, in Parse rules, Ship by.* |
| Warning | `Qty Total` differs from the lines | *`<n>` labels whose packing list total does not add up*; its table's *Total*: *`<a>`, but the items add up to `<b>`* |
| Warning | Repeated copies | *`<n>` orders repeated: the copies in file `<f>` left out*, one line per set of files, opening the copies' table |
| Warning | Orders already saved on this date, the same label | *`<n>` orders saved in batch `<b>`, left out* (*in batches 1 and 2*) |
| Warning | Two files with the same orders | *All `<n>` orders repeated: the copies in file `<f>` left out* (no *All* with one order) |
| Refused | **Save batch** of a batch with no order left | **Every order is left out, so there is nothing to save.** |
| Warning | **Check** found the batch's orders on the 7 dates before | **`<n>` orders also saved on the 7 dates before ▸**, an order counted once, closed at first, then *⚠ `<s>` with the same label on every date · `<d>` differ on some date* (*1 differs*) (after *each on Fri 11 to Thu 17 Dec* when every order has the same dates), then on New batch and Sort the files that hold them; it opens a table, one row an order: *Order* (⚠ on a true repeat), *File*, *Pages*, *Saved on* (*Sat 12, Tue 15, Wed 16 Dec*, *Fri 11 to Thu 17 Dec*; gone when the line says the dates), *Label* (*Same* / *Tracking ID differs on Thu 17 Dec* / *Courier differs* / …) |
| Refused | The open batch changed while **Check** ran | **The batch changed while it was checked. Check again.** |
| Refused | On Shops, a shop name another account lists, or an account name taken | Under the box: *`<account>` already has this shop. Remove it there first.* / *Another account has this name.* |
| Refused | On the [shop prompt](new-batch.md#the-shop-prompt), an account name that cannot be used | Above the buttons, and nothing is written: *Not saved: another account has the name "`<name>`".* / *Not saved: an account name must be 1 to 40 letters, digits, single spaces, - or _.* / *Not saved: "No account" is used for shops without an account. Use another name.* / *Not saved: `<name>` was renamed or deleted after the labels were read. Read the labels again.* |
| Refused | A value typed that is empty or holds other than letters, digits and `-` | Under the box, and nothing is used: *An Order ID can only have letters, digits and -.* |
| Refused | **Save** of a form with Text before that reads no ID on the label asked about | Under the form, in place of *Matches*: *"`<words>`" is not printed on this label.* or *No ID that matches this pattern comes right after "`<words>`" on this label.*; nothing is written, and it goes when either box is changed |

## Saving and reverting

| Kind | When | Message |
|---|---|---|
| Stop | A file to replace or delete, or Search's export, is open in another program | **`<file>` is open in another program.** Close it and try again. Nothing was changed. |
| Stop | Disk full or folder not writable | **Cannot use `<file>`:** `<reason>`, Windows' sentence without its error number (*Cannot use D:\…\day.toml: Access is denied.*); a new PDF, *Cannot write D:\…\1-A Sepatu.pdf: Access is denied.*; a PDF to show, *Cannot open D:\…\1-A Sepatu.pdf: Access is denied.* |
| Stop | **Open with default app**, and Windows starts no program | **Cannot open `<file>` with the default app.** |
| Stop | The verifier found something | The dialog of [Sort › Saving](sort.md#saving): **Save anyway** or **Cancel**. An output written again has no *anyway*: **`<file>` is not in the data folder and could not be created again: the new file did not pass the check.** `<findings>` |
| Stop | An output PDF that is gone could not be created again for another reason on this page | **`<file>` is not in the data folder and could not be created again.** `<the reason>` |
| Stop | The pages copied for a [reprint](reprint.md) are not the group PDF's | **The pages to print did not match `<file>`.** Nothing was printed. |
| Note | Saved, but a file could not be moved into place | **Saved, but `<file>` is open in another program.** Close it, then complete the operation. The [card](start.md#a-change-that-did-not-finish) opens at once. |
| Note | Saved, but the [reminders](reminders.md) could not be marked found | **Saved, but Reminders could not be updated.** `<reason>` |
| Stop | An input an amend or a missing output needs is missing | **`<file>`, an input of `<date>`, is missing.** It cannot be used. |
| Stop | Another copy of the app kept writing to the data folder for a minute | **Another copy of the app** (`<computer>`, since `<10:42>`) **is still saving to the data folder, so nothing was changed.** Try again in a moment. |
| Stop | The data folder is gone while the app runs (moved, renamed, its drive not connected) | **The data folder `<folder>` was not found, so nothing was changed.** Put it back or connect its drive, then try again. |
| Stop | A change of the date did not finish and waits for an answer | **The last operation on `<Wed, 30 Dec 2026>` did not finish.** Complete it first. Its [card](start.md#a-change-that-did-not-finish) opens at once. |
| Stop | Another copy saved or reverted a batch with this batch's orders, or amended the batch being amended, after the labels were read | **Nothing was saved: another copy of the app changed this date.** Read the labels again. |
| Stop | Another copy saved to the date after this one read it, and this one saves to it | **Nothing was saved:** this date was changed at the same time, by another copy of the app or outside it. Try again. |
| Stop | **Revert** or **Amend** of a batch another copy has since followed with a newer one | **Another copy of the app changed this date:** batch `<b>` is no longer the newest. |
| Stop | **Revert** of a batch another copy has amended since the Day screen showed it; the screen then shows it as it is | **Batch `<b>` was not reverted: another copy of the app changed it.** Check the batch, then try again. |
| Stop | A change of a date whose files a newer version of the app saved | **Nothing was saved: a newer version of the app changed this date.** Update the app, then try again. |
| Stop | **Save batch** of an amend whose batch another copy has since followed with a newer one | **Nothing was saved. Another copy of the app changed this date:** the batch being amended is no longer the newest. |


## Opening

| Kind | When | Message |
|---|---|---|
| Stop | `parser.toml`, `config.toml` or `app.toml` does not parse, or the data folder is not there or cannot be written | The [Start](start.md#a-data-folder-that-does-not-open) card: **The data folder cannot be opened**, the reason (`<file, line, column: message>`, or *`<folder>` was not found. If it was moved or renamed, choose it where it is now. If its drive is not connected, connect the drive and start the app again.*), and **Open in Read-only**, or **Choose another folder** for a folder that is not there. |
| Stop | A sort rule's filter has an error | **Sort rule `<name>` has an error:** `<line, column: message>`. The Sort rules screen opens on it. |
| Damage | A file of a date is damaged, or names another date or an older schema, or the date's files do not agree | **A file of this date cannot be read** (`<file>`, line `<n>`: `<the reason>`: *the order_id cell is empty*, *it belongs to another date, Tue, 29 Dec 2026*, *it is in format 3.2, but this version of the app only reads 4.x*, *batch 2 uses input PDF 3, which is not in this file*). The date can be viewed, but no changes to it can be saved. |
| Changed | A file of the date changed outside the program or missing | The files card of the [Day screen](day.md): a warning, or, for `label-pages.csv`, `order-contents.csv` or `problems.toml` missing, *Nothing of this date can be saved until the missing file is back.* |
| Newer | A date's `day.toml` is of a newer major schema | **A file of this date cannot be read** (day.toml: it was saved by a newer version of the app, so update the app). The date can be viewed, but no changes to it can be saved. Nothing of it is shown or written. |
| Note | A date's files hold a key or column a newer copy wrote, or a file of a newer Y | Muted on the Day screen: *This date holds data of a newer version (v`<app>`) that this copy does not know. Update this copy to work on it.* The date opens for viewing only. |
| Note | A date's files hold a key or column this version does not know, written by this version or an older one | Muted on the Day screen, once per key or column: *`<file>` line `<12>`: `<print_batches[].colour>` is not known to this version; this date opens for viewing only.* |
| Note | `packing-app.toml`, `parser.toml`, `config.toml` or `app.toml` of this version or older holds a key this version does not know | In Settings › *Data*, row *Unknown settings*: *They are kept in their files and not used.*, then *`<file>`, line `<n>`: `<key>`*, a line each |
| Stop | `packing-app.toml`, `parser.toml` or `config.toml` is of a newer major | **`<file>` was saved by a newer version of the app.** Update the app to open it. |
| Refused | The [Reminders](reminders.md) page, *Delete output PDFs* in Settings and the cleanup at start, when `app.toml` is of a newer major | **app.toml was saved by a newer version of the app.** Update the app to open it. Everything else works; the Sort and Day screens show no reminder. |
| Refused | An edit of `config.toml` of 1.x, before the start's **Migrate** | **config.toml is of format 1.0: the app migrates it when it starts.** |
| Warning | An input of a live batch is missing, or changed since it was saved | In the batch card's foot on the Day screen, folded: **`<n>` input PDFs missing or changed ▸** (or *missing*, *changed*); it opens *Missing: an amend cannot use them* and the file names, *Changed since saved: used as they are* and the file names ([D-APP-68](../decisions/date-files.md)) |
| Warning | An output is gone and an input PDF it is made from is gone | On its row: **⚠ missing**, no button. When every input PDF it is made from is there, **Print** and **Open** are greyed and make it again (tooltip *This PDF is not in the data folder, so it will be created again*). |
| Note | The date holds no input PDF (Cleanup) | On each output PDF row of the Day screen: *PDF deleted*, no button. On the Cleanup page: *All PDFs deleted* or *Output PDFs deleted*. |
| Note | Data of v0.1 or v0.4 in the data folder | **This folder also holds data of an older version, `<v0.1 / v0.4>` (`<labels\ / Toko Contoh\, …>`). It is not read.** [Open folder] |

## Check data

| Kind | When | Message |
|---|---|---|
| Note | **Check** on the [Check data](check-data.md) page found orders that differ from their labels | *2 orders differ ▸*, each field `<Order ID> · <field>: <saved> → <label>`, and **Fix**; the foot *3 dates to fix* and **Fix all**. None: *No differences* |
| Note | **Stop** on the Check data page | *Stopped: not checked* on the date being read |
| Note | **Check** found a logo the rules do not know, values that look wrong, pages that read otherwise, or an older format | *1 unknown courier logo*, each *Unknown courier logo · 3 orders keep their saved courier* and **Name**; *2 warnings*, each `<Order ID> · City: "Kota Bandung " has extra spaces` (or *Courier zzz is not in the parse rules*, *Shop … is in no account*, *No items*, *`<product>`: quantity 0*, *Pages 3–9 are not in the input PDF*, *Weight 0 g*); *2 pages read differently now*; *Data in an older format*, with *Saved in format 3.2. Fix updates it.* |
| Note | **Check** on a date it cannot read | *No batch*, *All PDFs deleted*, *Changed outside the app: `<files>`. Open this date on the Day screen to see what is wrong.*, *Input PDF missing: `<file>`*, *`<path>` is damaged and cannot be read as a PDF.*, or why |
| Stop | **Fix** of a date one of whose inputs is missing | **`<file>` of `<date>` is missing, so its labels cannot be read.** Nothing was written. |
| Stop | **Fix** of a date an input of which has another page count than was saved | **`<file>` has `<now>` pages, but had `<saved>` when it was saved, so its labels cannot be read.** Nothing was written. |
| Stop | **Fix** whose files written do not read | **Not fixed, and nothing was changed.** `<why>` |
