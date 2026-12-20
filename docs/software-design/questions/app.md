# Open questions: APP

Each question gives the problem, the options, and the **Default**: what the work does until the owner decides.
Answered questions are removed, and their answer goes into [decisions/](../decisions/README.md).

## Q-APP-34 — Where the picking list is kept

Each batch's picking list, by shop, is in `summary.toml`: 1,055 of its 4,011 lines on the busiest migrated
date. The owner's words (2026-12-20): "since data will be archived sooner or later, i figure that using csv
would be nice since it opens at excel. and yes it should have shop too", then "picking list will not be
touched for now. i think i need to think this through".

- `picking-list.csv` in the date folder: `batch_id, shop, name, variant, quantity, sku`, a row a name and
  variant (69 SKUs sit on more than one name or variant). It opens in Excel, archived too.
- No file: the app counts it when shown, from the contents in `summary.toml` and `order-contents.csv`; all
  314 stored lists of the migrated dates equal that count.
- In `summary.toml`, as today.

**Default:** in `summary.toml`, as today ([D-APP-72](../decisions/date-files.md)).

## Q-APP-30 — The name of the reminders file

The reminders of [D-APP-66](../decisions/reminders.md) are kept in a new file of the data folder, beside
`parser.toml` and `config.toml`. The owner's words (2026-12-17): "in a new file. name is to be decided".

- `reminders.toml`: says what it holds, as `config.toml` and `parser.toml` do.
- Another name of the owner's.

The owner's words (2026-12-18): "tbd".

**Default:** `reminders.toml`.
