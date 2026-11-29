# Messages

Every message says what happened and what to do. A read's stops are all named at once, each under its file:
the bold words on the row, the rest when the row is opened ([D-UI-21](../decisions/ui-screens.md)). A **stop** ends the step with nothing written; a
**warning** is listed and the batch can still be saved.

## Reading a batch

| Kind | When | Message |
|---|---|---|
| Stop | Pages without a packing slip | **No packing slip** · `<file>`, pages `<list>`. In the seller centre, download the labels again with Shipping label + Packing slip. |
| Stop | A label part without an Order ID | **No Order ID** · `<file>`, pages `<list>`. It does not look like a label download the app knows. Check the file. |
| Stop | A page with no label and no label before it in its file | **Page without a label** · `<file>`, pages `<list>`. It carries no label and continues none. Download the labels again. |
| Stop | A continuation page of another order than the label before it | **Order mixed up** · `<file>`, page `<p>`. Order `<id>` follows the label of order `<id>`. Download the labels again. |
| Stop | A page headed *Packing List* | **Packing list, not a label** · `<file>`, pages `<list>`. The shop's list is no shipping label. Remove it from the file and read again. |
| Stop | A file cannot be opened | **Not a readable PDF** · `<file>`. It may be damaged or still downloading. Download it again. |
| Stop | Every order already saved on this date | **All `<n>` orders were already saved today** (batch `<b>`). These labels were prepared before; nothing to do. |
| Warning | Orders already saved on this date | **`<n>` orders were already saved today** and are left out: `<tracking ID>` (batch `<b>`, `<b>-<code>`, `<time>`), … |
| Warning | Orders that appear more than once | **`<n>` orders appear more than once in this batch:** `<m>` copies are left out (`<file>` page `<p>`, kept: `<file>` page `<p>`), … |
| Warning | Courier not recognised | **Courier unknown for `<n>` orders:** `<tracking IDs>`. They are sorted normally; only a filter on `courier` cannot see them. |
| Warning | `Qty Total` differs from the lines | **Slip total differs** for `<tracking ID>`: printed `<a>`, lines add up to `<b>`. Check that order's slip when packing. |
| Refused | A shop name another account lists, or an account name taken | Under the field: **`<name>` is already a shop of `<account>`.** / **There is already an account `<name>`.** |
| Warning | No tracking ID on a label | **No tracking ID read** for order `<order ID>`. Its label is saved as usual; only a filter on `tracking_id` cannot see it. |

## Saving, reverting, reprinting

