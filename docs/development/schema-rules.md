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

Before the owner sees it:

- Draw the simplest one that does the jobs, and one really different one. Show the pick; name the other in a
  line.
- **Cases and outcomes:** one table, every case in the draft against its outcome, with the count on top
  ("31 cases, 5 outcomes, none new"). Two cases that end differently name the job that needs the
  difference.
- **What it adds:** files, fields, states (each value of a type counts), and choices and questions put to
  the owner, today against the draft, as numbers. Each thing added names the owner's words that ask for
  it.
- **Split by who writes it:** what came in (the inputs, the rules as used), what the owner did, what a read
  worked out. Reading the inputs again rewrites only the third and never moves what was printed.
- **Every field has a reader and a writer.** No field, file, hash or history the owner did not ask for,
  unless asked ([AGENTS.md](../../AGENTS.md)).
- **A fact has one home.** A copy kept for speed is called a copy, says what keeps it alike, and is
  rebuildable from its home.
- **What a screen shows or a search matches on is a field.** A value worked out by counting or summing other
  rows (an order's page in its group PDF, a position, a total) is listed with the rows read to get it; when
  that is far more than is shown, or a changed row order would make it wrong, it is stored.
- **A problem or a warning is its parts** (type, place, values), never a sentence.
- **One word per thing** in every file, screen and doc ([words](../README.md#words-used-everywhere)).
- **A draft never quietly goes against a decision in force** (`decisions/`): it names the decision and asks.
- **Who reads what, who writes what:** two tables, every screen and every change in them. The panel, a
  summary and Stats read one small file per date and never every date's orders; a tick writes one small
  file ([a slow PC](ui-rules.md#a-slow-pc-for-years)).
- **Every write can stop halfway:** one file is replaced last and decides old or new
  ([save](../software-design/data/save.md)), a read again included.
- **The migration says, field by field,** what it takes from the old files and what it works out again.
  Nothing the owner typed is worked out again.
- The `schema-reviewer` agent walks the draft with the owner's words, the counts and this file, not the
  builder's reasons. A fix that removes, or uses what is there, is applied. A fix that adds a field, a
  state, a file, a choice or a rule is never applied: it becomes a question for the owner, inside the
  five. A fresh one walks again: three walks at most, then the draft is shown with what the last walk
  still raised. The owner is never left to ask "any problems?", "is it
  slow?", "are the names alike?".

**The first screen is the owner's review.** A draft opens with one screen, about 40 lines, in plain words,
and the owner reads that first:

- **What changes for the owner:** three lines at most.
- **Outcomes:** the count ("34 cases, 5 outcomes, none new"), then only the cases that are new or changed,
  each with what happens.
- **What it adds:** files, fields, states and choices put to the owner, today against the draft, each with
  the owner's words that ask for it.
- **Against a decision in force:** one line each, or "none".
- **Questions:** at most five, each a short scenario with a recommendation; one that can wait until the
  build is listed apart, drawn on its default. A choice a decision in force already answers is no question:
  one line names the decision the draft follows.

Every number on it is counted from the draft, never guessed, and the reviewer checks each line of it
against what stands below. Below it is the reference, opened only when a line of the first screen looks
wrong: the filled-in files (a normal date and the worst real cases, with made-up values), the types, every
case, who reads and writes what, the migration. The owner's review takes 20 minutes.

## Review 3: the owner's corrections

Apply each one, then the same thing everywhere else in the draft, then have it walked again.

## Stop patching

When the owner sends the same part back twice, when a rule needs more than two sentences, or when every
screen drawn on it looks complicated, the shape is wrong: draw it again from the jobs. The same when a fix
adds a state, a stored answer or a rule to square two things with each other, when one walk's fixes make
the draft's rules and types a quarter longer (the examples and tables this file asks for do not count), or
when more than five questions are open.
