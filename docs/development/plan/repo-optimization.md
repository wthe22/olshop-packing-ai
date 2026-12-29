# The whole repository made faster and simpler

The owner's words (2026-12-29): *"next version will be full repo optimizations. do full code review on the repo,
also check if there are any rules that cause dev problems."* The review was done that day on v0.12.0, by reading
all code of `crates/` and `app/`. Nothing was run or timed for it but the full check: **a speed claim below is a
reading, measured before and after its fix**, on the hard data of [UI rules](../ui-rules.md#a-slow-pc-for-years).

No item adds an outcome, a state, a stored field or a choice. The items marked **yes needed** wait for the
owner's answer. `S/M/L` is the effort. **✓** is a finding a second reader followed through the code. Paths: `cmd/` is
`app/src-tauri/src/commands/`, `lib/` is `app/src/lib/`. Each fault gets the test that fails before its fix.

## 1. Faults that can harm a day's work

| | What happens | Where | Fix | |
|---|---|---|---|---|
| 1.1 ✓ | After a page left out as *Names another order*, a later slip page still joins the order before, so the page of the other order is printed in its group and the check passes | `crates/engine/src/copies/mod.rs:232` | `(current, passing) = (None, Some(..))`, as the other two branches | S |
| 1.2 ✓ | The data folder is changed while a batch is prepared: the batch is saved into the new folder | `lib/shell.svelte.ts:262`, `cmd/start.rs:131` | `leaveBatch()` first; the draft cleared in `use_folder` | S |
| 1.3 ✓ | A date that cannot be opened leaves the date before it on the screen, its buttons live and sent for the new date | `lib/shell.svelte.ts:174, 366` | `overview` null on a new date; an answer for another date dropped | S |
| 1.4 ✓ | A date's first save, stopped just before the switch, can be neither resumed nor discarded | `crates/store/src/working/switch.rs:28, 104`, `unfinished.rs:158` | One put-back helper that passes over an empty `day.toml` and `*.tmp`; a first save in the stop-at-each-step tests | S |
| 1.5 ✓ | *Save anyway* or a Fix resumed after the switch loses its findings: `operation.toml` holds the texts without them | `unfinished.rs:228`, `crates/batch/src/carry.rs:143, 183` | A file that matches the change's staged `checksum.toml` is kept | S-M |
| 1.6 ✓ | An undo's copies of the input PDFs are neither synced nor compared before the originals go | `carry.rs:293` | Sync, then compare SHA-256, as `copy_in` | S |
| 1.7 | The working folder is not deleted in one step: a stop inside it shows a finished save as unfinished | `working/mod.rs:208` | Renamed to a name `parse_name` refuses, then deleted | S |
| 1.8 | `pages.csv` open in Excel: the date is left half written, and the message names the wrong file | `switch.rs:71`, `crates/store/src/files.rs:41` | Tested before the switch, ending in the message of a file in use; the target named | S-M |
| 1.9 | Marks, undo, make-again and migration drop what failed after the switch | `commit.rs:59`, `after.rs:75`, `restore.rs:95`, `migrate.rs:124` | Returned and shown as save does | S |
| 1.10 ✓ | An amend and an undo delete `{batch} Summary - *.pdf`, which `data/files.md` says they leave alone | `crates/batch/src/summaries.rs:175` | Both functions deleted, and their part of the test | S |
| 1.11 | The cause of a stopped save is replaced by the clean-up's own error | `carry.rs:95, 103, 109` | The first error returned | S |
| 1.12 ✓ | A long or full-width number in a slip's Qty column ends the program | `crates/engine/src/slip.rs:293` | `.ok()`, the run passed over | S |
| 1.13 | On a slip page with no end caption, the footer's text may join the last item | `slip.rs:268, 300` | The caption line left out as `free_words` does; the samples baseline before and after | S-M |
| 1.14 | The verifier does not compare a page's `output_page` with its place, nor name an input `day.toml` lacks | `crates/verify/src/date_files.rs:149, 184` | Compared, with the finding types there are | S |
| 1.15 | Rules files are renamed without a sync; `packing-app.toml` is written in place | `app/src-tauri/src/settings.rs:100, 352` | The store's `write_replacing` | S |

## 2. The window freezes, or a press does what it should not

One cause: a command without `async` runs on the window's thread and waits for a lock a read or a save holds to its
end. Built together, with one state for the batch being prepared (its files, read, draft, amend, save), which
now lies in the shell, `NewBatchScreen`, `PlanScreen` and `amending.ts`.

| | What happens | Where | Fix | |
|---|---|---|---|---|
| 2.1 ✓ | During a read: another date, Settings, Sort rules or a dropped PDF freezes the window, **Cancel** with it | `cmd/batch/read.rs:96` | What the read needs is copied, the lock let go before the pages are read; the read cancelled before the batch is left | M |
| 2.2 ✓ | During a save every press but **Save** still works: it freezes the window, or the batch is saved after a *Discard* | `cmd/batch/save.rs:16`, `lib/PlanScreen.svelte:106` | The save shown in `WorkingDialog`, which takes no press under it | S |
| 2.3 | About 45 commands do disk, hash or PDF work on the window's thread; opening a date hashes all its input PDFs | `cmd/day.rs:186`, `cmd/batch.rs:56`, `cmd/start.rs` | One `spawn_blocking` helper for all; answers that come late dropped, as `SummaryScreen` does | M |
| 2.4 ✓ | Closing **Check data** cancels a read under it; one cancel flag serves three jobs and is set late | `lib/CheckDataScreen.svelte:39`, `app/src-tauri/src/lib.rs:370` | A `Stops` for each job, as Search has | S |
| 2.5 ✓ | **New batch**, **Amend** and **Revert** stay on while an amend reads | `lib/DayScreen.svelte:128, 192, 195` | Off while it reads | S |
| 2.6 ✓ | **Edit file as text** in Sort rules loses typed text without a question | `lib/SortRulesScreen.svelte:52, 157, 358` | The text counted as unsaved; the Discard question there is | S |
| 2.7 ✓ | Settings: a number typed, then **Off**, can end as **On** | `lib/archiveAuto.svelte.ts:46` | An earlier answer dropped | S |
| 2.8 | A discarded draft comes back when the read after it is cancelled | `cmd/batch/read.rs:56` | Put back only when nothing was discarded | S |
| 2.9 | Small: a refused tick stays ticked; *Batch n saved* follows to another date; a PDF added twice; a draft kept after leaving during the check of the 7 dates; a late answer closing another Fix | `lib/PlanRow.svelte`, `lib/shell.svelte.ts:346`, `lib/NewBatchScreen.svelte`, `lib/FixDialog.svelte:199` | Each at its place | S |
| 2.10 | Stats: a date typed digit by digit reads at once and can swap the two dates; after **Cancel** the controls differ from the summary | `lib/RangeSummaryScreen.svelte:61`, `lib/rangeSummary.svelte.ts:97` | Taken on Enter or on leaving the box; restored from what was read | S |
| 2.11 | After an output of another date is opened, the Day screen misses another copy's changes | `cmd/changes.rs:42` | The window sends its date | S |
| 2.12 ✓ | The window's × loses unsaved rules and shops without a question (**yes needed**) | `app/src/routes/+page.svelte:38` | `mayClose()` asked there too, its question as it is | S |

## 3. Speed, what is waited for most first

| | Slow | Where | Fix | |
|---|---|---|---|---|
| 3.1 | Save: every group PDF opens and joins all input PDFs (15 groups of 600 pages: 9,000 page imports for 600) | `carry.rs:243`, `crates/batch/src/save.rs:176`, `crates/pdf/src/write.rs:48` | Only the group's sources; then one join for the whole save | S, M |
| 3.2 | Read: a page whose logo is not known by its bytes opens its file again | `crates/pdf/src/read.rs:106, 118` | One scratch document a file; no page of it visited twice | S |
| 3.3 | Read: the label part is built six times a page, all pages are cloned, the rules files loaded five times | `crates/engine/src/label/part.rs`, `crates/batch/src/draft.rs:239, 359`, `cmd/batch/read.rs:82` | Built once and passed on; loaded once a command | M |
| 3.4 | Summary PDFs write the page again after each object and each measured word | `crates/pdf/src/page/emit.rs:98`, `measure.rs:61`, `sku.rs:17` | `Manual`, one `regenerate_content()` a page; the SKU width measured once | S |
| 3.5 | Reprint: the whole group PDF digested and joined for one page; each page picture checks the whole date | `crates/verify/src/lib.rs:249`, `cmd/day.rs:149` | The asked pages only; the path built from the date | S |
| 3.6 ✓ | Search shows no card until the first page of results is whole, against `ui/search.md`; it can stop loading more | `lib/SearchScreen.svelte:140, 178` | Cards as they come; the watcher made again after a run | S |
| 3.7 | Sort rules checks the whole batch at each letter | `lib/SortRulesScreen.svelte:139`, `cmd/rules.rs:308` | After a pause in typing, the newest answer only | M |
| 3.8 | Cleanup reads and sizes everything twice or more; each window focus then opens every date's `day.toml` | `cmd/archive.rs:224`, `app/src-tauri/src/summaries.rs:86` | One pass; the lock let go while reading | S-M |
| 3.9 | A **Printed** tick runs the whole save protocol for one small file (**yes needed**: [save](../../software-design/data/save.md), D-APP-56) | `crates/batch/src/after.rs:18` | The same checks, then `day.toml` replaced once | M |
| 3.10 | Long folded tables drawn whole; large answers held as deep state | `lib/LeftOutTable.svelte`, `lib/FindingTable.svelte`, `lib/rangeSummary.svelte.ts:41` | `Steps`; `$state.raw` where the value is only replaced | S |
| 3.11 | The verifier digests one file after another | `crates/verify/src/files.rs:79` | Two threads, only if 3.1 leaves it the slowest part | M |

## 4. Dead code, copies, tests

- **Dead:** the old rules language (`parse_condition`, `evaluate`, `fields_used`, `Order`, `Line`) and its tests, moved to the
  live filter first (M); `check_condition` and `checkCondition`; `BatchNumber`, `PdfNumber`, `ORDER_CONTENTS_SCHEMA`;
  `SaveRequest.app`; `write_summary`; `testkit::temp_dir`; `legacyOrder`, `leftAsRepeats`, most of `planFlow.ts`; the view
  fields `total_orders`, `saved_today`, `from_rule`, `pdfium_ready` (its `ensure_worker()` stays).
- **Copies:** the form foot, the segmented choice, the Esc handler, the column heads, the month fold (front end); "open the
  draft's day and build the read" six times, `spawn_blocking` thirty times (commands); the directory lister, the file in use
  (store); operator names, the spaces taken out (engine).
- **Tests:** those that pin wording or CSS classes, against [code-rules.md](../code-rules.md); 21 test programs of the
  engine made one; fixtures of the front end typed and in one file (two fields in them exist nowhere); three fixed temp
  folder names (`working/progress.rs`); PDF tests that pass unrun when `pdfium.dll` is missing.
- **Wrong names:** `facts.rs`; an error position parsed back out of its text (`config_file.rs:317`); comments that name
  things that are gone.
- **Leave alone:** the save protocol and its stop-at-each-step tests, the independent verifier, the one PDFium thread, dates
  walked from disk, texts in their own modules.

## 5. The build and the check

Measured on 2026-12-29: the full check's Rust part 417 s, of it 121 s one test program (the app's), whose PDF tests wait for
one lock. `target/debug` is over 40 GB, and D: was at 2 GB free.

