# UI rules

How to build a screen, a dialog or a text of the PC app. Read it before a task that changes what the owner
sees, and go through the [checklist](#checklist) before the commit. What the screens are, their look and
how a question or a button is worded is the design: [software-design/ui/](../software-design/ui/README.md).

**What a screen is judged by:** whether it looks like the rest of the app, and what it costs the owner in
reading, presses and waiting. The owner is not a developer.

**How to read these rules:** each one came from a need at one screen; its D- number and the owner's words
say which. Where that need is not, build what fits the job and say so in the
[UI log](ui-log.md) ([AGENTS.md](../../AGENTS.md), Fit, not rules).

## Before building

- **Start from what the owner does there,** never from the file or the list behind it. Write it into the
  screen's design page first, in a few lines: what the owner comes to do, what is looked for first, the most
  it must hold, how two that look alike are told apart. A page that shows a file part by part is not a design
  (why Parse rules came back: [UI log](ui-log.md#parse-rules)).
- **Space is shared out, never given.** The parts of a screen fight for its room, in a window too. Rank them
  by how often the owner needs them: what is used every time gets room set aside for it; what is rare takes
  none until it is there (a line under its row, only on the rows that have it, a count that opens, never a
  column most rows leave empty). Weigh this for every part added (the owner's words: "ui space is precious.
  components fight for it. some must be prioritized, spaces reserved for it, some dont"; of a column of
  warnings: "warnings/errors rarely happens so this is a real waste of space").
- **Pick the model by what is shown,** then do what it does: the same part, in the same place, with the same
  word, so the screen looks like the rest of the app. Never a second way to do what another screen already
  does.

  | Shown | Model |
  |---|---|
  | A few different settings, each there once | Settings: the name at the left, its control at the right |
  | Many of one kind (couriers, shops, dates, items) | A table with column heads, as Cleanup, Check data and the Stats picks: what tells the rows apart is in the columns |
  | Orders and files of a batch | Day and Sort |
  | Counts by kind (warnings, totals) | The numbers under each other (`Count`), then the words |
- **What stands on a screen is no model by itself: whose is it?** A word, a part or a layout is the owner's
  when the [UI log](ui-log.md) has the owner's words for it (typed as the text, chosen, corrected to, told): it
  stays as it is, and what is built beside it follows it. Everything else is the agent's, also where the owner
  looked at it and said nothing (the owner's words: "sometimes, at the previous dev, the words / ui slops are
  missed. sometimes i didnt thought much of it. then it cause the next session to make reference to it and
  continue or cause a greater slop"). Before a new part or text is made like an old one, look whose the old one
  is: the agent's is weighed like new work, and where it is at fault both are put right and the owner is told.
  A word the owner uses while asking for something is the idea, not the text ("the word i passed is the main
  idea/reference, but that doesnt mean it must be literally it"): the agent picks the word by [Words](#words)
  and says which; it is the owner's as the text when given as the text (*just say "Pages to reprint"*). So that
  the reviewing does not go too far ("it might even change stuffs i explicitly told the agents to"): what the
  log marks as the owner's is never changed, only asked about; the rest changes only for a fault that can be
  named, never for another taste, shown before and after. Where the log does not say whose a thing is, it is the
  agent's, so each choice is logged with whose it was. It costs a part the owner is used to changing.
- **A control the screen already has, and that is good, is drawn the same way again.** A second pair of arrows is the same
  arrows, a second way to take something off is the same **×**: the title over each says what it goes through
  or removes, never another drawing (the owner's words, of *Previous* and *Next* as words under the page's **‹ ›**:
  "thats so weird. the top ui is an arrow, the bottom one is a text"; [UI log](ui-log.md#reprint), looks 13 and
  14: four looks in a day at one row). It costs two controls that look alike, so their places must tell them
  apart.
- **The owner's list in chat says what to show, not how it looks.** Lines typed with dashes are not a bulleted
  list on the screen (why the read's warnings came back: [UI log](ui-log.md#warnings-after-a-read)).
- **A layout the owner typed is drawn exactly.** Where the owner names the columns, what stands on each line
  and in what order, that is the drawing: nothing added, moved, renamed or spread apart. An idea of the
  agent's about it is a line beside the picture, never in it. It costs a fault of the layout showing in the
  picture, which is where the owner finds it (the owner's words, after six things were added to a typed
  layout: "make it exactly like the one i said before. no extra words"; [UI log](ui-log.md#reminders), look 10).
- **Words that can be drawn in two ways:** draw both and send both pictures, or ask in one line (the owner's
  words: "try to draw the ui first. i want to see"). The arrangement itself is not a question: build the
  best one and show it.
- **Few choices:** the hard rule in [AGENTS.md](../../AGENTS.md).
- **Nothing runs that the owner did not press.** A press does what its word says and stops: an answer, a
  name or a save starts no check, read or fix of anything else. What it put out of date says so on its row
  (*check again*) and waits for the owner's press (D-APP-63, the owner's words: "never happen again").
- **No dialog over a screen that is itself over another.** A row of such a screen is edited in place of its
  table (D-UI-42, the owner's words: "i dont like that its a dialog inside a bigger dialog").
- **A table is for reading and copying; editing is a mode.** Its rows open nothing, so text can be selected.
  **View** / **Edit** on top, at the right, switches to the form beside the list of them; **Save** and
  **Reset** (back as saved) keep the form open, **View** (or Esc) brings the table back, so there is no
  **Cancel** (D-UI-44, the owner's words: "its not possible to select and copy the text"). The viewed table
  has no button at all: adding, like any change, is in **Edit** (the owner's words: "why even add + button
  on view mode").
- Read the screen's design page and build every rule in it.
- A layout oddity found on the screen being changed is fixed in the same change.

## The shared parts

In `app/src/lib/`, so a part looks and works the same on every screen. A part that almost fits is changed
for every screen, never copied into one.

| For | Use |
|---|---|
| A screen that opens over the current one (Search, Shops, Settings) | `Overlay` |
| A dialog with the caller's content | `Dialog` |
| A question before an action that deletes or redoes | `confirm.svelte.ts` (`ask`, `choose`), drawn by `ConfirmDialog`; `warning: true` when something is deleted, thrown away or goes to another day |
| A file the owner waits for | `WorkingDialog` |
| A long run's line and bar | `ProgressLine` |
| A count in a card's row, numbers under each other | `Count` |
| A column head that sorts its table | `SortHead` |
| Orders as cards under one line of heads (Search's results, the reminders) | `OrderCards`; its **Open**, or *PDF deleted*, `OpenPrinted` |
| A line icon | `Icon` |
| Words in a line that open something: a date, a page | `button.link` in `app.css` |
| A group's code with its batch (`2-A`) in a line of text | `.group-code` in `app.css` |
| A menu that closes on Esc or a press outside | `dismiss.ts` |
| Esc in a form or a box, which leaves the page under it open | `escape.ts` |
| Months of dates folded and unfolded | `MonthFold`, with which are open in `folds.svelte.ts` |
| Column heads of a table, or over rows of boxes | `.column-heads` in `app.css`, on the `thead` or the head |
| A fold: its count, then what it counts, then ▸, ▾ while open | `FoldButton`, as a batch card's foot, Inputs, Check data's dates |
| A list of found items folded into one line that opens it, or a table, under it | `FoldedList`, as the dates before and the copies left out |
| The items of an order content: quantity, name, variation, SKU | `ItemLines` on the `item-line` columns in `app.css`; a table of order contents, `SummaryContents`; a group's contents opened under its row, `ContentRuns`, which is that table |
| A Seller SKU | the `sku` chip in `app.css` |
| A file name on one line, cut in the middle when it has no room | `CutName`; with its number in the file list, on a line about it, `FileTag` |
| A choice of a few fixed values (Light / Dark / System), or the tabs of a page | `Segmented`, as in `SettingsScreen`; `tabs` for a page's tabs, `small` in a card's head |
| A thing switched on or off | `Switch`, on top of its form, apart from what it does: *Enabled* or *Disabled* |
| A form in place of a table | `form-card` in `app.css`: `.head` and `.fields`, then `FormFoot` (**Delete**, *Unsaved changes*, **Reset**, **Save**), as `ProfileForm` |
| The list beside a form, to open another in one press | `PickList`: groups with a head and its **+**, the one open marked and kept in view, as Parse rules' Edit; a line may end in a count, as Reprint's pages |
| View or edit a table | `ViewEdit` at the right of the tabs, as `ParseRulesScreen` |
| Many of a kind grouped under another, to compare | one table, the group a bold row kept under the column heads, its members indented under it, as `ProfilesTable` |
| Content | a card: rounded, a shaded head, a thin rule between rows, as Settings' sections |
| Colours, sizes, radii | the tokens of `app.css`, never a value written in a component |

## Words

- **The right amount of words, not too few and not too many.** A label, head, button, menu entry, state or
  message is good when most people, most of the time, read it correctly, exactly, one way only and with ease.
  Understood is not enough: it should be intuitive, the meaning there at a glance (the owner's words, of a
  button named *Prefer*: "most people will know what it means. but most likely preference will get people to
  understanding it much faster"). How many words that takes differs from case to case, so it is a matter of
  judgement: no count of words or lines settles it, nor any other mechanical test, and it is not pushed to an
  extreme either way (the owner's words: "use the right amount of word, not too few, not too much ... every
  case is different"; "find the right balance. do not aggressively optimize or use flawed methods"). So no
  rule gives a number of words or lines for a text, here or in a rule made later (the owner's words: "i really
  dont like using numbers to limit words. it could cause agents to write very badly written words"). What to
  weigh:
  - **Does it say again what the screen already shows?** **Delete** beside *2 selected*, not *Delete 2* (the
    owner's words: "no need to say 22 items. just archive is enough").
  - **Would someone new get it wrong, or have to stop and work it out?** Then it needs more words, or a better
    one: *Open with default app* beside the app's own **Open**. If most people would get it at a glance, it
    is fine.
  - **Is the word well chosen?** The one people know from other programs: *Enabled*, not *Use*.
  - **Would someone tired read it?** A question, message or hint met in the middle of work says what to do and
    leaves out how the program works, which the user guide tells (the owner's words, of the question before
    **Amend**: "too long. people need to think what this is. if they are sleepy or tired they will just skip";
    "many ai text are like this. do user need to read that much? maybe yes, but users dont want to"). Before:
    *Its labels are read again with the sort rule main. After saving, throw away its printed labels and print
    its PDFs again.* After, the owner's own: *Editing the current batch will create new labels. The current labels
    will be lost. Continue?* What it costs is the detail; what would be lost always stays.
  - **Is it written like the owner's own texts?** An agent's first wording is usually bad (the owner's words: "use
    proper english. your wordings are still bad"; "learn from these words"). Start from these, for a question
    before something that changes or deletes data:

    | Before | The owner's text |
    |---|---|
    | **Revert** | *Input PDFs will be deleted from the data folder. Save a copy?* |
    | **Amend** | *Editing the current batch will create new labels. The current labels will be lost. Continue?* |
    | **Fix** | *PDF info will be updated. Output PDFs will stay the same. Note: This may also break existing info.* |
    | **Delete All PDFs** | *All PDFs will be deleted. Order data and summary will stay. If the data contains errors, it can no longer be fixed automatically. Continue?* |

    What they share: know the scenario first, and ask when it is not clear. Each sentence names a thing and what
    will happen to it (*Input PDFs will be deleted*), never *its*, *it* or *these* for a thing not named yet. The
    order is what changes, what stays, what is lost or at risk, then a short question. Whole sentences, common
    words, no fragments, no chores for the owner's hands (*throw away*).
  - **Can the reader do something about it?** A message of a problem says what happened, the reason
    in simple words (never only that it "can no longer be finished") and what to press; a state
    of the data nobody can act on is left out (*Data of this date may be incomplete or inconsistent*). The
    owner's words: "what can user do anyway? panic and call dev team? better not. just show proper way to solve
    this". How serious it is decides what it says: the user can solve it, what to press; a step to take
    with care (as if a supervisor had to agree), what will be lost; a technical fix (as if the dev team had to
    come), in red, that one is needed. The supervisor and the dev team are a way of thinking: no message names
    them (the owner's words: "you never know if user have supervisor or dev team"). What it costs: the risk itself is not
    told, so the way out must be on the same screen.
  - **Does the screen need explaining?** Then look first at whether the thing stands in the wrong place, then at
    its title: one that says what the thing is needs no line under it that says what to do with it (the owner's words,
    of *Delete what printed properly.* under Reprint's list: "a good title describes what it is then as long as the ui
    is intuitive, there is nothing to explain"). It costs a hint for someone new, so it holds where the next press is
    obvious.
- Every text the owner reads is in a texts module of `app/src/` (`texts.ts`, or its area's module such as
  `searchTexts.ts`); no screen text is written in a component. A new area's texts get their own module,
  joined in `texts.ts`.
- **A button, a tooltip and a question** are worded as [the screens' page](../software-design/ui/README.md#questions-waits-and-how-things-are-written)
  says: a button says what it does and never names its target, which the title and the place already say; a
  tooltip is a label too, and never says the file, the date, the page or the count under the pointer; the
  question says plainly what will happen. The owner's words: "do not mention name in tooltip. bad habits of ai. i
  have this rule and this mistake has happened for like a thousand times already". The need: more than a dozen tooltips
  named what they pointed at (*Printed 1-A Sepatu.pdf* on that row's tick), each written as the control's name
  for a screen reader and found by the tests under that name, and met in no picture
  ([UI log](ui-log.md#reprint), look 18). So the name for a screen reader (`aria-label`) may say which row and is
  never the tooltip, and a test finds a control inside its row. While writing, the sign is a text of a texts
  module that takes a value (a file, a date, a number) and is used on a control. It costs a control that does
  not say which row it is on when read away from it.
- **On and off is *Enabled* and *Disabled*,** the words every program uses; never *Use* (D-UI-42, the
  owner's words: "no one calls that option as use").
- **Input PDF and output PDF.** The PDFs the owner downloads and the app reads are *input PDFs*; the group
  PDFs the app writes are *output PDFs*. Never *label PDF*, in the app, the docs or the code's
  texts.
- **No trailing dots** on the app's own words: a button, a menu item, an option, a prompt, a state, a
  progress line (`Read file`, not `Read file…`). Progress reads `Reading labels: page 3 of 10`, `Writing
  file 2 of 3`. Data too long for its place (a file name, a product name) may be cut short with `…`, its
  whole text on hover: the dots say the text goes on.
- **The app's name is in no message.** *Changed outside the app*, never the name: it stands only where it is the
  name itself (the title, the logo, the summary PDF's foot). The need: the owner will rename the app, and "this
  message will trip if i ever rename it, which i will".
- **Plain.** The main thing first, as simple as it can be without losing what matters or
  becoming unclear; nothing that is not needed. A change is named by what it gives the owner (*The shop
  names of each input PDF are added*), not by how it is stored. A warning stays general (*Older versions may not be
  able to use them afterwards*); exact versions, file names and rules go behind **Details**, closed at
  first and short too.
- **No walls of text.** A question or progress card says what will happen and how much, never a table or
  list of every item it touches. Progress is a line and a bar (the owner's words: "NEVER SHOW A WALL OF TEXT
  OR MESSY TEXT").
- Daily screens (Day, the panel) show only what daily work needs. Upkeep (sizes, storage, cleanup) has a
  page of its own.
- No technical words: no table name, file format, hash or engine text in front of the owner unless the
  design asks for it.

## Sizes and looks

- The owner's screens (D-UI-45): 1920 × 1080 at 100 % on a 24–27 inch monitor, about **1920 × 1000** CSS px,
  first, mostly windowed; then 1920 × 1080 at 125 % (about 1536 × 800) and the small 1366 × 768 at 125 %
  (about 1093 × 580), where layouts break first. Both themes, light and dark.
- **A big screen spreads nothing apart.** A screen over the current one is a centred panel as wide as its
  content needs (`Overlay`'s `width`: `--panel-narrow` for rows of a setting and its button, `--panel-wide` for
  a table of many columns, `--panel-text` for reading), not the whole window, but for a picture that needs the
  height (`tall`, Reprint's page); the day's screens stand in a centred column (`--page-width`). A button stays
  by what it acts on, a column by its neighbours (the owner's words: "the move up, down, delete button becomes
  so far on the right"). A new screen picks one of these widths.
- **The largest part stands in the middle** of a screen of several columns: what is picked from at its left,
  what acts on it at its right, as Reprint's page (the owner's words: "the biggest item should occopy the middle
  space"; the controls there "looks so cramped").
- Keep actions in view (a sticky foot on a long screen; `.day-top` for the open date and the buttons over it), cap the reading width of a long input, show a
  state plainly (*On* / *Off*, *Unsaved changes*), grey out what cannot be done with the reason as its
  tooltip.
- Look at it in the running program before the commit: tests do not see a layout. `node tools/look.mjs <name>`
  takes the six pictures (the three sizes, light and dark) from the dev build, with no release build
  ([app.md](app.md#look-at-a-screen)). **Open with default app** opens the real PDF viewer; leave that click
  to the tests.

## Small parts

What the owner sends back is mostly a small part, not a whole screen. Check these in the picture, zoomed in:

- **What belongs together stands together.** A number is beside what it counts, a button near what it acts on.
  The eye never crosses an empty card to join the two.
- **A line that reads the same on every row** is taken out, or says what differs.
- **No word in front of a value that its head or its place already names:** *Fri 18 Dec 09:12* under *Label*,
  never *found …* or *saved …*; a date beside the notes, never *created …*. It costs a value read from its
  column alone (the owner's words: "no need to add Found text in front. its redundant and takes space"; five
  days later, of *saved* and *created*: "no extra words").
- **The parts of one thing stick together,** a space apart: a shop and its Order ID, a courier and its
  tracking number, a label's date, group and page. No columns inside a column. It costs the Order IDs
  starting at one edge down the rows (the owner's words: "dont make the spacing too far. its ugly. just make
  them stick together"; then "no extra spacing between shop name and order ID").
- **A tick, a radio or an icon and its words** stand on one middle line with at least 6 px between them. What
  belongs together is closer than what does not: 6 px in a pair, 8 in a group, 16 between groups. The lines
  stacked over or under a card stand `--gap` (8 px) apart and `--gap-group` (16 px) from the card, the bar
  and the foot.
- **A button that opens more under its row says so:** *Details* with its arrow, never the arrow alone (the
  owner's words, on Reminders: "just plain v button is not really clear").
- **Colour marks one thing.** Amber goes on the mark or the number, not on whole lines of text.
- **One thing scrolls.** No scrolling box inside a page that scrolls.
- **Left edges line up** down the whole card, and a head stands over its column's own edge.
- **A list of other things opened under a row is a table of its own.** A group's row and an order content's
  items have different columns, so the list is not forced onto the row's: it has its own heads and its own
  frame, the same table the thing has on its own page (Summary's), set in a small step (`--contents-indent`)
  from the row's code so it reads as a part of that row. The row's columns keep their own order. The row above
  stands in bold, and nothing but a head has the head's grey. (Sort and Day, looks 3 to 5.) A shaded box
  without an edge, no box at all and data set on the row's columns were each sent back on Reminders, where the
  frame and columns of its own were taken (the owner's words: "no box is ugly and hard to visually separate it
  from the other components"; "following parent's column boundary for data significantly different from the
  parent's data" is "ugly and great waste of space, simply disastrous"). It costs edges that do not line up
  with the row above, which is the point.
- Things of one kind have one size. Nothing is bigger or bolder than its neighbours unless it is what to see
  first.
- **Product names and order contents** are in the app's own type, never mono: mono is for codes only (a
  hash, a pattern, a file's text). The owner's words: "its ugly and inconsistent with other uis".
- **A daily screen shows no rule's working.** A group's filter or a parse pattern is read and changed on its
  rules screen; where the day's work is checked, the group's code and name stand alone (the owner: "mine is
  long. its ugly when displayed").
- **Comparing comes before editing.** Where the owner checks many of a kind, the table shows what tells them
  apart, so nothing needs opening to be compared; the form is a press away (the owner's words: "now its
  tiring to check each profile by pressing change").
- **Columns keep set shares.** A table whose text varies (patterns, chips) gives its columns set widths, so
  one long value never pushes the rest aside (the owner's words: "not evenly distributed").
- **Data that could be long is folded.** A list of found items (orders, pages, warnings) that could run long
  stands as one line, its count and ▸, closed at first; a press opens it (the owner's words: "for data that
  could be long, this feature is required"). Every fold reads the same: its count, then what it counts, then
  ▸ (*21 warnings ▸*, *3 copies left out ▸*), and ▸ turns to ▾ while it is open. A list of many things to
  compare opens as a table with column heads, one row a thing (an order, not an order on each date), and
  what can be counted plainly is counted on the fold line, not in a card head under it: the fold line is the
  table's only head. A rare list stands last, under everything used daily, with the screen's foot in view.
  One thing is worded one way on every screen, its files named the same way (by file name and pages). A
  count on a fold line never breaks inside; the line wraps between counts. A cell under a head reads with
  that head: *Label: Same*, never *Differs: Same label*.
- **A rare thing never gets a column:** [space is shared out](#before-building).

| The owner says | Change first |
|---|---|
| ugly, messy | The list above, fault by fault; then the arrangement itself, from another screen or another program |
| confusing | What it is for and the order it is in, then fewer things; never the sizes |
| weird beside the rest | The same part on another screen, and match it |
| too far, too big, too small | That one gap or size, and the same one everywhere on the screen |
| not what was expected | The owner's first words again, line by line, against the picture |

## Few looks

A screen is right within **two** of the owner's looks; four or more is a failure to learn from. A look is one
message, or a run of them, that asks for changes to a screen already shown.

1. Read what holds now, on top of the screen's entry in the [UI log](ui-log.md), before each round and again
   after a compaction, and the looks at the part being changed. What the owner said about this screen holds while its need is there: a word taken out stays
   out. What was dropped is drawn again only where its reason is gone (why Reminders came back: *found* in
   front of a date, taken out at look 2, was drawn again at looks 6 to 9, as *found* and then *saved*).
2. Take the pictures with **data the owner really sees**, sized from counts of the real data: the usual
   case and the hardest on record in production, and in development one case alone and all the cases
   together; the longest names, several alike, and none. Never a pile-up no read has (the owner's words, on
   one file in eight findings: "very unrealistic ... lean toward real view ill most likely see (both in dev
   or prod)"). `testdata/` is the easy case. A copy of real data stays in `tmp/`, and so do its pictures.
3. **A new or reworked screen or part** goes to the `ui-reviewer` agent before the owner sees it (where it is
   missing, a subagent on Opus, never a dearer model): the pictures, what the owner does there, the owner's own
   words, the counts of the real data, this page and the screen's whole entry in the UI log; never what was
   intended. Its fixes that take out, move or reword are made. Where it finds the whole arrangement at fault, the
   arrangement is drawn again, never patched, and an option it calls not a contender is left out or drawn again
   as another idea, never polished (the need: [Reminders](ui-log.md#reminders) came back about ten times for the
   whole of it, while each pass fixed small parts of every drawing). Text it would add follows [Words](#words): only
   where a new user would get it wrong (the owner's words: "reviewer often suggest adding text, verbose and
   ugly explanations. i dont like it"). A mark, a count, a column, a control or a state it would add is never
   drawn: it goes to the owner as it stands. Take the pictures again and look at the small parts
   zoomed in. One moved button needs no reviewer.
   **Every text of a new or changed screen** goes to the `text-reviewer` agent (where it is missing, a subagent
   on Sonnet), also in a round that changes only words: the `ui-reviewer` is for the layout. Every text is the
   old ones with the new, and what no picture shows with what it shows: tooltips, what a greyed control says,
   the line of an empty list, each error (the owner's words: "i want ALL texts to be reviewed"; a tooltip, "no
   one really reads it without randomly deciding to hover over it long enough"). The list is made from the
   screen's texts module, entry by entry, never from memory or from the picture. The reviewer gets what a user
   has: for a message the line of what the user just did, then the title, text and buttons as shown; for labels
   the picture; for a text no picture shows, what the pointer rests on or what the user just did, then the text
   with real values in it; this page and the screen's entry in the UI log; never the code or what was meant.
   Its model is what the log shows is the owner's ([Before building](#before-building)), given with the owner's
   words: everything else is under review, however old and however often seen (the need: at Reprint's look 12
   the list's old tooltips were given as accepted, and the reviewer copied their fault into the new ones). A
   text made from a word the owner used while asking (*mark as printed / unmark*) is the agent's and is
   reviewed, the request given beside it. It first says each text back: where that is wrong against what the app really does,
   or it cannot tell, or a reason the app knows is "not said", the text is unclear. Its fixes that take out, put
   a better-known word in or name the thing are made; a text the owner wrote or accepted is never changed on its
   word, only passed on to the owner. **What either reviewer leaves for the owner** goes into the message with
   the pictures, as it stands, never only into the UI log (the need: a reviewer said *Unmark* does not say what
   is unmarked; it was logged, and the owner found it a look later). **Under the pictures** stands a list of the
   new or changed texts that no picture shows, where and then the text: that is how the owner meets them before
   a build. The need: in 0.13 the agent found its own texts to read well six times and the
   owner sent them back ([UI log](ui-log.md#the-words-of-dialogs-and-messages)); the owner's words: "its better
   to have a dedicated text reviewer for text slops". It costs a longer brief, and those lines for the owner to
   read.
4. On the owner's words, fix what was named, then the same fault everywhere else on the screen, and compare
   with the pictures of before: nothing the owner could read or do is lost.
5. **The same part sent back twice:** stop adjusting it. First ask whether what lies under it is wrong (the
   data, the flow, what is grouped with what): looks that keep failing are often that. Then send pictures of
   different arrangements in one message, the best first, before any release build.
   **Every option shown to the owner is a real sample**, by this rule or because the owner asked for some: one
   the agent would put its name on and ship as it is if the owner picked it, as a designer in a company would.
   Three is hoped for, never a number to fill: an option that is ugly, or gives up what the owner asked for, is
   left out or drawn again as another idea, and two good ones, or one with a line on why no other holds, beat
   one good one and two fillers. The need: of three options drawn for [Reminders](ui-log.md#reminders) one was
   not slop (the owner's words: "so basically its not really a choice, just selecting which one is not a slop";
   "users wouldnt like it and sack the app instead"). The cost: fewer options at times.
6. Write each look and each choice into the [UI log](ui-log.md), in the commit that answers it, and put right what
   holds now on top of the entry.

## A slow PC, for years

The app runs for years on a 2nd-generation i3, about 3 to 4 times slower than the development PC at
drawing the window.

- No flow freezes the window. Work that can take seconds runs off the window's thread (a Tauri command
  without `async` runs on the main thread) and shows a progress line and **Cancel**.
- A long list is drawn in steps (Search draws 100 cards at a time).
- Memory does not grow with the data folder: no index of every date's orders. Work across dates walks the
  dates from disk, a page at a time; a total not known until the end is fine.
- Measure with a year of made-up dates, not only the test data, and time the window with DevTools CPU
  throttling at 4× as a stand-in for the i3.

## Formatting

The front end has no formatter: code is wrapped by hand at about 120 columns. Never run prettier over a
file (it rewraps whole files to 80 columns). The guards are `npm run check` and `npm test`.

## Checklist

- [ ] Drawn from what the owner does there, on the model that fits; used the shared parts; no value written
      outside `app.css`'s tokens.
- [ ] Every part ranked for its room: the often used has it set aside, the rare takes none until it is there.
- [ ] Every text in a texts module, its words weighed ([Words](#words)); no trailing dots; no wall of text; no
      button, menu entry or tooltip that names what it sits on.
- [ ] Every text of the screen read by the `text-reviewer`, those in no picture too, its say-back right; the
      new or changed ones no picture shows listed under the pictures; what a reviewer left for the owner said in
      chat.
- [ ] Looked at with hard data at 1536 × 800 and 1093 × 580, light and dark (`tools/look.mjs`), small parts
      zoomed in.
- [ ] What holds now read first in the screen's UI log entry; a layout the owner typed drawn exactly.
- [ ] A new or reworked part went to the reviewer before the owner, with that entry; no mark, column or
      state it would add is drawn; the look is in the UI log.
- [ ] Nothing that can take seconds holds the window; long work shows progress and **Cancel**.
