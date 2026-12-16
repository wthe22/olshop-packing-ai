# Steps 3–6: from chosen files to orders

## 3. Choose the files

- **Add files** or a drop gives paths. Each file is read quickly: name, size, times, **page count** and
  **SHA-256** of its bytes.
- A dropped file whose name does not end in `.pdf` is not listed; a line names it.
- One path chosen twice is listed once. The same bytes under another path are listed and marked *Same
  file as file n* ([D-APP-10](../decisions/app.md)).
- A file whose SHA-256 is an input of a live batch of this date is marked *Used in batch n*. On an amend's
  selection page the batch being redone is never that batch: its own files, chosen again from anywhere,
  are the same files.
- A file that does not start with `%PDF-` is marked *Not a PDF*; one that asks a password, *Password
  protected*; one that does not open, *Damaged PDF*. Each mark says what to do.
- A file read from the date's stored inputs, where it is named by its batch, number and hash (an amend's own files), keeps the
  name `day.toml` gives it, so `day.toml`, the trace and the summary name the download.
- The list is **sorted by file name**: the download's name starts with its time and part number, so name
  order is download order. This is the **reading order** of the batch.
- The **sort rule** is chosen on the Sort screen, after reading ([Sort › The sort rule](../ui/sort.md#the-sort-rule)); the Sort screen's **Back** keeps the rule chosen there
  ([D-RULES-7](../decisions/rules.md), [D-RULES-5](../decisions/rules.md)).

**Blocks:** each mark above greys **Read labels** until the file is taken off
([D-APP-59](../decisions/app.md)). A mistake in `parser.toml` or `config.toml` stops every read with a card
naming the file, the line and the mistake. A `parser.toml` that still holds `instant_tags` or lacks
`[order_id] captioned`, `[ship_by] captions` or `[packing_list] text` stops it too, with the lines to add
([D-APP-60](../decisions/app.md)).

**Check:** is name order always the order the owner wants? (A file renamed by hand moves its orders inside
their order contents.)

## 4. Read the pages

The worker thread opens the files in reading order and reads every page, with a progress bar and
**Cancel**; nothing is written. A page gives ([reading](../labels/reading.md)):

| Value | How |
|---|---|
| **Order ID** | The forms of `[order_id]` in `parser.toml`: each of `forms` as a whole token, then the collapsed text, then each `captioned` form after its caption ([reading](../labels/reading.md#order-id-from-the-label), [parser.toml](../rules-file/parser.md)) |
| **Label part** | A tracking ID, or an image in the header band (top 40 pt); not the slip page of a split label ([reading](../labels/reading.md#copies-and-multi-page-orders)) |
| **Tracking ID** | A token matching a form of `parser.toml`, fully; on an instant label, which prints none, the pickup code after its courier's `tracking_caption` |
| **Courier and clue** | Logo bytes, else appearance, against the tracking form; text where no image can be read; the caption on an instant label ([courier](../labels/courier.md)) |
| **Ship by** | The date after a caption of `[ship_by] captions`: `In transit by: dd/mm/yyyy hh:mm` or `Batas Kirim: dd-mm-yyyy` |
| **Pickup code** | `Kode Pengambilan` on an instant label |
| **Sender** | The text around the `Pengirim` caption, and the name read there ([reading](../labels/reading.md#the-sender)) |
| **Slip** | The table by text position: name, variation, Seller SKU, quantity per row; `Qty Total` |
| **Fingerprint** | Text runs with positions and header-image hashes ([reading](../labels/reading.md#page-fingerprint)) |

**Check:** the three searches find the Order ID of every style the shop receives (TikTok, Tokopedia,
Shopee-style); a new style with another caption is asked about (step 6), and **Add form** saves a form
for it.

## 5. Copies and orders

Pages are walked once, in reading order, page order ([duplicates](../app/duplicates.md#1-copies)):

1. A page with an Order ID and a label part (a tracking ID, a header image, the receiver's area or the
   sender) **starts a copy** of that order.
2. A page with no label part **continues** the copy of the page before it in the same input; an Order ID
   on it must be that copy's.
3. A copy's values: the tracking ID, courier, ship-by and sender of its first page; the item lines of every slip
   table of its pages, in page order; the `Qty Total` of its last slip that prints one.
4. Copies are grouped into **orders** by Order ID. One copy is normal; two or more is a **repeat** (step 8).

**Left out** ([D-APP-59](../decisions/app.md)), never a stop: a page headed *Packing List*; the first page of
an input that would continue a copy (*Not a label*); a label page with no Order ID found or typed; a
continuation page with another order's Order ID. The pages that continue a page left out go with it. They
are kept with the batch in `day.toml` (`left_out_pages`) and listed on the Day card.

**Warnings:** a copy with no slip table (saved with no items, so it goes to the rest group); a label whose
slip is on the next page (a split label).

**Keeps:** I1 — every page is in exactly one copy or left out, every copy in one order, a copy's pages
consecutive.

**Check:** a copy is told from a continuation by its content ([D-LABEL-12](../decisions/label.md)).

## 6. Checks and the questions

- **`Qty Total`** against the lines of each copy: a difference is a warning with the Order ID, the printed
  total and the sum. The Shopee-style slip prints no total and is never checked.
- **An unseen header image** — a candidate whose hash is in no list — opens *Which courier is this logo?*
  before the plan. A courier or *Not a courier* is written into `parser.toml` at once, so it is
  asked once ever; *I don't know* writes nothing ([New batch](../ui/new-batch.md#the-logo-prompt)).
- **The read's questions** ([New batch](../ui/new-batch.md#the-read-questions)), after the logos and tags:
  each label page with no Order ID, each order with no tracking ID, and each group of orders whose logo and
  tracking ID name different couriers or none. A value typed or picked is for this batch only and kept with
  it; **Add form** and **New courier** write `parser.toml` and the draft is read again. **Skip** leaves it as
  read: the page left out, the order with no tracking ID or courier.
- **Unknown courier** and **no tracking ID** left after the questions are warnings: the order is sorted
  normally; only a filter on `courier` or `tracking_id` cannot see it.

- **The account of each copy**: the longest listed shop name found in its sender names its shop; its account
  is the account that lists that shop ([accounts](../app/accounts.md#the-account-of-an-order)). After the logo
  prompt, *Which account are these orders for?* asks about each sender no account lists, once per name
  ([New batch](../ui/new-batch.md#the-shop-prompt)). The answer is written into `config.toml` at once.
  **Abort** discards the read. **Skip** writes nothing and goes on with those orders under **No
  account**, their shop as read ([D-APP-58](../decisions/accounts.md)). A label with no sender is under
  **No account** ([D-APP-37](../decisions/accounts.md)).

**Check:** these are warnings, not stops. Every listed shop has an account before the plan, unless the shop
prompt is skipped.