| Kind | When | Message |
|---|---|---|
| Stop | A file to replace or delete is open in another program | **`<file>` is open in another program.** Close it (e.g. the PDF viewer) and press `<button>` again. Nothing was changed. |
| Stop | Disk full or folder not writable | **Cannot write to `<folder>`:** `<reason>`. Nothing was saved. |
| Stop | The verifier found something | The dialog of [Plan › Saving](plan.md#saving): **Save anyway** or **Cancel — nothing is saved**. A reprint or an output written again has no *anyway*: **The reprint does not match its orders:** `<finding>`. Nothing was kept. / **`<file>` was not restored: the written file did not pass the check.** `<findings>` |
| Note | Saved, but a file could not be moved into place | **Batch `<b>` is saved, but `<file>` is open in another program.** Close it; the file is put in place when this date is opened again. |
| Stop | An input an amend, reprint, read again or missing output needs is missing or changed | **`<file>` (batch `<b>`) is missing from the day's inputs, or has changed.** It cannot be used. |
| Stop | Another copy of the app kept writing to the data folder for a minute | **Another copy of the app is still writing to the data folder** (`<computer>`, process `<pid>`, since `<time>`); try again in a moment. |
| Stop | Another copy saved or reverted a batch with this batch's orders after the labels were read | **Another copy of the app saved or reverted a batch of this date after these labels were read.** Nothing was saved: read the labels again. |
| Stop | **Revert** or **Amend** of a batch another copy has since followed with a newer one | **Batch `<b>` is no longer the newest batch of this date:** another copy of the app changed the date. It now shows as it is. |


## Opening

| Kind | When | Message |
|---|---|---|
| Stop | `parser.toml` or `config.toml` does not parse | **A rules file has an error:** `<file, line, col: message>`. Fix that file in the data folder. [Open folder] |
| Stop | A sort rule's filter has an error | **Sort rule `<name>` has an error:** `<line, col: message>`. The Sort rules screen opens on it. |
| Damage | A file of a date is damaged, or names another date or an older schema, or the three files do not agree | **`<date>` cannot be changed:** line `<n>` of `<file>` `<is damaged / names another date / is of schema x.y / names an order the other files lack>`. It can be viewed; nothing is written to it. |
| Journal | A date folder still holds `journal.jsonl` | The only line of its Day screen: **This date is still in the format of v0.8.0-beta.4 and older: close Packing and run tools/migrate-journal.py convert on the data folder. Nothing of it is shown.** The app never converts it ([D-APP-45](../decisions/date-files.md)). |
| Changed | `orders.csv` or `order-contents.toml` changed outside the program or missing | The yellow card of [Day › A changed or missing file](day.md). |
| Newer | A file of a date is of a newer major schema | **This date was saved by a newer Packing (v`<app>`, schema `<x.y>`); this copy reads `<3.x>`. Update this copy to work on it.** Nothing of it is shown or written. |
| Note | A date's files hold a key or column a newer copy wrote, or a file of a newer Y | Muted on the Day screen: *This date holds data of a newer Packing (v`<app>`) that this copy does not know. Update this copy to work on it.* The date opens for viewing only. |
| Note | A date's files hold a key or column this version does not know, written by this version or an older one | Muted on the Day screen, once per key or column: *`<file>` line `<12>`: `<label_batches[].colour>` is not known to this version; this date opens for viewing only.* |
| Note | `packing-app.toml`, `parser.toml` or `config.toml` of this version or older holds a key this version does not know | In Settings › *Data*, row *Kept, not read*: *`<file>`, line `<n>`: `<key>` is not a key this version knows. It is kept and not used.* |
| Stop | `packing-app.toml`, `parser.toml` or `config.toml` is of a newer major | **`<file>`: schema `<x.y>` is of a newer format: this copy reads `<1.x>`. Update this copy.** |
| Warning | An input of a live batch is missing or changed | **`<file>`, an input of batch `<b>`, is missing or has changed.** Amend, reprint and reading labels again cannot use it. |
| Warning | An output is missing | On its batch card: **⚠ missing**; **Open** and **Print** write it again and check it. |
| Note | Data of v0.1 or v0.4 in the data folder | **This folder also holds data of Packing `<v0.1 / v0.4>` (`<labels\ / Toko Contoh\, …>`). It is not read.** [Open folder] |

## Checking and reading labels again

| Kind | When | Message |
|---|---|---|
| Note | **Check data** found empty cells the labels fill | *2 empty cells the labels fill ▸*, each `<Order ID> · batch <b> · <column>`, and **Read labels again**. None: *Every order has what its label holds.* |
| Note | **Check data** on a date whose label PDFs are not all there (archived, an input missing) | *3 empty cells, not recoverable: the label PDFs are not all there ▸*; none: *No cell is empty. The label PDFs of this date are not all there.* |
| Stop | A batch's group PDFs do not match its labels read again | **The labels were not read again: the group PDFs do not match. Nothing was written.** `<findings>` |
| Stop | An input of a batch is missing or changed | **`<file>`, an input of batch `<b>`, is missing or has changed.** Nothing was written. |
| Stop | A batch's labels give other group PDF names, an unknown logo or tag, or a shop in no account | **Batch `<b>` cannot be read again: `<why>`. Nothing was written.** |
