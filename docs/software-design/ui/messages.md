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
| Warning | **Check** found the batch's orders on the 7 dates before | **Saved on the 7 dates before: `<n>` orders**, then `<order ID>` · `<date>`, batch `<b>` · *the same label* / *differs: the tracking ID* |
| Refused | The open batch changed while **Check** ran | **The batch changed while it was checked. Check again.** |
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
| Note | Saved, but a file could not be moved into place | **Batch `<b>` is saved, but `<file>` is open in another program.** Close it; the next start asks to finish it. |
| Stop | A reprint written again names an order no live batch holds any more | **Order `<id>` is no longer saved, so `<file>` cannot be written again.** |
| Stop | An input an amend, reprint, read again or missing output needs is missing or changed | **`<file>` (batch `<b>`) is missing from the day's inputs, or has changed.** It cannot be used. |
| Stop | Another copy of the app kept writing to the data folder for a minute | **Another copy of the app is still writing to the data folder** (`<computer>`, process `<pid>`, since `<time>`); try again in a moment. |
| Stop | A change of the date did not finish and waits for an answer at start | **A change of `<date>` did not finish (`<folder>`); open Packing again to resume or discard it.** |
| Stop | An undo, or an amend that leaves out an order, while a reprint holds an order of the batch | **Reprint `<n>` of `<date>` holds orders of this batch, so they cannot be taken out of it.** Nothing was changed. |
| Stop | Another copy saved or reverted a batch with this batch's orders after the labels were read | **Another copy of the app saved or reverted a batch of this date after these labels were read.** Nothing was saved: read the labels again. |
| Stop | **Revert** or **Amend** of a batch another copy has since followed with a newer one | **Batch `<b>` is no longer the newest batch of this date:** another copy of the app changed the date. It now shows as it is. |


## Opening

| Kind | When | Message |
|---|---|---|
| Stop | `parser.toml` or `config.toml` does not parse, or the data folder cannot be written | The [Start](start.md#a-data-folder-that-does-not-open) card: **The data folder cannot be opened**, the reason (`<file, line, col: message>`), and **Open read-only**. |
| Stop | A sort rule's filter has an error | **Sort rule `<name>` has an error:** `<line, col: message>`. The Sort rules screen opens on it. |
| Damage | A file of a date is damaged, or names another date or an older schema, or the three files do not agree | **`<date>` cannot be changed:** line `<n>` of `<file>` `<is damaged / names another date / is of schema x.y / names an order the other files lack>`. It can be viewed; nothing is written to it. |
| Changed | `orders.csv` or `order-contents.toml` changed outside the program or missing | The yellow card of [Day › A changed or missing file](day.md). |
| Newer | A file of a date is of a newer major schema | **This date was saved by a newer Packing (v`<app>`, schema `<x.y>`); this copy reads `<3.x>`. Update this copy to work on it.** Nothing of it is shown or written. |
| Note | A date's files hold a key or column a newer copy wrote, or a file of a newer Y | Muted on the Day screen: *This date holds data of a newer Packing (v`<app>`) that this copy does not know. Update this copy to work on it.* The date opens for viewing only. |
| Note | A date's files hold a key or column this version does not know, written by this version or an older one | Muted on the Day screen, once per key or column: *`<file>` line `<12>`: `<label_batches[].colour>` is not known to this version; this date opens for viewing only.* |
| Note | `packing-app.toml`, `parser.toml` or `config.toml` of this version or older holds a key this version does not know | In Settings › *Data*, row *Kept, not read*: *`<file>`, line `<n>`: `<key>` is not a key this version knows. It is kept and not used.* |
| Stop | `packing-app.toml`, `parser.toml` or `config.toml` is of a newer major | **`<file>`: schema `<x.y>` is of a newer format: this copy reads `<1.x>`. Update this copy.** |
| Warning | An input of a live batch is missing or changed | **`<file>`, an input of batch `<b>`, is missing or has changed.** Amend, reprint and reading labels again cannot use it. |
| Warning | An output is gone and an input PDF it is made from is gone or changed | On its row: **⚠ missing**, no button. When every input PDF it is made from is there, **Print** and **Open** are greyed and make it again (tooltip *`<file>` is not in the folder: Open and Print make it again.*). |
| Note | The date holds no input PDF (Cleanup) | On each output PDF row of the Day screen: *PDF deleted*, no button. On the Cleanup page: *All PDFs deleted* or *Output PDFs deleted*. |
| Note | Data of v0.1 or v0.4 in the data folder | **This folder also holds data of Packing `<v0.1 / v0.4>` (`<labels\ / Toko Contoh\, …>`). It is not read.** [Open folder] |

## Checking and reading labels again

| Kind | When | Message |
|---|---|---|
| Note | **Check** on the [Check data](check-data.md) page found orders that differ from their labels, or a batch or sort rule with no label order | *2 orders differ, no label order ▸*, each field `<Order ID> · <field>: <saved> → <label>`, each batch *Batch 1 · Label order: (none) → \<legacy order\>*, and **Fix**; *1 rule has no label order and prints in the legacy order.* in the Sort rules section; the foot *3 dates and 1 sort rule to fix* and **Fix all**. None: *Matches its labels.*, *Each sort rule has its label order.* |
| Note | **Stop** on the Check data page | *Stopped: not checked* on the date being read |
| Note | **Check** found a logo or tag the rules do not know, values that look wrong, or an older format | *1 courier logo to name*, each *Courier logo not known · 3 orders keep their courier* and **Name**; *2 values to look at*, each `<Order ID> · City: "Kota Bandung " has stray spaces` (or *Courier zzz is not in the rules*, *Shop … is in no account*, *No items*, *`<product>`: quantity 0*, *Pages 3-9 are not in its input PDF*, *Weight 0 g*); *older format*, *Older format (3.0): Fix writes it as this version does* |
| Note | **Check** on a date it cannot read | *No batch*, *All PDFs deleted*, *Changed outside Packing: open the date*, *Input PDF missing: `<file>`*, or why |
| Stop | A batch's group PDFs do not match its labels read again | **The labels were not read again: the group PDFs do not match. Nothing was written.** `<findings>` |
| Stop | An input of a batch is missing or changed | **`<file>`, an input of batch `<b>`, is missing or has changed.** Nothing was written. |
| Stop | Reading labels again with no saved orders to correct, and the labels give other group PDF names, an unknown logo or tag, or a shop in no account | **Batch `<b>` cannot be read again: `<why>`. Nothing was written.** |
