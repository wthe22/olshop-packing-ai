# Schema rules

How to design or change stored data: a date's files, `config.toml`, `parser.toml`, `packing-app.toml`, and every
field in them. Binding for every such change. The owner wants a schema right within three reviews; a screen
can be fixed cheaply later, a schema cannot. Nothing is built before the owner's yes, and a choice that is the
owner's is asked at once ([AGENTS.md](../../AGENTS.md)).

A draft is one file in [`docs/reviews/`](../reviews/README.md) until the owner's yes. Then it is written into
[`software-design/data/`](../software-design/data/README.md) and `decisions/`, and built in an alpha with its
one migration ([D-APP-67](../software-design/decisions/versions.md)).

## Review 1: what it is for, before any field is drawn

One short message in chat, the best guess filled in; the owner only corrects.

- **Jobs:** what the owner does with this data, most often first, and what is slow or annoying today.
- **What is stored today**, field by field: kept, renamed or left out.
- **One or many:** every "one X has one Y" the design would build in, each with a real case of two (an order
  in two batches of a date, a courier with two label layouts, a page with two problems). Today's data is no
  proof: today's schema may be what stops a second one. A limit that is hard to undo is asked first, never
  put into a list of small open choices.
- **Wrong, then fixed:** which values a wrong `parser.toml`, a wrong rule or a typing slip can make wrong, and
  what must stay as it was once it left the screen: the batch and the group an order was printed in, a
  printed group PDF, the printed tick, *Sent*. A value the owner typed stays as the value in its row.
  Nothing stored with a saved date plays an answer again on a later read.
- **Outcomes:** the cases this data meets (none, two, half read, wrong then fixed, deleted) against the
  outcome each ends in, in the words of [outcomes.md](../software-design/workflow/outcomes.md)
  ([AGENTS.md](../../AGENTS.md), few outcomes). A case that needs a new one is asked first, with the
  count of how often it happens.
- **Counts:** how often each case and each hand-made choice really happens, counted in the owner's data
  (read-only, counts only, never a real ID or name). Chosen by hand in 1 of 20 rows is an exception, not a
  field on every row.

## Review 2: the whole schema

### The draft is for the owner to read, whole

The owner (2026-12-18): "i cant review the docs bcs its too long. only ai can review it. humans won't. i
want to review it but its way too long". A draft is written for the owner. It is never the proof that a
check was done, and never the builder's notes. It is at most 250 lines, its examples counted, a small
change far fewer, and the owner reads all of it in 20 minutes. It has five parts and no other:

1. **In short:** what changes for the owner, ten lines at most. Its last line names the really different
   schema that was not picked.
2. **Questions:** at most five, Q1, Q2 and so on, each a short scenario with a recommendation. One that can
   wait until the build is listed apart, drawn on its default. A choice a decision in force already answers
   is no question.
3. **The files:** each file once, filled in with made-up values: a normal date, and the worst real cases as
   more rows of the same example. A line of words only for a field whose name does not say what it holds; a
   field with a fixed set of values lists them in one line. No type definition beside an example. A file
   is shown as it is written, line for line: the length is kept by showing less (one batch, a few rows),
   never by pressing lines together.
4. **Cases:** one table per screen where the owner meets the case, never one mixed table. A row is a case
   that is new or changed: the case, today, in the draft, a few words each, the outcome in the words of
   [outcomes.md](../software-design/workflow/outcomes.md). The cases that stay as today are named in one
   line under their table.
5. **To remember:** each thing the draft adds that the owner must remember (a file, an outcome, a state, a
   choice) with the owner's words that ask for it, and each decision in force it goes against, told in
   words: what was decided, and what the draft does. One line each, or "none".

Plain short sentences in the owner's words, a few words in a table cell, the present state only: no earlier
drawing, no list of answers given, no finding of a walk. An answered question is drawn in and its line
deleted. What does not fit is cut, never moved: no second file, no appendix, no part "for the reviewer and
the builder". A draft that cannot be cut to its length holds too much, or its shape is wrong (Stop
patching).

**The builder's notes.** Who reads and writes what, the migration field by field, the counts and the full
types are worked out, kept in `tmp/` and given to the reviewer. They are no part of the draft and they
decide nothing: whatever the owner must remember, or could say no to, stands in the draft. After the
owner's yes they are written into `software-design/data/`, which adds nothing the draft did not show.

### Checked before the owner sees it

Each check below is done, and none gets a section in the draft. A check that fails ends as a fix, or as one
of the five questions.

- Draw the simplest one that does the jobs, and one really different one.
- **Cases and outcomes:** every case in the draft against its outcome, counted ("31 cases, 5 outcomes, none
  new"). Two cases that end differently name the job that needs the difference.
- **What it adds:** files, fields, states (each value of a type counts), and choices and questions put to
  the owner, counted today against the draft. Each thing added has the owner's words that ask for it, or
  it goes.
- **Split by who writes it:** what came in (the inputs, the rules as used), what the owner did, what a read
  worked out. Reading the inputs again rewrites only the third and never moves what was printed.
- **Every field has a reader and a writer.** No field, file, hash or history the owner did not ask for,
  unless asked ([AGENTS.md](../../AGENTS.md)).
- **A fact has one home.** A copy kept for speed is called a copy, says what keeps it alike, and is
  rebuildable from its home.
- **What a screen shows or a search matches on is a field.** A value worked out by counting or summing other
  rows (an order's page in its group PDF, a position, a total) needs the rows read to get it; when that is
  far more than is shown, or a changed row order would make it wrong, it is stored.
- **A problem or a warning is its parts** (type, place, values), never a sentence.
- **One word per thing** in every file, screen and doc ([words](../README.md#words-used-everywhere)).
- **A draft never quietly goes against a decision in force** (`decisions/`): it names the decision under
  *To remember*, or asks.
- **Who reads what, who writes what:** every screen and every change. The panel, a summary and Stats read
  one small file per date and never every date's orders; a tick writes one small file
  ([a slow PC](ui-rules.md#a-slow-pc-for-years)).
- **Every write can stop halfway:** one file is replaced last and decides old or new
  ([save](../software-design/data/save.md)), a read again included.
- **The migration, field by field:** what it takes from the old files and what it works out again. Nothing
  the owner typed is worked out again.
- The `schema-reviewer` agent walks the draft with the builder's notes, the owner's words, the counts and
  this file, not the builder's reasons. A fix that removes, or uses what is there, is applied. A fix that
  adds a field, a state, a file, a choice or a rule is never applied: it becomes a question for the owner,
  inside the five. A walk never makes the draft longer: a fix is worded in place of what it corrects. A
  fresh one walks again: three walks at most, then the draft is shown, and chat says in a line or two what
  the last walk still raised. The owner is never left to ask "any problems?", "is it slow?", "are the
  names alike?".

## Review 3: the owner's corrections

Apply each one, then the same thing everywhere else in the draft, then have it walked again. The draft
stays inside its length.

## Stop patching

When the owner sends the same part back twice, when a rule needs more than two sentences, or when every
screen drawn on it looks complicated, the shape is wrong: draw it again from the jobs. The same when a fix
adds a state, a stored answer or a rule to square two things with each other, when the draft does not fit
its 250 lines, or when more than five questions are open.
