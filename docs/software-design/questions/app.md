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

## Q-APP-32 — Undoing a logo answered wrongly

A logo question writes the logo's hash into `parser.toml` under the courier the owner pressed; the hash is
never typed and Parse rules shows it only as a hash. The owner's words (2026-12-18): "is it possible to set
parse rule logo, if the hash itself is not visible? how can i know whats the hash if its not provided?" Say
the owner pressed *J&T Express* for an Anteraja logo: every later Anteraja label is named J&T Express, and
the courier question says "The logos say J&T Express and Anteraja".

- In the courier question, each logo as a small picture with **Change**, which asks the logo question again
  and moves the hash in Parse rules. Nothing new is stored.
- Parse rules shows each logo's picture beside its hash. The pictures must be stored, a new file or field.

**Default:** **Change** in the courier question, nothing new stored.

## Q-APP-33 — Nine gaps in setting parse rules from the app

The owner's words (2026-12-18): "everything settings must be possible to fill in within the app itself, with
a sensible way, dont make it unintuitive." A walk of Parse rules and the read's questions found nine places
where a rule cannot be set from the app, or only blindly:

1. A courier added without a tracking ID has no button in the logo question: offer it there.
2. A masked logo (re-drawn per export) is asked about again every batch: keep its appearance hash too.
3. *Read after* (the tracking ID's caption) cannot be set from a question: a box for it in **Add form** and
   **Change form**.
4. A tracking-ID pattern is typed blind on Parse rules: an example-ID box that says whether it fits.
5. The keyword's hint names the wrong case: say it works only on labels with no logo.
6. A ship-by format or packing-list rule that never matches is never asked or warned about: a warning.
7. Moving a logo to another courier is refused with an error in file terms (built as Q-APP-32 decides).
8. **Edit** is greyed with no reason on empty parse rules, and *Not couriers* is hidden: say why, show it.
9. **Change form** does not name the label profile it changes: name it.

**Default:** none built until the owner says; then all nine, as written.
