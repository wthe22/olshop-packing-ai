# The program's workflow

The whole program in order, from the start to a saved batch and what comes after it: what each step does,
the rule it follows and the algorithm behind it, and which claims it keeps. Read it top to bottom and check
each step against what the shop needs; a step that is wrong is a review item
([reviews/](../../reviews/README.md)). The words are in [Concepts](../requirements.md#concepts).

```
 1 Start ─► 2 Open a date ─► 3 Choose files ─► 4 Read pages ─► 5 Copies and orders ─► 6 Checks, accounts
                                                                                                   │
 ┌─────────────────────────────────────────────────────────────────────────────────────────────────┘
 ▼
 7 Already saved ─► 8 Repeats ─► 9 Plan ─► 10 Order contents ─► 11 Store inputs ─► 12 Write ─► 13 Verify
                                                                                                   │
 ┌─────────────────────────────────────────────────────────────────────────────────────────────────┘
 ▼
 14 Commit ─► 15 Move the rest in ─► 16 Printed · 17 Revert · 18 Amend · 19 Search, reprint · 20 A missing output · 21 Read labels again
```

| Steps | File | In → out |
|---|---|---|
| 1–2 | [01 Start and open](01-start-and-open.md) | Program folder → data folder, rules → an opened date |
| 3–6 | [02 Read](02-read.md) | Chosen files → pages → copies → orders, warnings, courier names |
| 7–10 | [03 Plan](03-plan.md) | Orders → one copy each → label groups → order contents and file names |
| 11–15 | [04 Save](04-save.md) | Plan → inputs stored, outputs and files written and verified, the commit |
| 16–21 | [05 After the save](05-after-save.md) | Print marks, revert, amend, search and reprint, a missing output, read labels again |
| 3–21 | [What stops, what is left out, what is saved](outcomes.md) | Every rule a batch meets in one list, today and as [Q-APP-29](../questions/app.md) proposes |

## What must always hold

| # | Always true |
|---|---|
| **I1** | Every page of an input belongs to exactly one copy, every copy to one order, and a copy's pages are consecutive in one input |
| **I2** | An order is written once per batch; a repeat or an order saved earlier with the same label is left out, never doubled; a later batch saves it again only with another label, on the owner's pick |
| **I3** | Every order of a batch is in exactly one label group, so in one group PDF |
| **I4** | The ledger adds up: every page of every input of a batch is written exactly once or left out on purpose — *pages read = written + left out* |
| **I5** | An output page is its source page unchanged, and an order's pages are written together in their order |
| **I6** | Batch numbers are consecutive within a date; a `PdfID` names one input, a `sha256` one `PdfID` |
| **I7** | A batch is saved whole or not at all: renaming the working `day.toml` over `day.toml` is the only switch, and the other files follow it |
| **I8** | The date's three files hold every saved fact once; nothing else decides |
| **I9** | An input is used only while its bytes have the SHA-256 `day.toml` names |
| **I10** | Each date's summary says what its `day.toml` says |
| **I11** | A reprint holds exactly the chosen orders' pages, unchanged, in their original printing order |
| **I12** | A summary PDF's printed counts are the files', of all its accounts or of the one it names |

## Verification matrix

Who makes each claim true, and the independent check that proves it. The verifier shares no code with the
writer ([verification](../app/verification.md)); the store's checks re-read what is on disk.

| # | Made true by | Proved by | When |
|---|---|---|---|
| I1 | Engine: copies (step 5) | Verifier V3: the ledger over every input page | Every save |
| I2 | Engine: guard and repeats (steps 7–8) | Verifier V4: order IDs unique in a batch, and in the date's live batches unless the labels differ | Every save |
| I3 | Engine: the plan (step 9) | Verifier V4 and V5: each order in one group, its pages in that group's PDF only | Every save |
| I4 | Engine and the PDF writer (steps 9, 12) | Verifier V3 and V5: ledger and page digests | Every save |
| I5 | PDF writer (step 12) | Verifier V5: page digest at every position | Save, reprint, a missing output, read labels again |
| I6 | Store: the batch takes the next number (step 14) | Store: the read of the three files at every open | Open, save |
| I7 | Store: switch and move (steps 14–15) | Store: a change that did not finish found by its working folder, resumed or discarded on the owner's answer | Every start |
| I8 | Store: the three files written whole in one commit (step 14) | Store: their SHA-256 against `day.toml` at open | Open |
| I9 | Store: inputs by content (step 11) | Store: SHA-256 at open; verifier V2 | Open, save, reprint, read labels again |
| I10 | Store: the summary taken after every commit (step 15) | Store: every summary read at every start; a changed seal read again | Open, focus |
| I11 | PDF writer (step 19) | Verifier V5 on the reprint | Every reprint |
| I12 | Summary writer (on request) | Verifier V6: the counts read back as text | A summary saved on request |

What no check can prove — a label missing from the download, a filter that says the wrong thing — is what
the owner checks on the Plan screen, and what the known-answer tests pin
([code rules](../../development/code-rules.md#tests)).

## How to check a step

Each step lists what it does, its **Stops and warnings**, the claims it **Keeps**, and under **Check** the
questions whose answer is the owner's: *is this what the shop needs?*
