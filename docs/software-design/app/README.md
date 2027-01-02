# PC app

The PC app is a Windows program with windows and buttons: the owner adds the label downloads of every shop,
sees the label groups with their counts, adjusts them if needed, and saves one output PDF per group without a terminal. The screens are in [ui/](../ui/README.md); the reading and sorting rules
are in [labels/](../labels/README.md); the files are in [data/](../data/README.md); every step in order is
in [workflow/](../workflow/README.md).

## What the app decides

| Topic | Decision |
|---|---|
| How it is used | Windows program, buttons ([Screens](../ui/README.md)) |
| Whose labels | Accounts, each a shop owner's shops; an order's account is found from the shop on its label, and a batch may hold several accounts ([accounts](accounts.md)) |
| The truth | `day.toml`, `label-pages.csv`, `order-contents.csv` and `problems.toml` per date, for all accounts; every other file is an input or an output ([data](../data/README.md)) |
| Order data | All of it comes from the label and its packing slip ([D-APP-4](../decisions/app.md)) |
| Plain labels (no packing slip) | **Refused**: the batch stops and asks for the *Shipping label + Packing slip* download |
| Cleanup | A date's known PDFs deleted, its data kept; by hand, for a range; its output PDFs on their own after a number of days ([cleanup](archive.md)) |
| Sorting | A sort rule from `config.toml`, chosen per batch, applied as a proposal; the owner can skip, move or add a group for this batch before saving ([Sort](../ui/sort.md)) |
| Outputs | One PDF per label group, `{batch}-{code} {name} x{count}.pdf`, and no summary PDF: a summary is made from the records, saved on request ([groups](../labels/groups.md), [summary PDF](../labels/summary-pdf.md)) |
| Correctness | An independent verifier checks every output before it is committed ([verification](verification.md)) |
| Undo | **Revert** (undo the newest batch of a date) and **Amend** (redo it in place) |
| Printing again | Search, **Open**, **Print** in the viewer; a lost output is written again from the stored inputs ([search](search.md)) |

## Words used in this folder

| Word | Meaning |
|---|---|
| **Batch** | One round of the daily steps ([the packing workflow](../../business-process/01-packing-workflow.md)): arrange shipment, download the labels (one or more files of up to 200 pages), prepare them in the app. Numbered 1, 2, 3, … within a date, across accounts. One **Save** = one batch |
| **Draft** | A batch read but not saved yet. It lives only in the app's memory; closing the app forgets it and nothing is written |
| **Plan** | The label groups of a draft, in order, with their counts. Starts as the groups of the batch's sort rule |
| **Live batch** | A saved batch that has not been reverted |
| **Data folder** | The folder `packing-app.toml` names: one folder per date ([data](../data/README.md)) |
| Others | As in [Concepts](../requirements.md#concepts) |

## Files in this folder

- [architecture.md](architecture.md) — diagram, the crates and who may use whom, stack, threads, text runs
- [program.md](program.md) — commands between the window and Rust, the program folder, start
- [accounts.md](accounts.md) — accounts and their shops, an order's account, dates, data of older versions
- [duplicates.md](duplicates.md) — an order that appears more than once in a batch: copies, repeats, the choice
- [verification.md](verification.md) — the verifier: the page digest, its checks, the two severities
- [search.md](search.md) — reading the dates, search and a missing output written again
