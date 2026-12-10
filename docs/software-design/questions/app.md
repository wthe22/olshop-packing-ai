# Open questions: APP

Each question gives the problem, the options, and the **Default**: what the work does until the owner decides.
Answered questions are removed, and their answer goes into [decisions/](../decisions/README.md).

## Q-APP-28 — Check data: remove it, show it only when needed, or keep it

**In short.** **Check data** looks for orders missing their shop, area or weight while their label still
shows it. No date of the test data folder misses any, so today it finds nothing.

| Option | What the owner sees |
|---|---|
| **1. Remove it** (recommended) | No **Check data** on the Day screen. **Read labels again** stays on the yellow card shown when a date's file was changed outside Packing |
| 2. Only when needed | No button. A date with orders missing their shop or area shows one line: *5 orders are missing their shop or area.* **Read labels again** |
| 3. Keep it, clearer | The button reads **Find missing data**, with a hint: *Orders missing their shop, area or weight* |

**Default:** it stays as it is until the owner decides.

### Details

- **What it does.** It reads the date's saved label PDFs again without changing anything, and lists each
  order whose shop, area or weight is empty though its label shows it. **Read labels again** then fills
  them.
- **Why it was made.** Dates converted from Packing 0.7 could miss these
  ([D-APP-41](../decisions/date-files.md)).
- **What it finds now.** In the test data folder (32 dates) no order misses its shop or area. 365 orders
  have no weight because their labels print none; Check data leaves those out, as no label can fill them.
- **When it could still help.** A date converted from 0.7 still in the shop's data folder.

**What the answer changes:** the Day screen's button and its card (`DayScreen.svelte`,
`CheckDataCard.svelte`, the `check_date_data` command) and [day.md](../ui/day.md) › *Check data and Read
labels again*; with option 2, the Day screen also looks for empty cells when a date opens.
