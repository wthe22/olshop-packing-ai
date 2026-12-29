# The whole repository made faster and simpler

The owner's words (2026-12-29): *"next version will be full repo optimizations. do full code review on the repo,
also check if there are any rules that cause dev problems."* The review was done that day on v0.12.0, by reading
all code of `crates/` and `app/`. Nothing was run or timed for it but the full check: **a speed claim below is a
reading, measured before and after its fix**, on the hard data of [UI rules](../ui-rules.md#a-slow-pc-for-years).

The owner's answer the same day: *"all goes to v0.13. yes, alphas should not be slow. ofcourse. who keeps trash
around"*: every part goes into v0.13, with no v0.12.1; dead code, copies and outdated texts go. The build, the check
and their rules are done, and so are the faults that could harm a day's work. No item adds an outcome, a state, a stored field or a choice. The items marked **yes
needed** wait for a yes of their own. `S/M/L` is the effort. **✓** is a finding a second reader followed through the code. Paths: `cmd/` is
`app/src-tauri/src/commands/`, `lib/` is `app/src/lib/`. Each fault gets the test that fails before its fix.

## 2. The window freezes, or a press does what it should not

| | What happens | Where | Fix | |
|---|---|---|---|---|
| 2.6 ✓ | **Edit file as text** in Sort rules loses typed text without a question | `lib/SortRulesScreen.svelte:52, 157, 358` | The text counted as unsaved; the Discard question there is | S |
| 2.7 ✓ | Settings: a number typed, then **Off**, can end as **On** | `lib/archiveAuto.svelte.ts:46` | An earlier answer dropped | S |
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

## 6. Rules that slow the work

| | The rule | What it costs | Change |
|---|---|---|---|
| 6.3 | One rule in up to seven places: the owner's global file, `AGENTS.md`, the guides, the agent's notes | About 11,000 words read before any code, 15,000 before a screen; a changed rule is changed in one of them | Each rule in one place of the repository, the others a link |
| 6.4 | `testing.md` and `crate-tests.md` describe each test, `coverage.md` repeats the numbers | Out of date: `orders.csv`, the journal, **Read labels again** | How to test and run stays; the lists of tests and the tables go |
| 6.5 | A screen's whole UI log entry is read before each round (Reminders: 4,300 words) | Read again after each compaction, mostly drawings that were dropped | On top of each entry what holds now, in a few lines; the looks under it |
| 6.6 | At most five parameters | Unnamed tuples in ten places, harder to read than six names | Kept, and a tuple is no way round it: a small struct |
| 6.7 | Two design pages show the full version in their drawings | Changed at each build | `v0.12` there, as `panel.md` has it |

The 500- and 800-line ceilings stay: they bend one file, `shell.svelte.ts`, which part 2 takes apart.
