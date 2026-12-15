# Open questions: APP

Each question gives the problem, the options, and the **Default**: what the work does until the owner decides.
Answered questions are removed, and their answer goes into [decisions/](../decisions/README.md).

## Q-APP-29 — One page the app cannot read must not stop the batch

**Problem.** A new courier (JNE, 2026-12-15) stopped the owner's work until the code changed. The owner's
words: "order processing is time critical and should not wait until fix to land. unknown courier should
just be let as unknown or let it be parsed as what the app is capable for now", and as a rule of thumb, "if
most page passes withuot errors, but one page couldnt be parsed, the program should handle this unknown
gracefully (by ignore or kept as unknown couriers or some other strategies)". alpha.10 and alpha.11 took
away two blocks (the shop question's **Skip**, no refusal of *No account* at save, **New courier**). These
still stop a whole read for one page:

| # | Today | Proposed |
|---|---|---|
| 1 | A page starts a new order only when its tracking ID fits a known courier or it has a header image: a text-only label of a new courier is taken as the page before's next page and stops the read (*Order mixed up*, *Page without a label*) | A page with its own Order ID and label fields (address, weight, ship-by) starts a new order, its courier unknown, with a warning |
| 2 | *No packing slip* stops the read for one label | A few labels without a slip: a warning; each is saved with no items and goes to the rest group. A file where most labels have none (downloaded without slips) still stops |
| 3 | *Packing list* stops the read | Left out on its own, with a warning: it is never a label |
| 4 | *No Order ID*, *Page without a label* and *Order mixed up* stop until the file is fixed | A few such pages are left out on their own, with a warning, and listed on the Day card's **Left out ▸** by file and page to print by hand from the input PDF. A file where most pages fail still stops |
| 5 | A mistake in a hand-edited `parser.toml` stops every read | The read uses the bundled `parser.toml`, a red line naming the mistake; the owner's own couriers are unknown and logo answers are not saved until it is fixed |

Kept as they are, as they protect the print: *Not a readable PDF*, two files with the same orders, every
order already saved, a file or the date changed meanwhile, the amend's reprint guard, a group PDF name the
owner typed, and **Save anyway** for the checker's errors.

The whole rule set, today and as proposed here, is in [What stops, what is left out, what is saved](../workflow/outcomes.md).

**Stored data.** 4 stores pages left out that have no Order ID: a new kind of left-out entry in
`day.toml`, which an older copy cannot open, so one migration.

**Options.** (a) 1 to 4 in one build with its migration, 5 later (recommended: Settings › Couriers now
writes `parser.toml`, so a hand edit is rare); (b) 1 to 5; (c) 4 as a stop with **Leave these pages out**
in place of leaving them out on its own; (d) another split.

**Default.** Nothing changes until the owner answers: the stops stay as they are.
