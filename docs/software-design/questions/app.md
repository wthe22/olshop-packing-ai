# Open questions: APP

Each question gives the problem, the options, and the **Default**: what the work does until the owner decides.
Answered questions are removed, and their answer goes into [decisions/](../decisions/README.md).

## Q-APP-30 — The name of the reminders file

The reminders of [D-APP-66](../decisions/reminders.md) are kept in a new file of the data folder, beside
`parser.toml` and `config.toml`. The owner's words (2026-12-17): "in a new file. name is to be decided".

- `reminders.toml`: says what it holds, as `config.toml` and `parser.toml` do.
- Another name of the owner's.

The owner's words (2026-12-18): "tbd".

**Default:** `reminders.toml`.

## Q-APP-31 — A review of `day.toml`'s schema, in v0.11

`day.toml` keeps a batch's warnings and errors as their message only, and twice: in the batch, and again
under the input the message names (its input is found back by the same text). Reading the Order ID or the
pages out of a message is a parse of its text, which [code-rules](../../development/code-rules.md) forbids. The
left-out pages are kept in the batch, each run naming its input; the owner asked for them under each input.
The owner's words (2026-12-17): "warnings/errors should not be written like this. errors message like this
requires parsing to extract the data in error. this needs to be fixed. but since v0.10 is already beta, all
schema changes go to next version, v0.11. then for this release only ui changes"; on where each is kept:
"tbd on next version. i need a thorough review of day.toml schema".

- Each warning and error as data (its kind, its input, its pages, its Order ID), the message made from it
  when shown; kept once, in its batch or under its input.
- The left-out pages kept in the batch as now, or under each input, or both.
- Anything else the review finds, in the same migration ([one migration per change of stored data](../../../AGENTS.md)).

**Default:** `day.toml` stays 3.2 in every v0.10 build; the review opens v0.11.