| | Now | Change | |
|---|---|---|---|
| 5.1 ✓ | The full check runs all 495 Rust tests twice: `cargo test`, then `cargo llvm-cov` | Once, in the coverage run (there are no doc tests) | S |
| 5.2 ✓ | The app is also built as two libraries for phones, one of 1.8 GB | `crate-type = ["rlib"]` | S |
| 5.3 | Full debug data in every test program; the PDF and hash libraries unoptimized in tests | `debug = "line-tables-only"`, `opt-level` for dependencies in the dev profile | S |
| 5.4 | `image` with every format | `png` alone | S |
| 5.5 | A change in any crate's test builds the app again | `build.rs` watches `src` | S |
| 5.6 | The parts of the check run one after another | Side by side: Rust, front end, coverage, each with its own temp folder | S |

## 6. Rules that slow the work (**yes needed**)

| | The rule | What it costs | Change |
|---|---|---|---|
| 6.1 | Every build gets the full check, a version, a changelog entry and a handoff | 28 builds in 11 days, 9 on one day; a version bump compiles every crate again | An alpha: the check of what changed. A beta and a release: the full check |
| 6.2 | A crate's coverage may not fall by 0.1 point | Deleting tested dead code (4) fails the gate | Also passes when no more lines are untested than before; the floor recorded at each release (now 2026-12-02: front end 61 %, today 87 %) |
| 6.3 | One rule in up to seven places: the owner's global file, `AGENTS.md`, the guides, the agent's notes | About 11,000 words read before any code, 15,000 before a screen; a changed rule is changed in one of them | Each rule in one place of the repository, the others a link |
| 6.4 | `testing.md` and `crate-tests.md` describe each test, `coverage.md` repeats the numbers | Out of date: `orders.csv`, the journal, **Read labels again** | How to test and run stays; the lists of tests and the tables go |
| 6.5 | A screen's whole UI log entry is read before each round (Reminders: 4,300 words) | Read again after each compaction, mostly drawings that were dropped | On top of each entry what holds now, in a few lines; the looks under it |
| 6.6 | At most five parameters | Unnamed tuples in ten places, harder to read than six names | Kept, and a tuple is no way round it: a small struct |
| 6.7 | Two design pages show the full version in their drawings | Changed at each build | `v0.12` there, as `panel.md` has it |

The 500- and 800-line ceilings stay: they bend one file, `shell.svelte.ts`, which part 2 takes apart.
