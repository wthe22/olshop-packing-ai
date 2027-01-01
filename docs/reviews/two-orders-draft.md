# One label for two orders: the draft

Not built ([R-LABEL-21](label.md)). The shop, names and numbers below are made up.

## In short

The platform sometimes ships two orders of one buyer in one package: one label, two Order IDs, one packing list with
the items of both.

- The app keeps every Order ID of the label. Today it keeps one and drops the other without a word.
- Searching either ID finds the label, in Search, Reprint and Reminders.
- The Day page says *labels* in place of *orders*, and the other screens too (Q1). A label with two orders is 1 label, as it
  was 1 order until now, so the numbers stay.
- `pages.csv` is renamed to `label-pages.csv` (Q2).
- With the new column alone, dates already saved open as before.
- 4 saved labels have one ID missing. **Check all** in Check data finds each whose input PDF is still there, and **Fix** adds
  the ID.
- Not picked: a file with a row for each order. It would say no more than this, and every date would get a seventh file.

## Questions

**Q1. Should the other screens say *labels* too?** You save batch 3, the Day page says *128 labels*, and you open its
Summary. Today the same number is *128 orders* there, and on Sort, Stats, Cleanup, Search and the summary PDFs.

- **Yes** (recommended): *128 labels* everywhere, the same word for the same number.
- **No**: only the Day page changes.

**Q2. When should the file get its new name?** Every saved date has a `pages.csv`, so a new name means that the app updates
all dates once, with the question at the start, and older versions cannot open them any more.

- **In v0.14** (recommended): the sort rule rework updates every date then anyway, so it happens once. v0.13 adds only the
  new column, and no date needs an update.
- **In v0.13**: all dates are updated for v0.13, and again for v0.14.

## The files

This is `pages.csv` with the new column; Q2 changes only its name.

- `order_id`: the main Order ID, the one at the bottom of the page. A page after the first keeps the Order ID printed on it,
  also when that is not the main one.
- `other_order_ids`, new: the label's other Order IDs, with a `+` between them when there are more than one.

Page 1 is a normal label, page 2 a label for two orders, page 3 the rest of its packing list, and page 4 a label for three
orders, which never happened yet:

```
pdf_id,page,batch_id,group_code,output_page,order_id,part,shop,courier_code,tracking_id,content_id,total_quantity,ship_by_date,weight_grams,province,city,district,other_order_ids,schema:1.1
1,1,1,A,1,580000000000000001,1,Toko Alfa,jnt-express,JY0000001234,1,1,2026-10-08,500,JAWA BARAT,KAB. CONTOH,CONTOH TENGAH,,
1,2,1,A,2,580000000000000002,1,Toko Alfa,jnt-express,JY0000001235,2,2,2026-10-08,900,JAWA BARAT,KAB. CONTOH,CONTOH UTARA,580000000000000003,
1,3,1,A,3,580000000000000002,2,,,,,,,,,,,,
1,4,1,A,4,580000000000000004,1,Toko Alfa,jnt-express,JY0000001236,3,3,2026-10-08,700,JAWA BARAT,KAB. CONTOH,CONTOH UTARA,580000000000000005+580000000000000006,
```

The other files keep their fields. `order_count` in `summary.toml` counts labels, as it does today.

## Cases

**New batch.** You press **Read labels**, then **Save batch**.

```
A label with two Order IDs                  → saved, with both
  today: saved, the other ID dropped
The same label in two PDFs                  → left out, as today
The main order also has a label of its own  → the app asks which label to keep, as today
The other order also has a label of its     → the check before saving names the order
own (never happened yet)                      Save anyway: both labels are printed
  today: both are printed without a word       Cancel: nothing is saved
```

**Search, Reprint and Reminders.** You type the other Order ID.

```
Search                                      → the label, with both IDs and all the items
  today: nothing found
Export                                      → its other IDs in a column of their own, Other Order IDs
Reprint                                     → its page, with both IDs beside it
  today: Not in this PDF
A reminder                                  → found, as for any order; it shows the ID you typed
  today: Not found
```

**Day, Sort, Summary, Stats and Cleanup.** You read the counts.

```
128 orders                                  → 128 labels; the number is the same (Q1)
```

**Check data.** You press **Check all**. The 3 dates that have such a label are listed under *dates to fix*.

```
The other ID is missing                     → listed as a difference; Fix adds it, and puts right the other
                                              differences listed for that date
                                              the printed PDFs and their file names stay the same
```

## To remember

- The app counts labels, not orders: *"N orders should just be renamed to N labels"*.
- The Day summary counts labels too (Q1). Now it counts an order that is saved in two batches of one date once, while the Day
  page counts both of its labels; as *labels* both say 2. No date has such an order.
- Search's export gets a column, *Other Order IDs*, so a label found by its other ID shows that ID in the file. Nobody asked for
  it.
- Texts about one order keep the word: *Order ID*, *Order contents*, *2 orders repeated*, the reminders.
- v0.12 opens a date saved by v0.13, but cannot change it, as with every column added.
