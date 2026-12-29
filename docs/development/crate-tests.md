# Crate tests

The test levels of the crates under `crates/`; all run with `cargo test --workspace` from the repository
root. The app's levels, the shared test code and the commands are in [testing.md](testing.md).

## Engine unit tests

Every reading and sorting rule on hand-made text runs

## Shared fixtures

`testdata/conditions.json` (parse, print, evaluate, error texts), `testdata/expected-labels.json`,
`testdata/expected-picks.json`. Expected: the results written there; cases that use CSV fields expect the
"needs the orders CSV" error

## Fixture writer

`crates/fixtures` writes `testdata/labels-slip.pdf`, `labels-plain.pdf` and their answer
`expected-labels.json`, and the repeat inputs `labels-repeat-1.pdf`, `labels-repeat-2.pdf` with
`expected-repeat.json`, from made-up orders ([cli.md](cli.md#packing-fixtures)). Expected: writing them again
gives the committed bytes

## PDF tests

`testdata/labels-slip.pdf` and `labels-plain.pdf`: read, copy. Their pages are drawn one character per text
object, as the downloads are; the last page of `labels-plain.pdf` in whole strings, the path of the
Shopee-style label. Expected: `expected-labels.json`, page counts, text found in the output

## Copies

`crates/engine/tests/engine/copies.rs` on hand-made pages: a label page starts a copy and a page without a label part
continues it; the same order twice is two copies; the four stops (a first page that continues nothing, a
continuation of another order, a label part without an Order ID, plain labels); the courier and its clue
(logo, shape, text, form, caption; disagreeing, conflicting or bare-number clues name nothing); the instant
label's caption (Gojek by `GKS`, else Instant) and its pickup code as its tracking ID; a split label's slip page continuing its label, and one
with another tracking ID not; the printed total per copy; the page fingerprint. `crates/pdf/tests/pdf/copies.rs`:
`labels-slip.pdf` read through PDFium into copies gives `expected-labels.json`

## Repeats

`crates/engine/tests/engine/repeats.rs` on hand-made copies: single copies kept as they are; `A A` a repeat with the
first kept; the four choices and the by-hand override across two inputs; a choice that cannot apply refused;
an order saved earlier losing every copy; the first difference named; groups as connected inputs numbered by
their lowest

## Plan

`crates/engine/tests/engine/sorting.rs`: the fixture's orders sorted by `testdata/categories.toml`'s groups written
as a v0.2 sort rule give `expected-picks.json` (groups, order contents in order, the rest); an empty group
gets no file and an owner's file name is kept; an order content leaves out the Seller SKU and keeps it beside;
the default file-name rule and the Windows name checks; a typed courier compared with the couriers' names and
a picked one with its code; every filter field read from an order, and from one without the value

`crates/engine/tests/engine/label_order.rs`: a label order's keys as the files write them, and what each error
says; the owner's example (total quantity, different items, product name) chained, each key ordering what
the ones before left tied; each field sorting by its own value, both ways; the legacy order the same as
its two fields, the order content as text (upper case first, a quantity as a number), a tie keeping its
reading position; a group's own order over the rule's and the legacy order; an order field splitting a
content into runs, an order with no value last in either direction, a courier by name; `config.toml` read with a rule's and a group's order, errors at
their place, and every rule's written, the read order as `[]`; a rule with no key in the legacy order until
Check data writes it in; a batch's rule snapshot keeping both orders as text, one saved with none printing
in the legacy order

## The v0.2 chain

`crates/pdf/tests/pdf/pipeline.rs`: the repeat fixture read through PDFium → copies → one copy per order (keep the
first) → plan → the batch as saved, against `expected-repeat.json`: the copies, the kept and the left-out with
the copy kept, the batch's orders, contents and findings, and a second save of the same files finding every
order saved; order 104, drawn in whole strings with its product name split at a font change, read whole.
`crates/engine/tests/engine/batch_record.rs`: the findings per order (an instant label not warned for its missing
tracking ID), an amend with a copy saved earlier, two orders differing only in Seller SKU sharing one content

## Verifier

`crates/verify/tests/verify.rs` with outputs made by `lopdf` from the repeat fixture: a right set has no
finding; a doubled, a missing, a left-out and a swapped page (a warning alone); a page in no copy or in two,
an order twice, a repeat kept nowhere, an input or a group PDF that is not the one named; an input read from
the working folder, and one changed or missing found; a batch number and
the other live batches checked; a missing new `day.toml`; a summary printing other counts; a shop two accounts
list; a page's digest the same however it is stored (recompressed, renumbered, a number spelled `1` or `1.0`,
an attribute from the page tree) and another for a page that draws more; a group PDF with its pages in printing
order passes, and one swapped, one short and one whose input changed are found; a group PDF and summary PDF
written again pass as at the save, and one missing a page, a summary printing no ledger and a file of a batch
that is not live are found. `crates/cli/tests/verify_outputs.rs` with outputs PDFium wrote: the v0.2 chain's
group PDF and summary PDF (a group file name with characters drawn in the CID font) pass, and a doubled,
missing, swapped and foreign page is found

## Command line

`crates/cli/tests/prepare.rs` runs the built binary on the repeat fixture: `prepare` saves a batch into the
date folder with its three files, inputs and outputs; a second `prepare` of the same files stops; `revert`
empties the date and a second `revert` says so; `prepare` again gives the same files and `amend` redoes the
batch; plain labels stop and write nothing; an order of a shop no account lists stops, naming the shops
(counts only with `--quiet-ids`), unless `--account` is given, which writes no settings; an unknown sort rule,
a broken rules file and an unknown command are refused. `crates/cli/src/dump.rs`: the fixture dumps as
`expected-labels.json`

## Batch steps

`crates/batch/tests/batch/` on the repeat fixture through PDFium: read → plan → save → verify → reopen gives
the batch in the date's files, its outputs and its inputs in the date folder; saved orders left out of a
second read until the batch is reverted, which frees the number, the orders and the input PDFs, copied out
first; an amend under the same number with the same copies kept and its ticks empty; a finding stops the save
until *Save anyway*; a missing output written again; a shop no account lists waiting for the shop prompt; an account's summary
checked, kept, and dropped by an amend or a revert; a draft saved after another copy's batch of other orders
under the next number, one whose orders another copy saved after it was read refused. `read_again.rs`: a
deleted and an Excel-saved `orders.csv` written back byte-identical; a group PDF that does not match stops it
and writes nothing; Check data names an emptied shop cell with both values and reading again fills it; a missing input stops it
with its name. `resume.rs`: a make-again stopped before its switch resumed from its `operation.toml`; one
whose check finds a page missing waits and is discarded.

## Rules file

`crates/engine/src/workflows/tests.rs`: the bundled `parser.toml` and `config.toml` load; accounts are read
and checked like the Shops page checks them; every check names its file, line and column (a filter error
on a multi-line filter's second line included); the design's example filters parse in the v0.2 grammar, a
clock time or a CSV field does not. `crates/engine/tests/engine/config_accounts.rs`: accounts written before the sort
rules with the rest of `config.toml` kept. `crates/engine/tests/engine/sort_rules_edit.rs`: a rule's groups written
in a new order with the owner's comments and an unchanged multi-line filter kept, a changed filter one literal
line, the same groups written again changing nothing; a rule added empty or as a copy, renamed and deleted,
the last rule kept; an edit that fails a check named with its line. `crates/engine/tests/engine/app_toml.rs`:
`app.toml` read and written with its unknown keys kept, a mistake named at its line, a newer X refused.
`crates/engine/tests/engine/config_older.rs`: a `config.toml` of 1.x in its 2.0 form, its Delete output PDFs number
taken out of it, on, off or wrong. `crates/engine/tests/engine/filter_tree.rs`: a
filter to boxes and back in the printer's form, nested boxes of one kind merged, a clock time, a CSV field and
an empty box refused

## Store

`crates/store/tests/store/` on a temporary data folder: a commit read back and the files of a small batch as
designed (`expected/`); an amend replacing a batch and a revert taking it away, its input numbers free again; a
change stopped at each step resumed and discarded, before the switch and after, a damaged `operation.toml` or
kept file found, and a discard run again; an `orders.csv` edited by hand named, and
written only once accepted; a missing `orders.csv` named and never accepted; a `day.toml` edited by hand or of
another date as damage, and an `orders.csv` row of a batch `day.toml` lacks; a copy that read the date before
another committed refused, found by the seal; a date written as files.md shows it opening as its files show
it; a missing or changed input found at open; the lock held by one handle at
a time; inputs stored once by content and named by batch and short hash; a date without files empty, making no
folder; the dates, and data of v0.1 and v0.4 named; archive; a date's orders as Search finds them and each
date's summary (`found.rs`): every live order found by each filter field, its pages and trace, an account's
orders of a date, the counts from `day.toml`, a damaged `day.toml` named,
a seal read from the file's end; reminders (`reminders.rs`): found by a save, by a change stopped before that
step and resumed, and on another date after a revert or an amend without the order; an order on two pages; a
copy left out not found; one saved outside a reminder's 7 days not found; two copies writing `app.toml` one after the other; one that cannot be written
leaving the batch saved

