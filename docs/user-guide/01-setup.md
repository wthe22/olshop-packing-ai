# Setting up the program

The app **Packing** runs on a Windows PC. It takes the *Shipping label + Packing slip* PDFs of one
download from the seller centre, sorts the orders into label groups, and writes one group PDF per group
plus one summary PDF to print. No terminal is needed.

## Set up the program folder

The app is two files, not an installed program.

1. Make a folder `Packing` in a place you can write to, for example `D:\Packing\`, and copy into it
   `Packing.exe` and `pdfium.dll` (the output of `tools/make-portable.sh`, found in `target/portable/`,
   or the files you were given). **Do not** put them under `C:\Program Files` — Windows does not let the app
   write there.
2. The folder must contain `Packing.exe` (the program) and `pdfium.dll` (the PDF reader it uses).
3. Make a shortcut to `Packing.exe` on the Desktop or the taskbar: right-click `Packing.exe` →
   *Show more options* → *Send to* → *Desktop (create shortcut)*. Start the program from the shortcut.

Beside the program the app keeps one file of yours, `packing-app.toml` (where the data is kept, and the
theme). Two more are in the data folder: `parser.toml` (the couriers and how the app tells them apart) and
`config.toml` (the accounts with their shops, and the sort rules). Copying the whole folder to another PC
moves the program and all its data along; pointing a second PC at the same data folder shares the accounts
and the sort rules too.

## The first start

![The first start](images/01-start.png)

The first time, the app asks **Where should Packing keep its data?**

- **Use this folder** keeps the data in `packing-data` beside the program (*Next to the program*).
  Choose this for a normal setup.
- **Choose a folder** picks another folder, e.g. when the program folder cannot be written.

Nothing more is asked: the Day screen of today opens. An **account** is one shop owner's shops: a name and
the shop names its labels are sent by. The app learns them when labels are first read
([The shop prompt](02-a-day.md#the-shop-prompt)); they can also be made ahead on the **Accounts** screen
([Accounts](03-changes.md#accounts)). The data folder holds one folder per date, for every account.

## Several PCs on one data folder

More than one person can work at the same time: start Packing on each PC with the same data folder
(e.g. a shared network folder chosen with **Choose a folder**, or the same program folder). Each copy
shows what the others save within a few seconds. When two save at the same moment, one waits for the
other; if the other saved some of the same orders, Packing asks to read the labels again.

## A new version of the program

Close the app, then copy the new `Packing.exe` and `pdfium.dll` over the old ones. Your two files and
the `packing-data` folder stay as they are.

A data folder used by version 0.1 (with `labels\`, `state.json`, `categories.toml`) or by version 0.4
(one folder per shop owner) is not read by this version and never deleted: the Day screen says so with
**Open folder**.

### Dates of an older Packing

Version 0.8.0-beta.5 keeps each date in three files: `day.toml`, `orders.csv` and `order-contents.toml`.
A date saved by version 0.8.0-beta.4 or older still holds a `journal.jsonl` until it is converted. Packing
does not convert it: before any date opens, the card *Dates of an older Packing* says *3 dates are in the
format of v0.8.0-beta.4 and older. Close Packing and run tools/migrate-journal.py convert on the data folder;
until then they are read-only.*

- **Open** opens the data folder as usual. Each of those dates shows only one line naming the script, and
  nothing of it is shown until it is converted.
- **Open read-only** shows the data as it is and changes nothing in the data folder. The title bar says
  *Read-only*, and what would change something is not shown: **+ New batch**, **Amend**, **Revert**,
  **Print**, the **Printed** tick, **Read labels again**, **Reprint**, and the changes on the Accounts and
  Sort rules screens. It lasts until Packing starts again.

The same card comes when another data folder is chosen that has such dates. To convert them, close every copy
of Packing that uses the data folder, then run (Python 3.11 or later):

```
python tools\migrate-journal.py convert "D:\Packing\packing-data" --dry-run
python tools\migrate-journal.py convert "D:\Packing\packing-data"
```

`--dry-run` lists what would happen and changes nothing. `--help` prints the script's usage; a double-click
prints it too and changes nothing. Each date it converts keeps `orders.csv` and `order-contents.toml` as they are and gets
a new `day.toml`; its journal and its old `day.toml` go into a folder `update v0.8.0-beta.5` in the date
folder. A date that does not check out is left as it is and named, with why: open it once in the older
Packing, then run the script again. Those three files are the program's: every save writes them whole, so a
column added to `orders.csv` by hand is not kept; edit a copy.

If something looks wrong after converting, close Packing and run
`python tools\migrate-journal.py revert "<data folder>"`: it puts each journal and old `day.toml` back. A
date saved to after the conversion is left as it is and named. Once the dates look right,
`python tools\migrate-journal.py delete "<data folder>"` deletes the `update v0.8.0-beta.5` folders; there is
no way back after that. Both take `--dry-run` first.

A data folder of version 0.7 (dates with `input` and `output` folders) is first updated by Packing
v0.8.0-beta.4's **Update**, then converted by the script; until then the Day screen says *These dates still
keep their files in the input and output folders of Packing v0.7 (the dates). Update them with Packing
v0.8.0-beta.4, then run tools/migrate-journal.py.* An Update of an older version is reverted by
`python tools\update-backup.py revert "<data folder>"` and its folders deleted by
`python tools\update-backup.py delete "<data folder>"` (`--dry-run` first lists what each would do).

A date converted by version 0.8.0-alpha.8 or older keeps its old folders in `v0.7 backup`. Close Packing, then run
`python tools\remove-v07-backup.py "<data folder>"` (`--dry-run` first lists what it would remove). It deletes
a date's `v0.7 backup` only when every file in it is in the date folder, and names what is missing otherwise.
