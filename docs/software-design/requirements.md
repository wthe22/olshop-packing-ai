# Requirements

## The PC app

| Tool | Runs on | Does |
|---|---|---|
| **PC app** | Windows PC, Rust + Tauri window | The input PDFs with packing slip of every shop → label groups shown and adjusted on screen, one PDF per group, each verified before it is saved, and a summary made from the records; revert and amend of the newest batch; search ([PC app](app/README.md), [Screens](ui/README.md)) |

The owner of the app prepares the labels of one or more shop owners, each an **account** with its shops
([accounts](app/accounts.md)); one batch may hold the labels of several accounts.

## Concepts

| Term | Meaning |
|---|---|
| **Account** | One shop owner's shops: a name and the shop names its labels are sent by, in `config.toml`; every order names its account and shop |
| **Date files** | `day.toml`, `label-pages.csv`, `order-contents.csv`, `problems.toml`, `summary.toml` and `checksum.toml`: the truth of a date, for every account ([files](data/files.md)) |
| **Input PDF** | A label download, stored by its content: `{batch} Input {pdf} {short hash}.pdf` in its date folder |
| **Sort rule** | A named list of label group rules in `config.toml`; a batch is sorted by one ([rules file](rules-file/README.md)) |
| **Label group** | One entry of a sort rule: code, name and **filter**. Its filter takes orders from what is left; its orders are written as one **group PDF** |
| **Group PDF** | The output of one label group: `{batch}-{code} {name} x{count}.pdf`, its orders' label pages re-ordered by **order content** ([groups](labels/groups.md)) |
| **Summary PDF** | A batch's summary saved on request: the units to take from stock and a page of facts ([summary PDF](labels/summary-pdf.md)) |
| **Order content** | An order's lines as (product name, variant, quantity), sorted. Orders with the same order content are packed the same way and are consecutive in their group PDF |
| **Copy** | One appearance of an order's label in the inputs: its label page and the continuation pages right after it. An order with two or more copies is a **repeat** ([repeated orders](app/duplicates.md)) |
| **Filter** | A condition in the filter language (free AND / OR / NOT), e.g. `items.all(name.contains("sepatu")) and total_quantity == 1` |
| **Order** | Key: the number its label prints (`Order ID`) — 18 digits on the TikTok and Tokopedia labels, 14 characters on the Shopee-style one. One tracking ID and one or more item lines |
| **Item line** | Product, variant, Seller SKU and quantity, from the label's packing slip. An item is its name and variant |
| **Display name** | Product name up to the first `\|`, trimmed; then ` — ` and the variant, left out when empty. Examples: `Spion Beat — Standard, honda`; `Sepatu Standar Samping Motor` |

## Features

Each requirement has a scoped ID `F-<SCOPE>-n` ([scopes](../README.md#scopes)).

### Labels and groups (LABEL, RULES)

- **F-LABEL-1** Read the input PDFs (*Shipping label + Packing slip*); per order take each value from the label
  and its slip ([reading](labels/reading.md)).
- **F-LABEL-2** Find each order's pages and its item lines; an order can span several pages. A page's Order ID
  comes from the label text (three-step search); a page without a label part continues the copy right before it.
- **F-LABEL-3** Build the label groups from the batch's sort rule: each group, in order, takes the matching
  orders from what is left; the last may have no filter and takes the rest; leftovers are a final group.
- **F-LABEL-4** Write one PDF per label group (pages unchanged), its orders re-ordered by order content, sorted
  by (orders descending, order content ascending), inside one order content in reading order. An order already
  saved on the same date is left out and warned.
- **F-LABEL-5** Make a summary of a batch or a day from the records: the units to take from stock and the facts;
  saved as an A4 PDF, for all accounts or one, only on request ([D-APP-55](decisions/date-files.md)).
- **F-LABEL-6** Find the orders that appear more than once in a batch, count them, and let the owner choose
  which copy stays; every order is written once.

### Batch and data (APP)

- **F-APP-1** Stop with a clear message on any problem; nothing is left half-written.
- **F-APP-2** Input: one or more *Shipping label + Packing slip* PDFs per batch; plain labels stop the batch
  with instructions.
- **F-APP-3** One **Save** saves the batch completely or not at all; batch numbers run through a date, across
  accounts.
- **F-APP-4** The newest batch of a date can be reverted (undone), its PDFs saved or discarded, or amended
  (redone in place).
- **F-APP-5** A label file already used on the date is recognised before reading, and one file chosen twice is
  read once.
- **F-APP-7** Every output is checked before it is saved by code independent of the code that wrote it: every
  input page appears exactly once — written or left out on purpose — and every output page is its source page
  unchanged ([verification](app/verification.md)).
- **F-APP-8** Accounts, each with the shops whose labels are its orders: an order's account is found from the
  shop on its label, and a shop no account lists is asked about once before the plan ([accounts](app/accounts.md)).
- **F-APP-9** Every saved fact is kept once, in the date's files, and every order is traceable to its input and
  pages ([data](data/README.md)).
- **F-APP-10** Saved orders can be found and their group PDF opened and printed again; a lost output is
  written again from the stored inputs ([search](app/search.md)).
- **F-APP-11** Reminders: an Order ID with notes, kept until the owner deletes it; each says whether the order
  is printed in a saved batch, and where. It is for the date it was added on and the 7 after it, and is shown
  when its label is read and on the day it is saved ([Reminders](ui/reminders.md)).
- **F-APP-12** The pages of a group PDF that the printer skipped or spoiled can be printed again by their page
  numbers, as often as it takes; a page is found by an Order ID or a tracking ID and looked at first; nothing of
  it is kept ([Reprint](ui/reprint.md)).

### Screens (UI)

- **F-UI-1** A Windows program; daily use needs no terminal ([Screens](ui/README.md)).
- **F-UI-2** A batch is shown as a plan (the label groups of its sort rule, with counts and order contents) that
  can be changed for this batch only — skip, move, add a one-off group, rename a file — before anything is
  written.
- **F-UI-3** The Day screen lists every batch of the open date with its accounts, its group PDFs and a
  **Summary** read in the app; a group PDF has **Print** (the print preview inside the app) and **Open**;
  a group PDF has a *Sent* mark that **Print** sets and a printed tick ([Day](ui/day.md)).
- **F-UI-4** The sort rules are edited in the app with live checks and counts.
- **F-UI-6** The files that hold repeated orders are marked; a copy that prints the same is kept once, a whole file
  printed again too, and the owner picks the copy of an order printed again otherwise, or leaves
  it out, before the plan ([Repeated orders](ui/duplicates.md)).
- **F-UI-7** A side panel lists the dates of every account and opens another date ([Panel](ui/panel.md)).
- **F-UI-8** Search finds saved orders of every account by any filter field, the account and shop among them,
  shows each one's trace, and opens its group PDF ([Search](ui/search.md)).
- **F-UI-9** The Shops page holds the accounts, their names and shops, and the separators of item names ([Shops](ui/shops.md)).
