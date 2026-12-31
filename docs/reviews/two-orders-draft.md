# One label for two orders: the draft

Review 2 of the change ([R-LABEL-21](label.md)). It is not built. The shop, names and numbers below are made up.

## In short

The platform sometimes ships two orders of one buyer in one package: one label, two Order IDs, one packing list with
the items of both.

- The app keeps every Order ID the label prints. Today it keeps the first and drops the second without a word.
- Searching either ID finds the label. A reminder for either ID finds it too.
- The label counts as 2 orders. Only the count per courier is a question: **Q1**.
- The items stay together under the label, as printed. The label does not say which order an item belongs to, so the app
  does not either.
- Dates already saved open as before. **Check all** in Check data finds the 4 labels saved with one ID missing, and
  **Fix** adds it.
- Not picked: a file with a row for each order. It would say no more than this, and every date would get a seventh file.

## Question

**Q1. At the pickup, do you compare the app's J&T count with the packages you hand over?** Example: batch 2 has 128
labels, and one of them holds 2 orders. 86 of the packages go to J&T.

| Your answer | The J&T line says | The batch says |
|---|---|---|
| **Yes** (recommended) | 86, the same as your packages | 129 orders; the couriers add up to 128 |
| No | 87, one more than your packages | 129 orders; the couriers add up to 129 |

## The files

`pages.csv` gets one new column, `combined_order_ids`: the label's other Order IDs, after the one in `order_id`. It is
empty for every normal label. Here page 1 is a normal label,
page 2 a label for two orders, and page 3 the rest of its packing list:

```
pdf_id,page,batch_id,group_code,output_page,order_id,part,shop,courier_code,tracking_id,content_id,total_quantity,ship_by_date,weight_grams,province,city,district,combined_order_ids,schema:1.1
1,1,1,A,1,580000000000000001,1,Toko Alfa,jnt-express,JY0000001234,1,1,2026-10-08,500,JAWA BARAT,KAB. CONTOH,CONTOH TENGAH,,
1,2,1,A,2,580000000000000002,1,Toko Alfa,jnt-express,JY0000001235,2,2,2026-10-08,900,JAWA BARAT,KAB. CONTOH,CONTOH UTARA,580000000000000003,
1,3,1,A,3,580000000000000002,2,,,,,,,,,,,,
```

The other files get no new field. The courier counts in `summary.toml` follow Q1.

## Cases

**New batch.** You press **Read labels**, then **Save batch**.

```
A label with two Order IDs                  → saved, with both
  today: saved, the second ID dropped
The same label in two PDFs                  → left out, as today
One of its orders also has a label of its   → the check before saving names the order
own, in this batch or an earlier one of       Save anyway: both labels are printed, set one aside
the date (never happened yet)                 Cancel: nothing is saved
  today, for the second order: both are printed without a word
  today, for the first order: the app asks which label to keep, and the other order can be lost
```

**Sort.** You look at the plan.

```
A reminder for the second order             → shown on top, as for any order
Group A, its file name                      → 89 orders, x89
Order contents                              → this label counts once: one package to pack with these items
```

**Day, Summary and Stats.** The batch is saved.

```
Orders of a date, a batch, a group, an      → 2
input PDF, a shop or account, a month
Couriers                                    → 1 or 2 (Q1)
Order contents                              → 1
Units, pick summary, pages                  → as today
```

**Search and Reprint.** You type the second Order ID.

```
Search                                      → one card with both IDs and all the items
  today: nothing found
Export                                      → both IDs in the Order ID cell, the items once
Reprint                                     → finds the page, and shows both IDs beside it
```

**Check data.** You press **Check all**. The 3 dates that have such a label are listed under *dates to fix*.

```
The second ID is missing                    → listed as a difference; Fix adds it, and the date then counts 2 orders
                                              the printed PDFs and their file names stay the same
```

## To remember

- Order contents count such a label once, because it is one package to pack. Orders count it as 2, as you said:
  *"according to platform and correctness, this counts as 2"*. Couriers follow Q1.
- An older copy of the app opens a date saved by this version, but cannot change it, as with every column added.
