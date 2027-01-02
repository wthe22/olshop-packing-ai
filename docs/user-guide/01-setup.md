# Setting up the program

The app **Packing** runs on a Windows PC. It takes the *Shipping label + Packing slip* PDFs of one
download from the seller centre, sorts the orders into label groups, and writes one group PDF per group
to print. No terminal is needed.

## Set up the program folder

The app is two files, not an installed program.

1. Make a folder `Packing` in a place you can write to, for example `D:\Packing\`, and copy into it
   `Packing.exe` and `pdfium.dll` (the output of `tools/make-portable.sh`, found in `var/`,
   or the files you were given). **Do not** put them under `C:\Program Files` — Windows does not let the app
   write there.
2. The folder must contain `Packing.exe` (the program) and `pdfium.dll` (the PDF reader it uses).
3. Make a shortcut to `Packing.exe` on the Desktop or the taskbar: right-click `Packing.exe` →
   *Show more options* → *Send to* → *Desktop (create shortcut)*. Start the program from the shortcut.

Beside the program the app keeps one file of yours, `packing-app.toml` (where the data is kept, and the
theme). Three more are in the data folder: `parser.toml` (the couriers and how the app tells them apart),
`config.toml` (the accounts with their shops, and the sort rules) and `app.toml` (your reminders, and
deleting old output PDFs). Copying the whole folder to another PC moves the program and all its data along;
pointing a second PC at the same data folder shares the accounts, the sort rules, the reminders and that setting too.

## The first start

![The first start](images/01-start.png)

The first time, the app asks **Where should the data be kept?**

- **Use this folder** keeps the data in `packing-data` beside the program (*Next to the program*).
  Choose this for a normal setup.
- **Choose a folder** picks another folder, e.g. when the program folder cannot be written.

Nothing more is asked: the Day screen of today opens. An **account** is one shop owner's shops: a name and
the shop names its labels are sent by. The app learns them when labels are first read
([The shop prompt](02-a-day.md#the-shop-prompt)); they can also be made ahead on the **Shops** page
([Shops](03-changes.md#shops)). The data folder holds one folder per date, for every account.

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

### When the data folder cannot be opened

The card *The data folder cannot be opened* says why Packing did not open it as usual.

**The folder was not found.** If you moved or renamed it, press **Choose another folder** and pick it where it is now.
If it is on a drive that is not connected, connect the drive and start Packing again.

**It cannot be written** (a shared folder that became read-only, say), **or `parser.toml` or `config.toml` has an
error** (the card names the file, its line and column): the card offers **Open in Read-only**. Read-only shows the data as
it is and changes nothing in the data folder. The title bar says *Read-only*, and what would change
something is not shown: **+ New batch**, **Amend**, **Revert**, **Print**, the **Printed** tick, **Read
labels again**, and the changes on the Accounts and Sort rules screens. A screen that needs the
sort rules names the file with the error. It lasts until the app starts again; fix the cause, then start
Packing again.

### When a change did not finish

If Packing stopped in the middle of a change (the PC lost power while saving, say), the next start shows a
card *An unexpected error occurred*, which names what was interrupted, before any date opens. **View Batch** opens the
page it was started from; for a save that is the Sort page, with the labels read again and everything as you left it.
There Packing asks *Try again?*: **Yes** does the same as pressing the button again, and **No** cancels it and leaves the
date as it was before.

- *No changes were made*: Packing stopped before it changed anything, or an input PDF is gone. Press **OK** and do it again.
- A batch that was already saved is finished on its own, and the date opens with *Batch 5 was saved.*
- **Open in Read-only** lets you look at the data first. The bar on top keeps saying what was interrupted, with the same
  **View Batch**.

*Data was changed outside the app or damaged* means that a file of the date is not as Packing left it. **Check
Data** checks the date as it is now and names what is wrong. The interrupted operation cannot be tried again; that
page says why, and asks whether to discard it. When it says in red that a technical fix is needed, Packing cannot repair the date:
fix the files by hand if you know the technical side, or restore the data folder from a backup copy.

### When some dates are in an older format

A date saved by an older version of Packing can be in an older format. When Packing starts, or a data folder
is chosen, and finds such dates, the card *Some dates are in an older format* says how many and asks you to
migrate them. Older versions of Packing may not open or change them afterwards. **Details** shows what
changes (*In each date, the sort rules are written in the new format too, and pages.csv is renamed to label-pages.csv*)
and the dates. Nothing is written before your answer, and
no date opens. **Migrate** brings the dates up to date one after another and shows *Migrating dates: 12 of
300*; their PDFs stay as they are. A date that cannot be migrated (a file of it was changed outside the app,
say) stays as it was, and **Details** names its reason; **Migrate** tries again. **Open in Read-only** opens every
date as it is and changes nothing. Packing never migrates on its own.

The parse rules (`parser.toml`) of Packing v0.10.0-alpha.15 and older are asked about in the same card:
*The parse rules are in an older format*, or with dates *Some files are in an older format*. **Migrate** keeps
the old file beside it as `parser 1.0.toml` and writes the new one, each courier's logos, tracking ID and
keywords in a label profile named *Default*. The sort rules (`config.toml`) of Packing v0.13.0-alpha.13 and older are asked
about there too: the old file is kept as `config 2.0.toml` (or `config 1.0.toml`), and your orders still go to the same
groups. **Open in Read-only** reads both as the new form without writing.

Data of version 0.7 and of 0.8.0-beta.4 and older (a date's `input` and `output` folders, `journal.jsonl`) is
not read by this version.
