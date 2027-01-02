# Program

## Commands between window and Rust

| Command | Does | Returns |
|---|---|---|
| `start_info()` | The data folder, opened as at [Start](#start) | The folder, why it did not open (then **Open in Read-only** is offered, or **Choose another folder** when it is not there), whether it is open read-only, the dates of an older schema (then **Migrate** and **Open in Read-only** are offered) |
| `read_only()` | **Open in Read-only**: the folder opens without its lock; every command that writes is refused | — |
| `dates_list()` | The panel: the dates of the data folder from their summaries ([search](search.md#reading-the-dates)) | Per date its orders, whether it is damaged, its folder; whether today has a group PDF not printed |
| `day_open(date)` | Open a date: the open-time checks ([save](../data/save.md#when-a-date-opens)) | Its batches, groups, Sent times and printed ticks, findings; or the damage message |
| `check_files(day, paths, redo)` | SHA-256 and page count of each chosen file; *used in batch n*; one file chosen twice is listed once | The file list |
| `read_labels(day, paths, first, redo)` | Read for `day`, the date on screen whatever date was opened since, on the worker thread with the chosen sort rule; `redo` is the batch an amend redoes. Emits `read-progress {page, pages}` | Orders, warnings, unseen logos, the senders and files to ask an account for, repeats, the plan; or the stop |
| `sort_rules()` | The Sort screen's **Sort rule**: the rules that are on, and the one to preselect ([Sort](../ui/sort.md#the-sort-rule)) | The names, the preselected one, the rule used last |
| `cancel_read()` | Stop reading a batch's labels | — |
| `name_logo(hash, answer)` | The logo prompt's answer: a courier, *Not a courier*, *I don't know* ([New batch](../ui/new-batch.md#the-logo-prompt)) | The recount |
| `answer_shop(answer)` | The shop prompt's answer: a sender's account or a new account, written into `config.toml`; or the account of a file's labels with no sender, for this read ([New batch](../ui/new-batch.md#the-shop-prompt)) | What is still to ask, or the recount |
| `resolve_repeats(choices)` | Apply the choice per group or per order ([duplicates](duplicates.md)) | One copy per order, the copies left out, the recount |
| `plan(edits)` | Skip, move, add a one-off group, rename a file; recount | Groups with counts, order contents, file names |
| `save_batch(save_anyway)` | Write, verify, commit, move ([04 Save](../workflow/04-save.md)). Emits `save-progress {stage, page, pages}` | The saved batch, or the verifier's findings (nothing saved until *Save anyway*) |
| `revert_last(day, batch, save_to)` / `start_amend(day, batch)` | Revert the newest batch, its input PDFs copied into a new folder of `save_to` or, without one, discarded / read its inputs again for an amend ([05 After the save](../workflow/05-after-save.md)); a `batch` that is no longer the newest is refused | The new folder of the PDFs, when saved / the amend's file list and read |
| `set_printed(day, batch, group, printed)` | The **Printed** tick: sets the group's `is_printed` | — |
| `print_output(day, file)` | **Print** a group PDF, and **Open** in the app's viewer: the output made ready, one not there written again first, like `open_output`; the preview and the viewer are the front end's | Opened, written again, or not kept with the verifier's findings |
| `output_pdf(day, file)` | The bytes of an output that is there, for the preview or the viewer | The PDF's bytes |
| `reprint_orders(day, file)` | [Reprint](../ui/reprint.md)'s search: the orders whose labels a group PDF holds, from the open date's files | Each order's Order ID, tracking ID, and first and last page there |
| `reprint_page(day, file, page)` | The page Reprint shows: a page, counted from 1, of a group PDF that is there, drawn whole | The picture, or none |
| `reprint_pdf(day, file, pages)` | [Reprint](../ui/reprint.md)'s **Print**: a PDF of `pages`, counted from 1, of a group PDF that is there, checked; nothing is written | The PDF's bytes |
| `set_sent(day, batch, group, sent)` | Sets the group's `press_print_time` to now once its preview is open, clears it from the **Sent** mark's ✕ | — |
| `open_output(day, file)` | The viewer's **Open with default app**: a group PDF in the PC's PDF viewer; one that is not there is written again first and checked ([search](search.md#a-missing-output)) | Opened, written again, or not kept with the verifier's findings |
| `files_read_only(day)` | **Read only** on the files card of a changed file ([Day](../ui/day.md)) | — |
| `check_date(day)` | **Check** on the [Check data](../ui/check-data.md) page: the date as its files are on disk, its labels read again without writing, on its own thread; the date open on the Day screen stays open ([D-APP-52](../decisions/date-files.md)). Emits `check-step` (the PDF, the page) | Each field of a saved order its label gives otherwise, with both values, and each page that reads otherwise; or no batch, archived, changed outside the program, an older format, or an input PDF missing |
| `cancel_check()` | **Stop** on that page, or the page closed: the date being read ends at its next page | — |
| `fix_date(day)` | **Fix** on the Check data page ([21](../workflow/05-after-save.md#21-check-and-fix)) on its own thread. Emits `check-step` | Whether the files were written, or why nothing was written |
| `migrate_day(day)` | **Fix** of a date of an older format on the Check data page: the date migrated as at the start ([start](../ui/start.md#older-dates)). Emits `check-step` | — , or why nothing was written |
| `day_summary(day, account)` | Write the date's [day summary](../labels/day-summary.md), of all accounts (`account` none) or of one, on its own thread, then the window opens it | Its path |
| `account_summary(day, batch, account)` | Write a batch's [summary of one account](../labels/summary-pdf.md#one-account), check it, then the window opens it | Its path, or the verifier's findings |
| `reminders_list()` / `reminder_add(order_id, notes)` / `reminder_edit(was, order_id, notes)` / `reminder_delete(order_id)` | The [Reminders](../ui/reminders.md) page: `app.toml` read, or read again and written under the lock, on its own thread | The lines, each with where its order is printed |
| `reminders_look(order_ids)` | These reminders' orders looked for on the dates each is for, newest first, on its own thread, and where each is written into `app.toml` | The lines |
| `accounts_list()` | The [Shops](../ui/shops.md) page: each account with its shops | The accounts |
| `accounts_save(edits, deleted)` | **Save** of its *Accounts* tab: the accounts changed or new, each with the name it had, and the names of those deleted; `config.toml` read again and written once under the lock ([accounts](accounts.md#names)) | The accounts as written, or the name refused and why |
| `rules_list()` / `rules_load(rule)` / `rules_check(rule, groups)` / `rules_save(rule, groups)` | The Sort rules screen ([rules file](../rules-file/README.md)); a save rebuilds the open draft's plan | Rules on or off, the file and the couriers; groups; errors with line and column; live counts on the open draft |
| `rules_check_text(text)` / `rules_save_text(text)` | *Edit file as text* | The first check that fails, with its line and column |
| `rule_new(name, copy_from)` / `rule_rename(rule, name)` / `rule_enable(rule, enabled)` / `rule_delete(rule)` | **+ New rule**, **Rename**, the rule's switch (the draft's plan stays as it is), **Delete** | — |
| `filter_to_tree(text)` / `tree_to_filter(tree)` | The boxes editor: the engine's parser and printer, so the window has no second parser | Tree, or an error with line and column / the text |
| `search_orders(filter, range, newest_first, news)` / `search_more(news)` | A new search on the dates `from`–`to`, both included (no range: every date), or its next page; the dates read one at a time on its own thread ([search](search.md#reading-the-dates)), each date's rows sent on `news` | Where it stands: the orders found so far, their batches, every date read or not, more to come or not |
| `search_cancel()` / `search_close()` | **Cancel** the running search or export / Search closed: its search dropped | — |
| `search_export(path, progress)` | **Export**: every order found, written into `path` date by date | — |
| `show_in_folder(path)` | `explorer.exe "<path>"`, the path the only argument; a path that is not there is refused, since Explorer would open its home page | — |
| `settings_get()` / `settings_set(data_dir)` | Settings ([settings](../ui/settings.md)) | — |
| `about()` | The app version, the build time, the PDFium version and the schema this copy writes of each stored file | — |
| `data_changes(day)` | The window's look for other copies' writes, each time it gets the focus ([Several copies](#several-copies)) | Whether the open date and the panel changed |

`explorer.exe /select,<path>` is not used: Explorer parses `/select,` itself and does not understand the
quotes Rust puts around an argument with a space, so it opens *Documents*. A bare path opens a folder as a
folder and a file in its default program, which is all the two buttons need.

## Program folder

There is no installer. The program is one folder, put anywhere the owner can write (e.g. `D:\Packing\`,
not `Program Files`) and started from a shortcut:

```
Packing\
  Packing.exe
  pdfium.dll
  packing-app.toml          data_dir = "packing-data"
  packing-data\             the data folder (the default)
    parser.toml             how labels are read
    config.toml             the accounts and the sort rules
```

- Copying the folder moves the program and, with a relative `data_dir`, all its data along.
- **New version**: replace `Packing.exe` and `pdfium.dll`; `packing-app.toml` and the data stay. A version
  that writes another major schema cannot read the older data, which waits for its migration; a newer minor
  reads as before ([D-APP-3](../decisions/app.md), [D-APP-34](../decisions/versions.md)).
- WebView2 keeps its browser cache under `%LOCALAPPDATA%\com.wthe22.olshop-packing\`; it holds no data of
  the app.
- The app is in English; every screen text is in one file (`app/src/texts.ts`).

## Start

1. **The data folder.** Read `packing-app.toml` beside the program. Missing, or its `data_dir`
   missing: the [Start](../ui/start.md) screen asks once and writes the file.
2. **Read-only.** When step 3 or 4 fails, the window names why and offers **Open in Read-only**, or **Choose
   another folder** when the folder is not there ([Start](../ui/start.md#a-data-folder-that-does-not-open), [D-APP-47](../decisions/app.md)). Read-only, the
   steps below write nothing: no `.lock`, no rules file.
3. **The data folder is there and can be written**: its `.lock` file opens ([data](../data/README.md#one-writer)).
   Only a choice of the data folder makes one, never the start.
   Another copy of the app using the folder is no stop.
4. **The rules.** Read `parser.toml` and `config.toml` of the data folder; a missing one is written from the
   bundled copy, and one of an older format is read as its new form in memory. A file that does not parse stops the app
   with its name, line and column; a filter error opens the Sort rules screen on that rule.
5. **A change that did not finish.** Each change left in `working\` is named, one at a time, with
   **View** ([Start](../ui/start.md#a-change-that-did-not-finish),
   [D-APP-56](../decisions/date-files.md)). Only while this copy can take the lock; nothing is written
   before the answer, and no date opens.
6. **Older dates.** The first line of every `day.toml` is read. Dates saved by 3.x or by an older schema of
   this copy's X, and a `parser.toml` or `config.toml` of 1.x, are named and asked about: **Migrate**, or
   **Open in Read-only** ([Start](../ui/start.md#older-dates), [D-APP-51](../decisions/versions.md)). Nothing is
   written before the answer, and no date opens.
7. **The accounts** of `config.toml` ([accounts](accounts.md#the-accounts-file)); none yet is no stop.
8. **Today's date**, opened as in `day_open`; every date's summary is read beside it.

## Several copies

Several copies of the app — on one PC, or on several PCs that share the data folder — may run at once
([D-APP-9](../decisions/app.md)).

- **A write** holds the data folder's lock ([data](../data/README.md#one-writer)) and waits while another
  copy holds it. It reads the date again first when its files changed since they were read, so every decision
  is taken from the files as they are on disk.
- **A save** whose orders another copy saved or reverted after the labels were read stops: *read the
  labels again*. Another copy's batch with other orders only moves this one to the next number.
- **Revert** and **Amend** name the batch the Day screen showed; one that is no longer the newest is refused. So
  is a **Revert** of a batch amended since it was shown, and the save of an amend whose batch was amended since
  its labels were read.
- **The window looks** each time it gets the focus (`data_changes`): the Day screen reads its date again when
  `day.toml` changed, or when it was opened while another copy wrote; the panel reads its list again when a
  date came or went or its `day.toml` changed, and each such date's summary is read again (only each
  `day.toml`'s last line, its seal, is read to tell).
- `parser.toml` and `config.toml` are in the data folder: every copy that uses the folder, on one PC or
  several, shares the accounts, the sort rules and what the app has learned of labels. Every write of
  them holds the data folder's lock and reads the file again first, so another copy's change to another
  account or rule is kept; two saves of the same rule: the last wins. `packing-app.toml` is beside each
  program: the theme is each copy's own.
