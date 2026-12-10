# Open questions: APP

Each question gives the problem, the options, and the **Default**: what the work does until the owner decides.
Answered questions are removed, and their answer goes into [decisions/](../decisions/README.md).

## Q-APP-28 — Check data: remove it, show it only when needed, or keep it

**Check data** finds orders saved with a blank shop, area or weight that the label still shows.
**Read labels again** then fills them in. On the owner's dates it finds nothing.

| Option | What the owner sees |
|---|---|
| **1. Remove it** (recommended) | No **Check data**. **Read labels again** stays on the yellow card for a file changed outside Packing |
| 2. Only when needed | No button; a date with blanks shows one line and **Read labels again** |
| 3. Keep it, renamed | **Find missing data** |

**Default:** it stays as it is until the owner decides.

### Details

- Made for dates converted from Packing 0.7 ([D-APP-41](../decisions/date-files.md)).
- It reads the date's label PDFs again and changes nothing until **Read labels again**.
- Test folder (32 dates): no shop or area blank; 365 blank weights, all on labels that print none.

**What the answer changes:** `DayScreen.svelte`, `CheckDataCard.svelte`, the `check_date_data` command
and [day.md](../ui/day.md) › *Check data and Read labels again*.
