# Messages

Every message says what happened and what to do. A **block** marks its file on the New batch list, short
until opened, and greys **Read labels** until the file is taken off; a **stop** ends the step with nothing
written; a **warning** is counted under its file on New batch and on the Sort screen's Warnings card, and the batch
can still be saved ([D-APP-59](../decisions/app.md), [D-UI-54](../decisions/ui-screens.md)).

## Reading a batch

| Kind | When | Message |
|---|---|---|
| Not added | A dropped file that is no PDF | Under the list: *Not a PDF, not added: `<names>`* |
| Block | A file that does not start as a PDF | **Not a PDF** · The file is no PDF. Take it off. |
| Block | A file locked by a password | **Password protected** · Open it in a PDF reader, save a copy without the password, and add that copy. |
| Block | A file that does not open | **Damaged PDF** · It may be damaged or still downloading. Download it again. |
| Block | The same bytes as a file above it | **Same file as file `<n>`** · The same file is listed twice. Take one off. |
| Block | An input of a live batch of this date | **Used in batch `<b>`** · A saved batch of this date read this file. Take it off. |
| Block | Any of the above, under the list | *`<n>` files cannot be read. Take them off to read the labels.*; **Read labels**' tooltip *Take off the files marked in red first* |
| Stop | `parser.toml` or `config.toml` has a mistake | A card: **`<file>` has a mistake**, *Line `<n>`* and the line as written, the reason, *Fix this line, then read again.*, **Show** |
| Stop | `parser.toml` still holds `instant_tags` or lacks `[order_id] captioned`, `[ship_by] captions` or `[packing_list] text` | A card: **parser.toml needs new lines**, the line to take out, a short reason, the lines to add in a block, *Save the file, then read again.* ([D-APP-60](../decisions/app.md)) |
| Problem | A logo no rule knows | *`<n>` orders with an unknown logo* **Fix** ([the logo prompt](new-batch.md#the-logo-prompt)) |
| Problem | A label page with no Order ID | *`<n>` pages with no Order ID* **Fix** ([the read questions](new-batch.md#the-read-questions)) |
| Problem | No clue names the courier, or two do | *`<n>` orders with an unknown courier* **Fix**; its table's *Clues*: *Logo J&T Express, tracking ID fits SiCepat*, *No logo, tracking ID fits none* |
| Problem | No tracking ID read | *`<n>` orders with no tracking ID* **Fix** |
| Problem | A sender no account lists | *`<n>` orders from a shop with no account* **Fix** ([the shop prompt](new-batch.md#the-shop-prompt)) |
| Problem | Copies of one order that differ | *`<n>` orders whose copies differ* **Fix** ([the pick](new-batch.md#the-pick)) |
| Problem | A fix given, not yet read | Beside its row: *`<n>` fixed: read again* |
| Warning | Pages left out | *`<n>` pages left out*; its table's *Why*: *Not a label*, *Names another order* |
| Warning | Packing list pages | *`<n>` packing list pages left out* |
| Warning | Values typed or picked | *`<n>` orders with values given by hand*; its table's *Given*: *Order ID*, *Tracking ID*, *Courier* |
| Warning | A label without a packing slip | *`<n>` orders with no packing list* |
| Warning | The slip on the page after the label | *`<n>` labels with the packing list on the next page* |
| Warning | A page kept with an order that is no label | *`<n>` orders with a page that is no label*; its table's *Not a label*: *p. `<p>`*; under the table: *Add the shop's packing-list heading in Parse rules, Packing list.* |
| Warning | No area read | *`<n>` orders with no area read* |
| Warning | No ship-by date read | *`<n>` orders with no ship-by date read*; under the table: *Add the words printed before the date, and its format, in Parse rules, Ship by.* |
| Warning | `Qty Total` differs from the lines | *`<n>` orders whose slip total differs*; its table's *Slip total*: *`<a>`, its lines add up to `<b>`* |
| Warning | Repeated copies | *`<n>` orders repeated: the copies in file `<f>` left out*, one line per set of files, opening the copies' table |
| Warning | Orders already saved on this date, the same label | *`<n>` orders saved in batch `<b>`, left out*; a file whose every order was, marked *Used in batch `<b>`* |
| Warning | Two files with the same orders | *All `<n>` orders repeated: the copies in file `<f>` left out* |
| Refused | **Save batch** of a batch with no order left | **No order is left to save.** |
| Warning | **Check** found the batch's orders on the 7 dates before | **`<n>` orders saved on the 7 dates before ▸**, an order counted once, closed at first, then *⚠ `<s>` the same on every date · `<d>` differ on some date* (after *each on Fri 11 to Thu 17 Dec* when every order has the same dates), then on New batch and Sort the files that hold them; it opens a table, one row an order: *Order* (⚠ on a true repeat), *File*, *Pages*, *Saved on* (*Sat 12, Tue 15, Wed 16 Dec*, *Fri 11 to Thu 17 Dec*; gone when the line says the dates), *Label* (*Same* / *Tracking ID differs on Thu 17 Dec* / *Courier differs* / …) |
| Refused | The open batch changed while **Check** ran | **The batch changed while it was checked. Check again.** |
| Refused | A shop name another account lists, or an account name taken | Under the field: **`<name>` is already a shop of `<account>`.** / **There is already an account `<name>`.** |
| Refused | A value typed that is empty or holds other than letters, digits and `-` | Under the box, and nothing is used |
| Refused | **Save** of a form with Read after that reads no ID on the label asked about | Under the form, in place of *Fits*: *"`<words>`" is not printed on this label.* or *No ID of this form comes right after "`<words>`" on this label.*; nothing is written, and it goes when either box is changed |

## Saving and reverting

| Kind | When | Message |
|---|---|---|
| Stop | A file to replace or delete is open in another program | **`<file>` is open in another program.** Close it (e.g. the PDF viewer) and press `<button>` again. Nothing was changed. |
| Stop | Disk full or folder not writable | **Cannot write to `<folder>`:** `<reason>`. Nothing was saved. |
| Stop | The verifier found something | The dialog of [Sort › Saving](sort.md#saving): **Save anyway** or **Cancel — nothing is saved**. An output written again has no *anyway*: **`<file>` was not restored: the written file did not pass the check.** `<findings>` |
| Stop | The pages copied for a [reprint](reprint.md) are not the group PDF's | **The pages copied from `<file>` did not pass the check.** Nothing was printed. |
| Note | Saved, but a file could not be moved into place | **Batch `<b>` is saved, but `<file>` is open in another program.** Close it; the next start asks to finish it. |
| Note | Saved, but the [reminders](reminders.md) could not be marked found | **The date is saved, but its reminders were not marked found:** `<reason>`. |
| Stop | An input an amend or a missing output needs is missing | **`<file>`, an input of `<date>`, is missing.** It cannot be used. |
| Stop | Another copy of the app kept writing to the data folder for a minute | **Another copy of the app is still writing to the data folder** (`<computer>`, process `<pid>`, since `<time>`); try again in a moment. |
| Stop | A change of the date did not finish and waits for an answer at start | **A change of `<date>` did not finish (`<folder>`); open Packing again to resume or discard it.** |
| Stop | Another copy saved or reverted a batch with this batch's orders after the labels were read | **Another copy of the app saved or reverted a batch of this date after these labels were read.** Nothing was saved: read the labels again. |
| Stop | **Revert** or **Amend** of a batch another copy has since followed with a newer one | **Batch `<b>` is no longer the newest batch of this date:** another copy of the app changed the date. It now shows as it is. |


## Opening

| Kind | When | Message |
|---|---|---|
| Stop | `parser.toml`, `config.toml` or `app.toml` does not parse, or the data folder cannot be written | The [Start](start.md#a-data-folder-that-does-not-open) card: **The data folder cannot be opened**, the reason (`<file, line, col: message>`), and **Open read-only**. |
| Stop | A sort rule's filter has an error | **Sort rule `<name>` has an error:** `<line, col: message>`. The Sort rules screen opens on it. |
| Damage | A file of a date is damaged, or names another date or an older schema, or the date's files do not agree | **`<date>` cannot be changed:** line `<n>` of `<file>` `<is damaged / names another date / is of schema x.y / names an input the other files lack>`. It can be viewed; nothing is written to it. |
| Changed | A file of the date changed outside the program or missing | The files card of the [Day screen](day.md): a warning, or, for `pages.csv`, `order-contents.csv` or `problems.toml` missing, *Nothing of this date can be saved until the missing file is back.* |
| Newer | A file of a date is of a newer major schema | **This date was saved by a newer Packing (v`<app>`, schema `<x.y>`); this copy reads `<4.x>`. Update this copy to work on it.** Nothing of it is shown or written. |
| Note | A date's files hold a key or column a newer copy wrote, or a file of a newer Y | Muted on the Day screen: *This date holds data of a newer Packing (v`<app>`) that this copy does not know. Update this copy to work on it.* The date opens for viewing only. |
| Note | A date's files hold a key or column this version does not know, written by this version or an older one | Muted on the Day screen, once per key or column: *`<file>` line `<12>`: `<print_batches[].colour>` is not known to this version; this date opens for viewing only.* |
| Note | `packing-app.toml`, `parser.toml`, `config.toml` or `app.toml` of this version or older holds a key this version does not know | In Settings › *Data*, row *Kept, not read*: *`<file>`, line `<n>`: `<key>` is not a key this version knows. It is kept and not used.* |
| Stop | `packing-app.toml`, `parser.toml` or `config.toml` is of a newer major | **`<file>`: schema `<x.y>` is of a newer format: this copy reads `<2.x>`. Update this copy.** |
| Refused | The [Reminders](reminders.md) page, *Delete output PDFs* in Settings and the cleanup at start, when `app.toml` is of a newer major | **`app.toml`: schema `<x.y>` is of a newer format: this copy reads `<1.x>`. Update this copy.** Everything else works; the Sort and Day screens show no reminder. |
| Refused | An edit of `config.toml` of 1.x, before the start's **Migrate** | **config.toml is of format 1.0: Packing migrates it when it starts.** |
| Warning | An input of a live batch is missing, or changed since it was saved | In the batch card's foot on the Day screen, folded: **`<n>` input PDFs missing or changed ▸** (or *missing*, *changed*); it opens *Missing: an amend cannot use them* and the file names, *Changed since saved: used as they are* and the file names ([D-APP-68](../decisions/date-files.md)) |
| Warning | An output is gone and an input PDF it is made from is gone | On its row: **⚠ missing**, no button. When every input PDF it is made from is there, **Print** and **Open** are greyed and make it again (tooltip *`<file>` is not in the folder: Open and Print make it again.*). |
| Note | The date holds no input PDF (Cleanup) | On each output PDF row of the Day screen: *PDF deleted*, no button. On the Cleanup page: *All PDFs deleted* or *Output PDFs deleted*. |
| Note | Data of v0.1 or v0.4 in the data folder | **This folder also holds data of Packing `<v0.1 / v0.4>` (`<labels\ / Toko Contoh\, …>`). It is not read.** [Open folder] |

## Check data

| Kind | When | Message |
|---|---|---|
| Note | **Check** on the [Check data](check-data.md) page found orders that differ from their labels | *2 orders differ ▸*, each field `<Order ID> · <field>: <saved> → <label>`, and **Fix**; the foot *3 dates to fix* and **Fix all**. None: *Matches its labels* |
| Note | **Stop** on the Check data page | *Stopped: not checked* on the date being read |
| Note | **Check** found a logo the rules do not know, values that look wrong, pages that read otherwise, or an older format | *1 courier logo to name*, each *Courier logo not known · 3 orders keep their courier* and **Name**; *2 values to look at*, each `<Order ID> · City: "Kota Bandung " has stray spaces` (or *Courier zzz is not in the rules*, *Shop … is in no account*, *No items*, *`<product>`: quantity 0*, *Pages 3-9 are not in its input PDF*, *Weight 0 g*); *2 pages read differently now*; *Older format (3.2): Fix writes it as this version does* |
| Note | **Check** on a date it cannot read | *No batch*, *All PDFs deleted*, *Changed outside Packing: open the date*, *Input PDF missing: `<file>`*, or why |
| Stop | **Fix** of a date one of whose inputs is missing | **`<file>`, an input of `<date>`, is missing: its labels cannot be read.** Nothing was written. |
| Stop | **Fix** of a date an input of which has another page count than was saved | **`<file>` has `<now>` pages, and `<saved>` were saved: its labels cannot be read.** Nothing was written. |
| Stop | **Fix** whose files written do not read | **Not fixed: the files written do not read. Nothing was written.** `<why>` |
