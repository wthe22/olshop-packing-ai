# UI log

How many of the owner's looks each screen took, why, and what was tried. It is read so that the next screen
takes fewer ([UI rules](ui-rules.md#few-looks)), so it keeps history, unlike the other docs. What a screen is
now is in [software-design/ui/](../software-design/ui/README.md).
Each long entry starts with what holds now: read that part before a round, and the looks under it only for the part
being changed again.

**A look** is one message of the owner's, or a run of them, that asks for changes to a screen already shown. Two
or fewer is the goal; four or more is a failure. A look at a mock-up, a draft or a proposal counts and is
logged the same way, with the owner's words: the owner deletes sessions, so this log is the only record of
a review. **Why a look was needed:**

| Cause | Means |
|---|---|
| looks | Ugly, crowded, out of proportion, not lined up |
| job | Order, grouping, what is shown or what a press does: not thought through before building |
| hard data | Fine with easy data, broken with long words or many rows |
| lost | Something that could be read or done before was gone |
| words | A label or message against the words rules, or the owner's words read wrongly |
| wish | Something new the owner thought of on seeing it. Not a fault |

| Screen | Version | Looks | Main cause | State |
|---|---|---|---|---|
| [The words of dialogs and messages](#the-words-of-dialogs-and-messages) | 0.13 | 13 | words, job, flow | Look 1: every text weighed again, in alpha.3; look 2: the long ones cut short, in alpha.4; look 3, 2026-12-29: whole sentences, four in the owner's words; look 4, 2026-12-30: the rest in the owner's words, in alpha.5; look 5: the card of an interrupted save, in alpha.7; look 6: the date's data may be incomplete, in alpha.8; looks 7 and 8: what to do in each state, **Resolve Error**, in alpha.9; look 9: **Open in Read-only** beside PDF errors, in alpha.10; look 10: **View** and *Try again?*, look 11: **View Batch**, look 12: no line about the state of the data, look 13: the reason in the box on Check data, all for alpha.11; waits for the owner's look |
| [The save, and changes not saved](#the-save-and-changes-not-saved) | 0.13 | 0 | | Built 2026-12-29 with the optimizations; waits for the owner's look |
| [Title bar](#title-bar) | 0.12 | 2 | looks | Look 1, 2026-12-28: too crowded; four screens under **More**; look 2: accepted, built in beta.1 |
| [Changelog](#changelog) | 0.12 | 2 | words, looks | Look 1, 2026-12-25: too verbose; headlines alone, in alpha.8; look 2, 2026-12-28: each page over its changes, the owner's layout, in beta.1; waits for the owner's look |
| [Labels in place of orders](#labels-in-place-of-orders) | 0.13 | 4 | words | Drawn 2027-01-01 from the owner's design; look 2, the same day: accepted for every screen but Summary, Day summary and Stats, and built; look 3: both counts on Inputs and on each batch's head; look 4: *combined* in place of the label count, built, not in a build yet; waits for the owner's look |
| [A past date, read only](#a-past-date-read-only) | 0.12 | 2 | looks, words | Drawn 2026-12-24 at *"try to design the drawing first"*; look 1, 2026-12-25: the switch at the bottom; look 2: its words, and at the end of the page; built in alpha.6; waits for the owner's try of it |
| [Reprint](#reprint) | 0.12 | 20 | job, hard data, looks | **Failure (20 looks).** Looks 12 to 20, 2026-12-31: the list gone through page by page, **Mark as done**, the tooltips, the texts no picture showed, the keys ← and →, the arrows to the first and the last page; for alpha.12, not built. Before: Look 1: the pages of each PDF in its list, in alpha.2; look 2: the page shown as large as the window allows, in alpha.3; look 3: *today* in its title, in alpha.4; looks 4 to 6: the printed mark, the chips, in alpha.9; look 7, 2026-12-28: each name of the list on one line, *"so far it looks good"*; look 8, the same day: a printer for a PDF sent and not ticked, a clearer dash; look 9, the same day: a thin grey clock in the printer's place; look 10, the same day: *"it still feels off"*, six signs side by side: the owner picked the word *Sent*, and heads that start with a capital; look 11, the same day: accepted, built in beta.2 |
| [Every screen's texts](#every-screens-texts) | 0.13 | 1 | words | Every screen, 2026-12-31: every text read by the text-reviewer, the changes read by a fresh one; built in alpha.12; look 1, the same day: three answers and three faults, for alpha.13, not built; the other questions of the list wait |
| [The workflow checked for traps](#the-workflow-checked-for-traps) | 0.12 | 0 | | Eight faults fixed in alpha.5, 2026-12-24; waits for the owner's try of it |
| [A past day, told from today](#a-past-day-told-from-today) | 0.12 | 3 | wish, hard data | Seven ideas drawn 2026-12-24 at the owner's word, one chosen, drawn again and built in alpha.5; look 3, 2026-12-28: the sidebar's *today* cut off, fixed in beta.1 |
| [Day, New batch and Sort, small changes](#day-new-batch-and-sort-small-changes) | 0.12 | 2 | job, looks, words | Built in alpha.4, 2026-12-24, from the owner's words; waits for the owner's look |
| [Day, the pages of each PDF](#day-the-pages-of-each-pdf) | 0.11 | 2 | looks | Drawn on the dev build 2026-12-23; *"yes"*, built in beta.3; taken off the Day screen 2026-12-24, the pages stand on Reprint |
| [The shop typed, and Accounts as View / Edit](#the-shop-typed-and-accounts-as-view--edit) | 0.11 | 1 | | Drawn on the dev build 2026-12-22 at *"let me see how you design a"*; *"sure"*, built in beta.2 |
| [Reminders](#reminders) | 0.12 | 17 | looks, job, wish | **Failure (17 looks).** Built in 0.11 as a list in two rows; reworked on drawings from look 6: one table of three lines a row, the owner's layout, an opened order's items in a framed table of their own; built in alpha.9, 2026-12-28; waits for the owner's look |
| [Item name separators](#item-name-separators) | 0.11 | 3 | job | On the page **Shops** (was Accounts), a tab each for *Accounts* and *Item names*: accepted 2026-12-21, in alpha.14 |
| [Parse rules set in full](#parse-rules-set-in-full) | 0.11 | 0 | | Built 2026-12-18 in alpha.3 from the owner's "q4 yes"; the logo pictures drawn twice and chosen, their schema in review; waits for the owner's look |
| [Search and Day without reprints](#search-and-day-without-reprints) | 0.11 | 0 | | Reprints taken out 2026-12-18 at the owner's word; waits for the owner's look |
| [The logo question](#the-logo-question) | 0.11 | 0 | | Reworked 2026-12-18 after a walk from empty parse rules; the logo boxed and both logos' couriers named in alpha.2; waits for the owner's look |
| [The Sort screen, simplified](#the-sort-screen-simplified) | 0.11 | 5 | looks | **Failure (5 looks).** Look 4: a group's contents a table of its own, chosen of three; look 5: its indent, the second of five sizes chosen on pictures; built in alpha.13, 2026-12-21; waits for the owner's look |
| [New batch, the PDF preview](#new-batch-the-pdf-preview) | 0.11 | 1 | wish | Look 1: **Open** on each file and the findings' pages open the file in the app's viewer, built in alpha.8, 2026-12-21; waits for the owner's look |
| [Stats, the shares](#stats-the-shares) | 0.11 | 2 | wish, looks | Look 2: the units at the right end as the orders, 2026-12-21, accepted on pictures; in beta.1 |
| [The read's problems and warnings](#the-reads-problems-and-warnings) | 0.11 | 6 | job, lost, hard data | **Failure (6 looks).** Looks 2 to 5 on mock-ups; built in alpha.6; look 6: one warning line a kind, × takes the file out of the batch, solved marks plainer, in alpha.7, 2026-12-21; waits for the owner's look |
| [Flow diagrams](#flow-diagrams) | 0.10 | 0 | | New 2026-12-18, a page beside the docs; waits for the owner's look |
| [Parse rules](#parse-rules) | 0.10 | 6 | looks, job, words | **Failure (6 looks).** The courier's ID shown and set, New courier alone, in beta.3; waits for the owner's look |
| [Try disabled](#try-disabled) | 0.10 | 0 | | New in beta.2; waits for the owner's look |
| [Summary inputs](#summary-inputs) | 0.10 | 3 | job | New in beta.2; Written and why out (look 1), findings folded behind their count (look 2), the count under the name, no column (look 3); waits for the owner's look |
| [The dates before](#the-dates-before) | 0.11 | 3 | job, hard data | Look 3: each found order's file and pages, and the batch waits for **Continue** when any is found, built in alpha.9, 2026-12-21; waits for the owner's look |
| [Sort rules](#sort-rules) | 0.10 | 9 | looks, words, wish, job | Big screen: a panel as wide as its content in alpha.19; waits for the owner's look. The rework of what a filter says about an order's items: three ways proposed in chat 2026-12-31; looks 1 to 3 on the proposal, the same day: the text written with `.contains()` and `and`, an item's fields inside `items.all` or `items.any`, `sort_rule_syntax`; look 4: for v0.14, the screen reworked with it; the draft written, its questions answered (D-RULES-12); looks 5 and 6: `!=` on a text, the three names; look 9, 2027-01-02: built in v0.13, alpha.14, the boxes drawn again; waits for the owner's look at the pictures |
| [Every screen on a big screen](#every-screen-on-a-big-screen) | 0.10 | 2 | looks | Look 2, 2026-12-25: equal margins and control heights, in alpha.8; waits for the owner's look |
| [Check data](#check-data) | 0.10 | 1 | job, words | Changed in alpha.17, waits for the owner's look |
| [Warnings after a read](#warnings-after-a-read) | 0.10 | 1 | looks, job | Replaced in 0.11 by [the read's problems and warnings](#the-reads-problems-and-warnings) |
| [Repeated orders](#repeated-orders) | 0.10 | 1 | job | Reworked, nothing said since |
| [Summary, the picks](#summary-the-picks) | 0.9 | 5 | looks | Accepted |
| [PDF viewer](#pdf-viewer) | 0.9 | 2 | looks, words | Accepted |

The 0.9 entries are counted from the commits and [the decisions](../software-design/decisions/ui-screens.md): the
messages themselves are gone, so a look may be missing.

## The words of dialogs and messages

**Look 1** (2026-12-29, words), the owner's words: *"dialogs or messages, check the wordings again. are they easy to
understand? is it necessary? does it provide not too few, not too much info, just right?"*. Every text of the app and
every refusal of the back end was read. All changes are the agent's; no new outcome, state or choice.

- **One name per thing.** *Undo batch 2?* and *Redo batch 2?* are *Revert* and *Amend*, as their buttons; an ID's *Form*
  is a *Pattern*, as on Parse rules; the *slip* is the *packing list*; *the app* and *the program* are *Packing*.
- **Easier.** The check before saving: *The output PDFs did not pass the check*, *Nothing is saved yet.*, **Save
  anyway**, **Cancel** (was *The verifier found the outputs differ from the record.* and **Cancel — nothing is
  saved**). Settings: *Unknown settings* (was *Kept, not read*).
- **Not too much.** The question on copies that differ lost what its choices already say. **Revert** says what is
  removed first, then what **Save** and **Discard** do; the two buttons are the owner's choice and stay.
- **What to do.** A refusal is a whole sentence and ends with the next step, *… is open in another program. Close it and
  try again.*; when the change was saved all the same, it says so.
- **Wrong.** A refused **Fix** said *the files written do not read. Nothing was written.*; now *Not fixed, and nothing was
  changed: the new files did not pass the check.*
- Left as they are: the findings of the check before saving, which name pages and files in the checker's own words, as
  it practically never finds anything; the lines about a newer format (*this copy reads 2.x*).

**Look 2** (2026-12-29, words), the owner's words, of the question before **Amend**: *"too long. people need to think
what this is. if they are sleepy or tired they will just skip"*, then *"check other texts too"* and *"many
ai text are like this. do user need to read that much? maybe yes, but users dont want to. so re-word carefully"*. The fault: a text told
how the program works, and what the owner has to do came last. All words are the agent's; no new outcome, state or choice.

- **Amend**: *After saving, print it again and throw away the old labels.* The sort rule's name is out: the Sort
  screen, which opens next, shows it. **Revert**: *Throw away its printed labels. Save a copy of its input PDFs?*
- The same cut in the questions of Cleanup, **Fix**, the copies that differ and the shops; the card of a change that did
  not finish; the hints in Settings, Shops, Sort rules and Parse rules; three refusals about another copy of Packing
  and a date cleaned up.
- The question before migrating says the same in half the words
  ([D-APP-51](../software-design/decisions/versions.md)); a file that cannot be read says only what to do, as its mark
  says what is wrong.
- **The rule** is in [Words](ui-rules.md#words): *Would someone tired read it?*

**Look 3** (2026-12-29, words): *"use proper english. your wordings are still bad"*, with the owner's own words for
**Revert**, **Amend**, **Fix** and **Delete All PDFs**. The fault: look 2 cut the texts to fragments (*Take it off.*, *Open
or Print makes a deleted PDF again.*). The four are the owner's, with articles added and *infos* as *info*. The agent's:
the other texts of look 2 as whole sentences; *remove* for *take off*; **Delete Output PDFs** worded like its twin.

**Look 4** (2026-12-30, words): the owner's words for copies that differ (*"to prevent doubles/duplicate/???"*: *duplicate
orders*), an account deleted, a reminder deleted, and a change that did not finish (*"i think i have never seen it"*);
*Used in batch 2* as proposed. Asked *"is it really only summary tho?"*: no, Search and Stats too, so all three are named.
The agent's: *Changes are only partly saved* once files were being moved, as *not saved yet* is wrong there; the
same pattern for the pages to reprint and the data folder. In alpha.5.

From the same talk, the owner's *"that search method should be added"*: Search's *Account equals* list ends with *No account*,
which could only be typed under *contains* before. In alpha.6.

**Look 5** (2026-12-30, words), the owner's own card for an interrupted save, after its picture: *Unsaved changes due to an
error*, *Unexpected error occurred while …*, **Discard**, **Open in Read-only**, **Resume Operation**. **Open in Read-only**
is new there, the owner's; it does what it does on the two other cards of the start, whose button *Open read-only* takes
the same name. The agent's: *Changes are not saved yet* is out, as the title says it; the line on changes partly saved
stays for a stop while files were being moved. In alpha.7.

**Look 6** (2026-12-30, job): *"i didnt think of the case of partial edit or inconsistent state. this should be mentioned
too, especially if read only is selected"*. Found: PDFs may be moved away before the switch too, so *not saved yet* was not
the whole truth in either case. The agent's: one line on the card for every case, in place of a line for one case only; an
amber line on every screen while the change waits, not on that date alone, as Search, Stats and the summaries count it.
In alpha.8.

**Look 7** (2026-12-30, words): asked whether the card should say what **Discard** does: *"sure, but remember to write
properly"*. *Discard will restore this date to its previous state.* stands wherever **Discard** is offered. The agent's: the
card's rarer lines had the fault named before, *it* for a thing not named (*It cannot be resumed*, *its record of what it was
doing*); each now names the operation or the file.

**Look 8** (2026-12-31, words, flow): the texts sent as a table: *"also tell the current state and what we can do. not only
errors that doesnt guide users"*; *"its better when resuming, user is brought to the screen of that operation"*; *"offer the
buttons there too, so we dont need to restart app. the need to restart app is such a terrible ux"*; then *"add a button on top
to deal with this kind of errors, which only appears when errors occured"*; *"there should be a button to help user to the
screen they are supposed to see"*; *"use data tampering / disk corruption warning, the case where its not possible with app
interaction only"*. Now: a guide for each state, the red warning, **Discard and Check Data**, **Resolve Error** on the line on
top, the resume over the date. Out: **Skip**, *1 more change did not finish*. The agent's: one button on the line, not
**Discard** and **Resume Operation** there, as the card says what each does; the date's Day screen for a resumed save, as the
Sort screen would read the labels again. In alpha.9.

**Look 9** (2026-12-30, flow): asked whether the window of a resumed save's PDF errors should have **Open in Read-only** too, to
look at the date before choosing: *"sure i think"*. Added as its third button; a normal save's window is as it was. In alpha.10.

**Look 10** (2026-12-30, flow): *"i think this is quite confusing, since it doesnt exactly locate the batch/day or whatever it is"*, then the
owner's own flow: *"better to bring user to the ui itself, replay the ui, then resume from there. this will also help so this popup
doesnt duplicate other ui's function"*. The card has **View** only; the Sort screen is built again and asks *Try again?*; the dialog
of its own, **Resume Operation**, **Discard**, **Resolve Error** and Details are gone. Shown in words first: *"why should i discard first
before check data? probably the check data screen is the one who's supposed to ask discard or not"*, so **Check Data** opens at once and
asks there. A batch saved already is finished without a question (*"q1 sure"*). In alpha.11.
The `ui-reviewer`'s, taken in: the row on Check data does not send the owner away while the box asks; what **Discard** does and does
not do; the red mark of tampering back; no second amber line on Check data. The owner, while it was
built: *"by being on the top, i didnt literally mean even above navbar. i mean in navbar, as a text or button. putting it at top
breaks the layout"*. The line is now one button in the bar, and in the head of a screen that opens over it. Pictures only, no build. Left for the
owner at look 10: *may be incomplete* on the first card; *Please create the batch again.*

**Look 11** (2026-12-30, words), on the pictures: *"no, just leave at okay"* (*Please save the batch again* stays); *"i mean not
literally "view" only. but View Batch. what do you mean by "date may be incomplete"?"*; *"i think save ... was interrupted. View
batch to check and complete the operation."* The card says that sentence, the button is **View Batch**, and the bar says *Saving
batch 5 was interrupted* in place of *may be incomplete*: a state of the data means nothing without what happened to it. The
agent's: **View Date** and **Check Data** where no batch is opened.

**Look 12** (2026-12-30, words), before the pictures of look 11: *"no need to tell users complicated stuffs like "Data of this date may
be incomplete or inconsistent". what can user do anyway? panic and call dev team? better not. just show proper way to solve this.
unless its a real emergency that dev team needs to check, then you should make user panic"*. It replaces look 6. The line is gone
everywhere; the tampering card says *Check data of Mon, 23 Nov 2026 to find the problem*; only the date Packing cannot restore
is in red. The rule is in [Words](ui-rules.md#words). Then: *"tell solution
instead of technical stuffs, unless its something users cant do anything about or should not handle, and supervisors / dev team really
need to look at and decide what to do"*; a red box telling the user to stop and contact them was answered *"no, dont say that"* and
taken out. The owner:
*"you never know if user have supervisor or dev team. its just meant to be way of thinking for your error message. supervisor =
careful action. dev team = manual fix"*, then *"i mean dev team = technical fix"* and *"user can also do
it by hand, if they know the technical stuffs of course"*: so it does not say who fixes it. The red box now says *This date can no longer be fixed automatically. A technical fix is
needed.*, and **Discard** what is lost: *Batch 5 will not be saved.*

**Look 13** (2026-12-30, words): *"can no longer be finished should be replaced with something better. i as a user wont accept that
message. its unclear whats the problem. state the reason in a simple way. e.g. and operation data is incomplete/corrupted, or
anything depending on the case"*. The box names the reason of each of its three cases: the operation data, the date changed outside
Packing, or the operation data and the backup both. Then: *"no need to say date files. just say data"*: *data was changed outside
Packing*, *The data can no longer be fixed automatically*, as the date is named already. Then: *"dont mention app name,
this message will trip if i ever rename it, which i will"*: the name is out of every message of the app, not only this one
([Words](ui-rules.md#words)).

On the pictures of look 5, looks: *"i think the text might still be too bright"*. The owner's PC is dark, where the main text was
nearly white (`#f5f4ef`, 12:1 on a card). Now `--text` is `#d6d4cb` (9:1) and `--text-muted` `#aeaca2`, a step under it so
the two stay apart, on every screen; the light theme is as it was. The rule: dark theme text is a soft grey, never
near white; what it costs is some sharpness on a dim screen.

## The save, and changes not saved

Not looked at yet. All are the agent's, from the review of the whole repository the owner asked for (2026-12-29,
*"all goes to v0.13"*); no new outcome, state or choice.

- **Save batch** shows its line and bar in the dialog every other file the owner waits for has (`WorkingDialog`), in
  place of a line over the button: a press on **Back** or another date during a save could go wrong.
- **New batch**, **Amend** and **Revert** are grey while an amend reads its files.
- Sort rules, **Edit file as text**: typed text counts as *Unsaved changes* and is asked about with the question the
  groups have.
- **The question about changes not saved** (alpha.2). Asked whether the window's **×** should ask it too, the owner:
  *"yes add save/discard/cancel"*. It was *Discard the changes?* [Discard] [Cancel], and **×** asked nothing. The
  agent's: the same question wherever a form is left (Shops, Sort rules, Parse rules), not one of its own for the
  window; its title *Save the changes?*; Enter saves, and no warning mark, as nothing is lost unless **Discard** is
  pressed; **Save** off, with a line that says so, while a box is not right.
- Stats, *Custom*: a typed date is read on Enter or on leaving its box, a picked one at once. Read at each digit
  before, it could swap the two dates half typed.
- **Search** shows a date's orders while the others are still read; an order with no items has no empty line under it.

Before the owner's look, the reviewer agent saw them on the largest batch on record (1,332 orders in one group). Taken
in: a save step that cannot be measured has a moving bar, never an empty one; on the Day screen a count of four digits
no longer runs into its word (*1332orders*). Its other remarks are on parts this work did not change, and wait here for
the owner, none drawn:

- The line of an amend's read does not say which batch, pushes the cards down, and has no **Cancel**.
- Sort rules: *No groups yet* stands over the group that takes the rest; the lines on the order of labels say one thing
  twice; the text of the file stands under one rule's tab, though it is the whole file.
- Search: how far a long search is (*date 3 of 30*), and its heads kept in view.

## Title bar

Look 1 (2026-12-28), on alpha.9's bar of seven buttons: *"the top bar is too crowded. move menus that are not used daily
into a button for more options on the top right"*.

- Cause: looks. Each new page was given a button of its own on the bar, one at a time, until it held seven.
- The owner's: a button at the top right for what is not used daily. The agent's: which those are, **Shops**, **Sort
  rules**, **Parse rules** and **Settings**, as they set the program up; the name **More** and its three dots; the
  order kept. **Stats** stays on the bar until the owner says it is not used daily: hidden wrongly, it costs a press
  each day.
- Found on the way: the Settings icon looked like the sun of the *Light* theme, now a gear; an open screen's button was
  bold, which moved the others by 1 px, now its colour alone.
- The reviewer's pass, SHOW after three small fixes, all made: the gear, the bold, **More** too pale while its menu is
  open in light. Passed on, not drawn: Stats under **More** too, and the version beside the name in grey or gone, as
  Settings says it.

Look 2 (2026-12-28), on the pictures of the dev build, asked whether **Stats** goes under **More** too: *"this button
layout is already correct"*, *"build as beta"*. **Stats** stays on the bar. Built in 0.12.0-beta.1.

## Changelog

Look 1 (2026-12-25), after alpha.7: *"i think the changelog is still too verbose. no one will like to read it"*.

- Cause: words, and looks. Each change had a headline and up to three lines of detail, under an intro line and a
  key of the seven tags.
- The owner's: less to read. The agent's: headlines alone, only changes the owner would notice, the entries of
  0.12 rewritten; no intro and no key; the page or output at the left of its changes, no line of its own.
  Releases up to 0.11.0 are left as written (a 0.12 build does not show them).
- The reviewer's pass, FIX FIRST: fixed, three headlines that could not be understood without their detail,
  the cards set in from the title, a heading a change on small builds. Not taken, not asked for: fewer kinds
  of tag, another colour for *Fixed*.

Look 2 (2026-12-28), on the running program (alpha.8): *"i want the format to be changed. so its like"*, then the
layout typed: the scope on a line of its own, under it *[tag]* and the change, a line each, a space, the next scope.

- Cause: looks. The page at the left of its changes, look 1's way to save lines, does not fit here: the owner reads
  one page's changes under its name.
- The owner's: the layout, drawn as typed. The agent's: the scope in the text's own case, bold, in place of small
  faint capitals; no rule between scopes; the headlines in line with each other. Built in 0.12.0-beta.1.
- The reviewer's pass, FIX FIRST: fixed, the space between scopes smaller than the empty line typed, the tags a hair
  below their text, six headlines that read twice (*stand*, *Tick several*, *7- means*).

## A past date, read only

**What holds now.**

- A past date opens read only, so that it is not changed by accident. The words are *past dates*, not *past days*.
- The **Read only** switch is the end of the page and scrolls with it: on a long date the owner scrolls down to find
  it.
- Off, its line reads *Edit mode: read only is off*, the owner's words.
- Accepted as drawn: **Print** works and notes no *Sent*; the date is read only again at every opening; **+ New
  batch** asks nothing more once the switch is off.
- Dropped: the switch on a line under the date, and in a bar pinned to the window's bottom (*at the bottom* read
  wrongly).
- Waits: the owner's try of it, and whether the date's title also says that read only is off, as the switch is out of
  view from the top.

The owner's words (2026-12-24): *"btw for past dates, why is it named past days? why not past dates? at the top it
says dates."*, then *"and im thinking of another way to prevent accidentally modifying past dates. how about if past
dates are read only by default? no edit or re-create pdfs. then there is this read-only toggle on or off. try to
design the drawing first"*.

Drawn over alpha.5 with made-up data, none built.

- The owner's: a past date read only as it opens, no change and no PDF made again, a switch for it; *Past dates* for
  *Past days* (asked as why, drawn renamed).
- The agent's: the switch on a line of its own under the date; **+ New batch**, **Amend**, **Revert**, the **Printed**
  ticks and the buttons of a PDF that is not in the folder greyed, nothing moving; **Reprint**, **Open**, **Print**,
  the summaries and **Check** working, **Print** noting no *Sent*; off, *Read only is off* in amber with its icon;
  nothing stored.
- The reviewer's pass, FIX, fixed: **+ New batch** looked the same locked and open; the open state was the quiet one;
  the switch had today's orange; **Print** was greyed while **Reprint** printed; no ticked row, missing PDF or
  window of 1026 x 700 was drawn.
- Open: **Print** while read only; whether a date stays open once the switch is off (drawn: read only again at every
  opening); whether **+ New batch** still asks *not today* with the switch off.

**Look 1** (2026-12-25, looks), the owner's words: *"i think read only button should be below, at the bottom"*.
The switch moves from its line under the date to a bar of its own at the bottom of the screen, which stays there
when the list scrolls (the bar is the agent's choice). What it gives up: on a tall window it stands far from the
buttons it greys, which are at the top. One moved control, so no reviewer.

**Look 2** (2026-12-25, words), the owner's words: *"sure. but the text should say edit mode read only is off. and
should scroll to the bottom to find that button (for long day records)"*. The bar pinned in look 1 was the wrong
reading of *at the bottom*: the switch is the end of the page, at the window's foot only when the date is short.
Off, it reads *Edit mode: read only is off* (the owner's words, the colon the agent's). *"sure"* took the three
open points as drawn: **Print** works and notes no *Sent*; a date is read only again at every opening;
**+ New batch** asks nothing more with the switch off. Built in alpha.6.

The reviewer's pass on the built screen, FIX FIRST: the grey buttons' tooltip now says where the switch is. Kept
as approved: the amber triangle of the off line; the **Printed** tick locked while **Print** works. Not taken
without the owner: a mark by the date's title while read only is off, as the switch at the end is out of view
from the top. The missing PDF of a row and its muted buttons are as before this change.

## Reprint

**What holds now.**

- The page shown is the biggest thing and stands in the middle, a slim list at its left, what is typed and pressed at
  its right, clear space between the three. The owner works in a window of about 1026 × 700, so everything fits there
  without scrolling; only a very long list scrolls.
- In the list each name stands on one line, codes and names aligned, the pages at the right.
- Its last column says whether a PDF is marked printed: a green ✓, a dash (easy to see, not bold), or the word *Sent*
  for one printed and not ticked. The heads are *Pages* and *Printed*, plain and in normal size: capitals take too
  much space.
- The parts have titles, *Search* and *Pages to reprint*, so the box for the pages holds examples alone, nothing explains
  the list, and the foot counts *7 pages*.
- The page number is a box, to jump to a page. *7-* means 7 to the end, *-3* means 1 to 3.
- A chip is small, its **×** apart from the number so it is not pressed by mistake; the first, wider gap was too far
  apart.
- The list is gone through page by page: **‹** and **›**, the same arrows as those of the PDF's pages, and beside them an
  **×**, as the chips', for the page shown, which goes on to the next one and splits a range; it is grey while that page is
  not in the list. After the last one the page stays. The chip of the page shown is marked.
- Dropped: a printer for *Sent* (it looks like an action, not a status), then a clock and four other signs; a ring
  before the code (it read as a button); the pages in the card's head.
- Once nothing is left to print, also as soon as a PDF is picked, the last button is **Mark as done**, or **Mark as not
  done** on a PDF that is ticked: the Day screen's **Printed** tick. It stands alone; the count is **Print**'s. The
  tooltips here say *done* too; the column's head stays *Printed*.
- **Print** leaves the page shown where it is: going to the first page of the list by itself "might be intrusive".
- The keys ← and → turn the pages of the PDF, as **‹ ›** beside the page number do, never those of the list; in a box they
  move the caret.
- An arrow with a bar at each end of that row, **|‹** and **›|**, goes to the PDF's first and last page. **Add** stands beside
  the page's IDs, over the one of the pages typed.
- Accepted at look 11. Looks 12 to 20 wait for the owner's yes.

The owner's words (2026-12-24): *"i want to build reprint feature, v0.12. different from past implementation. the
reprint feature will be made specially for printing errors. e.g. pdf have 35 pages, then this annoying printer
prints only page 1-6, 8, 10, 13-35, with defect print on 26 and 27. then i want this feature to be able to
select pdf, then enter pages/ranges to reprint, 1 pdf at a time. so i input pages to reprint, each will be one
chip with numbers and X mark beside it. if its printed properly, i remove with the X, then if error occurs again,
repeat until i remove every page/range, so it means everything is printed properly. then i quit that ui"*. And,
the same day, while it was built: *"also actually to know the pages, i would need to scroll (the long way) or
search the affected page or its previous/next page by tracking id or order id. so i would like a small search bar
and page preview to make sure its the correct page"*.

- The owner's: one PDF at a time, the pages and ranges typed, a chip each with its ×, printing again until none is
  left; a small search box for an Order ID or a tracking ID, the page before and after it, and the page shown.
- The agent's, none of them asked: one **Reprint** button in the Day screen's bar, not one a row, as errors are
  rare; the PDFs offered are the open date's group PDFs; none picked at first, as a wrong one prints other
  labels twice; everything left printed as one PDF in page order; a page past the end, listed already or a range
  that runs backwards refused; a question before leaving while a chip is left; nothing recorded, so *Sent* and
  **Printed** stay. In the search: the PDF picked only, a part of an ID enough, the page shown while typing;
  **Add** beside the page number; the page's IDs as text over its picture; a press on the picture opens the
  viewer, and one on a chip's number shows its page.

The reviewer's pass, FIX, on pictures of the front end over a made-up back end in a cloud session (a stand-in
font; the running program is still to be looked at on the PC):

- Fixed: the second press of a double click on × took the next chip off too; the foot said *No pages to reprint*
  over pages typed that **Print** would print; *12, 41* was stopped over 12, listed already, and never named 41,
  which the PDF does not have; the question named neither the PDF nor what happens; *Take off with ×* read
  awkwardly. On the Day screen, the counts of a row with *⚠ missing* stood 60 px right of the others.
- Shown to hold: another PDF picked asks as Esc does; 5 batches of 15 PDFs, the last one picked, keep the card in
  view; the small window's list scrolls with its scroll bar.
- Fixed, on the pictures with the search and the page shown: a label of two pages looked like one, so **›** from
  it showed its own second page and not the label after it (*Pages 4–5* now stands after its IDs); nothing said
  how to reach the second label found (*1 of 2* is now a press too); *Not in this PDF* left **Add** lit for a page
  not sought; **Add** stood far from its page number, near the chips; *Page 12 is already in the list* did not say
  that its range is taken off first; many chips scrolled the page out of view; the page did not fit at 1536 × 800;
  pages typed and not added were lost without the question; a page that cannot be drawn was a white sheet.
- Kept: no *Sent 10:42* on the page, which would be a new state the owner did not ask for; a PDF not in the
  folder is listed as the others, as picking it works, and one that cannot be printed is not listed.

Look 1 (2026-12-24), on the pictures: *"display the page num at the tree view, on the right side."* The pages of
each PDF stand at the right of the list, muted, one under the other. The agent's: *pages* over them once, by the
first batch, not a word on each line; the count taken out of the card's head, as it stands in the list beside it.
In 0.12.0-alpha.2.

Look 2 (2026-12-24), on the running program (alpha.2) in its window, about 1026 × 700: *"the pdf preview is too
small. make it the biggest it can be within the layout"*, *"so that means order id search and its related stuff
should be moved"*, *"i also want that 7- means 7 until the end. -3 means 1-3"*, *"then if possible dont make the view
needs scrolling. so everything should fit by default. only scroll when the list is extra extra long, which will most
likely never happen on prod, bcs printed pages/range never reaches 10"*, *"now when i use it on windowed mode, its so
small but luckily important parts are still visible. maximized mode can display the whole thing properly. but i would
still want to use it in windowed mode. so view needs to be optimized for it"*, *"btw page number is also so cramped on
the side"*, *"for the workflow itself i think its good, pressing left/right to move pages, add button to add current
page. but i have no option to jump to page tho, which i most likely will need"*. And on the way: *"i find that ui on the
middle and preview on the right is kinda weird. how about swapping them"*, as *"if its placed at the middle it looks so cramped. by ui design in general, the
biggest item should occopy the middle space"*; *"can you also add a little space in between the three components?
right now it totally looks squeezed"*; *"and the pdf selection bar looks oversized compared to the pdf viewer.
normally side bar isnt that big"*; *"better add "Search" at top. then "Page" or "Reprint Pages" now these ui have
sections but no title. then the placeholder no need to display "Pages: " anymore. just the examples"*.

- Why it was needed: the page was one part of a card among others, and the names in the pictures were shorter than the
  owner's, so the list broke nearly every name onto two lines and scrolled, its counts against the scroll bar.
- Now: three columns with 22 px between them: a slim list, the page shown over the whole height (at 1026 × 700, 433 ×
  611 in place of 285 × 401), and what is typed and pressed; the page opens over the bar too; the list as wide as its
  names, its counts clear of the scroll bar; nothing scrolls but a list too long for its room; the page number a box
  to go to a page.
- The agent's: *9 / 35* as PDF viewers write it, the page shown while its number is typed; the card's head with the
  PDF's name gone, as the list marks it; of the two titles offered, *Reprint pages*; **Print** right under the chips,
  with room kept for three rows of them so it stands still.
- The reviewer's pass, FIX, all fixed: *41* typed in a PDF of 35 pages and **Add** pressed added the page still shown;
  the list scrolled in the smallest windows; the red reason stayed while the mistake was put right; *30- 7* was read
  as 30-7, backwards; *7, 5-* said page 7 is in a list that is empty; **Print** moved with a third row of chips; a
  very long name broke on a large screen (kept, as the owner wants the list slim).

Look 3 (2026-12-24), on the running program (alpha.3): *"also at title at reprint, add Today chip so we know its
today's date"*. The Day screen's *today*, right after the date. In 0.12.0-alpha.4.

Look 4 (2026-12-26), on the built page of alpha.8: *"for reprint, make the reprint pages chip's page number and X
button a bit further, to prevent mispress also at the batch sidebar, show some indicator that its printed yet or
not. i mean is marked as printed yet or not. also improve the text display. i think making group code and name
aligned will look better."* and *"show result first. dont build exe yet"*.

- Cause: a press that can miss, and information: the list did not say which group PDFs are ticked **Printed**.
- The owner's: the chip's × further from its number; the printed mark; code and name aligned.
- The agent's: at the right of each line, under *printed*, a green ✓ when ticked and a dash when not; the code as
  the chip Search and Reminders use; a line between batches. Shown from the program as built for tests; no release
  build.
- The reviewer's pass: the first drawing had a ring before the code, which read as a button to pick and had no word;
  the two batches ran together.

Look 5 (2026-12-26), on the Look 4 pictures: *"maybe make the reprint pages chip a bit smaller. it looks a bit
big"*.

- Cause: looks.
- The agent's: smaller type, less room around the number and a smaller ×; the space between number and × stays.
  Three chips now stand in a line in the small window.

Look 6 (2026-12-26), on the Look 5 pictures: *"then for reprint pages, i think its too far apart. make it just a
little bit closer"*.

- Cause: looks: the gap made in Look 4 was too wide.
- The agent's: the gap between number and × from 0.9rem to 0.6rem (0.35rem before Look 4).

Look 7 (2026-12-28), on the running program (beta.1), with a picture: *"for reprint, the group code chip is so big. most
lines didnt fit in 1 line. try to improve it"*.

- Cause: hard data. Look 4 gave the list a chip for the code and a column for the printed mark and kept its width, so
  the names had 78 px and need up to 119: 49 of the 54 lines of the fullest date broke. Of 31 dates the usual one has
  33 lines, so the scroll bar is there by the end of a day, and 8 have a batch 10 or more.
- The agent's: a smaller chip in lighter type, the list's text a little smaller, *pages* and *printed* smaller; the
  picked line keeps its weight, as bold made the list wider and moved the page. The list may take spare room of the
  column at the right, never of the page shown. Every name stands on one line from 1026 × 665 up, and the page is as large
  as before.
- The reviewer's pass, SHOW after four small fixes, all made: *pages* and *printed* read as one phrase, now apart; the
  lines closer in a window up to 800 px high, so 20 lines fit the owner's without scrolling; more room after the chip
  and under the heads. Passed on, not drawn: the dash of a PDF not printed yet is the faintest mark in the list; the
  heads scroll away with the first batch; two buttons say **Add**.

Look 8 (2026-12-28), on the Look 7 pictures: *"so far it looks good"*; *"if its printed but not marked as done, show a
symbol or icon instead of dash"*; and, first *no* to a darker dash, then *"for the dash make it more visible, but not
bold"*.

- Cause: information: a PDF printed and not ticked yet looked the same as one never printed.
- The owner's: a symbol for that case; the clearer dash. The *Sent 10:42* left out at first, as not asked for, is now
  asked for, as a mark.
- The agent's: a small printer, as **Print** was pressed; what it shows is the Day screen's *Sent*, so nothing new is
  stored; its tooltip has the time. The dash as dark as the names and as wide as the other marks, no thicker.
- The reviewer's pass, SHOW: the printer was paler than the dash, now as dark. Passed on, not drawn: **Print** on a past
  date that is read only notes no *Sent*, so its PDF keeps the dash.

Look 9 (2026-12-28), on the Look 8 pictures: *"the icon looks so thick. maybe the color is different from the rest. make
it look more subtle"*, and then: *"i think printer icon isnt really good. maybe something like a pending symbol or
ongoing. print icon looks like an action, not a status"*.

- Cause: a mark that says what to do, not how it stands; and looks: the reviewer's fix of Look 8 made the printer as dark as the names, while the counts beside it are grey;
  and its lines lay between the pixels, so at 100 % each was two pixels wide. The pictures were taken at 125 %, where it
  shows less.
- The owner's: a sign for pending or ongoing.
- The agent's: a clock in the grey of the counts, its lines on whole pixels, one pixel wide. Picked at 100 % and 125 %
  among four: a half-filled circle was heavy and read as a light and dark switch, an hourglass as the program being
  busy, a pale tick as the green one. The dash stays.
- The reviewer's pass: SHOW, no fault.

Look 10 (2026-12-28), on the clock: *"how about trying other icons? it still feels off"*.

- Cause: looks. A ring is bulkier than the thin dash and tick it stands among.
- Sent back twice, so not adjusted again: six signs side by side in the real list, for the owner to pick one: the clock,
  three dots, a dashed circle, a half-filled circle, a dot, the word *Sent*. The agent's pick: the three dots, as light as
  the dash and the tick; the word if a sign does not say enough.
- The owner's pick: *"just sent. then also make column headers in capital"*. The word stands in the grey of the counts, its
  time on hover, and the clock is gone.
- The agent's first drawing had them as *PAGES* and *PRINTED*, the small bold capitals of the app's tables. The owner, on
  hearing of it: *"no need to use uppercase, just capital case, normal size. it takes too much space"*. Now *Pages* and
  *Printed*, plain and as large as the lines. *Printed* is wider than the marks under it: on the fullest date the list
  is 8 px wider than before, from the column at the right, so the names keep one line at 1026 × 665 and the page shown
  keeps its size.
- The reviewer's pass, FIX FIRST, all fixed: *Pages* had moved off its numbers; the hint *Order ID or tracking ID* was cut
  in the small window since Look 7, now *Order or tracking ID*; the arrow before the page number started right of the box
  above it, and with a page number of three digits **Add** stuck out of the card there.

Look 11 (2026-12-28), on the pictures of *Sent* and the plain heads, asked whether it looks right and is to be built:
*"okay"*. Built in 0.12.0-beta.2.

Look 12 (2026-12-31), in use: *"for reprint pages, i need a next/previous button too on pages i select to reprint, so i
can check them too. then i also want a delete button, which will automatically move to the next page in the list. if its a
range, then it will break down the range into 2 parts if there is any remaining items. so by the end of the checking, if
there is any left, ill just press print again and repeat until everything is done"*.

- Cause: a step of the job had no control: with the paper in hand the listed pages are compared one by one, and a range
  that came out in part had to be taken off and typed again.
- The owner's: next and previous through the list; **Delete**, moving on to the next page; a range split in two.
- The agent's: words on the buttons, as a second pair of **‹ ›** looked like the one that goes through the whole PDF; the
  row over the chips, so it stands still while chips come and go; after the last page the page shown stays and
  **Delete** is off, as going back would put it on a page just kept; the second press of a double click deletes nothing;
  the line under the chips, now *Delete what printed properly.*, as × is no longer the only way.
- The ui-reviewer's pass, FIX FIRST: **Delete** stood right against **Next**, now apart at the right end, under **Add**.
  Cases it missed in the pictures, drawn and right: ten chips in a PDF of 253 pages, a page not listed, all deleted. Not
  taken: a longer line under the chips, as the text-reviewer (SHOW) read the short one right.
- Asked, not drawn: whether **Print** shows the first page of the list, ready for the next round (recommended); whether
  the chip of the page shown is marked, which is the reviewer's.

Look 13 (2026-12-31), on the pictures of look 12: *"thats so weird. the top ui is an arrow, the bottom one is a text. fix
it"*.

- Cause: looks, the agent's fault: the same thing drawn in two ways on one screen. The agent had made the second pair
  different on purpose, so the two are not mixed up; the title over each pair tells them apart.
- Now: the arrows of the PDF's pages again, over the chips; **Delete** at the right end, in line with **Add** and
  **Print**.

Look 14 (2026-12-31), on the picture of look 13: *"no need to write delete what printed properly. its the obvious thing to
do. just say "Pages to reprint" as title then done. a good title describes what it is then as long as the ui is
intuitive, there is nothing to explain. so no text below page list"*, and *"i would like an X button beside next instead
of delete"*.

- Cause: words nobody needs, and a button heavier than its neighbours.
- The owner's: the title; the line under the chips gone, which had stood there since the first drawing; the **×** beside
  **›** in place of **Delete**.
- The agent's: the foot said the new title again, *7 pages to reprint*, so it is *7 pages*, and *No pages* at the end
  (text-reviewer: SHOW). The page number stands in the tooltip of the **×**.
- Four looks in one day at one row: the agent drew a second way to step and to take off beside the ones the screen
  had. The same arrows and the same **×** from the start would have been one look.

Look 15 (2026-12-31), on the way: *"if the page isnt on the list, just grey out the X"* (it did already) and *"then also
highlight the chip if its on that page"*.

- Cause: information: inside a range only the page number up under *Search* said where the owner was. The reviewer had
  asked for it at look 12.
- The agent's: the colours of the PDF picked at the left, with a thin edge, as a chip is small among blue ones; the chip
  keeps its size, so none moves.

Look 16 (2026-12-31), on the pictures of look 15: *"when the list is empty, the final button should just be mark as
printed / unmark"*, and, to the question whether **Print** goes back to the first page of the list: *"no need to auto
move page. it might be intrusive in some case"*.

- Cause: the flow. The round ended with a dead **Print**, and the tick that closes it stood on another screen. Before,
  the owner's words were that nothing is recorded here; that was for the list and for the preview, which cannot say
  what came out, and both still hold: only the owner's press sets the tick.
- The owner's: the button, its two words, and no page moved by **Print**.
- The agent's: **Mark as printed** in the accent colour, as the last step, and **Unmark** plain; **Print** as soon as
  something is typed; off on a past date that is read only, as the tick is; a double click counts once; the page stays
  open.
- The reviewers': *No pages* went, as beside this button it read as if no page would be marked; room for four rows of
  chips, as **Print** stood lower with eight chips (ui-reviewer, FIX, applied). The tooltip of the grey button says to
  close Reprint first (text-reviewer, FIX, then SHOW).
- Passed on by the reviewer, not drawn: *Unmark* does not say what is unmarked; two buttons say **Add**; a long name
  nearly touches its count of pages; the list's heads scroll away with the first batch.
- Found while built: since v0.13.0-alpha.1 a tick on the Day screen left *Sent* on its row, and *Sent*'s ✕ seemed to do
  nothing, until the date was opened again. Fixed for both screens.

Look 17 (2026-12-31), on the pictures of look 16: *"actually im fine with mark as printed available to press when pdf is
just opened. then for unmark. its not obvious for new users what unmark is. the reviewer didnt caught it?"*; on *Mark as
not printed*: *"but technically its just not done, it will most likely still has sent mark"*; then *"sure just mark as
done / not"*, and on the word *Done* everywhere: *"no need. it will change a lot of ui"*.

- Cause: words. *Unmark* names neither the mark nor what is left after it.
- The owner's: **Mark as done** and **Mark as not done**. The column and the Day screen's tick stay *Printed*.
- The agent's: *Mark as not printed* was proposed first and was wrong, as the row goes back to *Sent*.
- The ui-reviewer had said at look 16 that *Unmark* does not say what is unmarked. It was written here and not said to the
  owner in chat: what a reviewer passes on goes into the message with the pictures.

Look 18 (2026-12-31), on the list of places that say *Printed*: *"for tooltips change, but for column header no change.
do not mention name in tooltip. bad habits of ai. i have this rule and this mistake has happened for like a thousand times
already. for the tick just also say mark as done. for reminders still printed / not printed. you need to think of the
context. in reprint. using the word printed is ambiguous. because most likely its already printed, just not properly. in
reminders, done is ambiguous because it doesnt say whats done. people might mistake it for reminder as done, or just
simply get confused"*.

- Cause: words. The agent looked for one word for the tick on every screen, where each place needs the word that is clear
  there: *done* where the PDF was printed and not well, *printed* where *done* could be the reminder.
- The owner's: *Marked as done*, *Not marked as done* and *Sent 10:42, not marked as done* on the marks of the list; the
  Day screen's tick says *Mark as done*; the head and Reminders stay; no name in a tooltip.
- The agent's: on a ticked one the Day screen's tick says *Mark as not done*. The same fault was put right on every
  screen: a tooltip no longer says the file, the date, the month or the page it points at (Day, Reprint, Search,
  Reminders, Stats, Cleanup, the findings of a read), and **Print** and Search's **Open** have none, as it only said the
  button again. Kept: the whole of a name cut short, and *Sort by* on a head, which on Reminders is not the head's word.
- Why it came back so often: a tooltip is in no picture, so neither the owner nor a reviewer meets it before a build. Day's
  design page and a test asked for the file name.
- text-reviewer, on the list of all changed tooltips: FIX, applied (*Mark as not sent*; a PDF not in the folder *will be
  created again*). Not applied: a way out on *⚠ missing*, which would be a guess.

The rules after looks 12 to 18 (2026-12-31), the owner's words: *"just yesterday i made adjustment to rules, then today ui
and text slops happens again ... i want ALL texts to be reviewed. that text slop of "Rename XXX", "Archive XXX" or whatever
it is have always happen in every single project, multiple times PER NEW UI ... i think the agent clearly miss this because
its a tooltip. no one really reads it without randomly deciding to hover over it long enough"*.

- What the looks had in common: the rules were there, and the texts never reached anyone who would apply them.
  At look 12 the reviewer got the tooltips of the new buttons only; the old ones beside them, which named their page, were
  given as accepted though no picture had ever shown them, and it called the new one right because it matched them. A
  tooltip was written as the control's name for a screen reader, with the row's name in it. *Unmark* was the owner's word
  in a request, so nobody weighed it, and the one reviewer who did was logged and not passed on.
- Now, in [UI rules](ui-rules.md#few-looks) and for every project in the owner's own rules: every text of a changed
  screen is reviewed, listed from its texts module, those in no picture too; only what the owner typed or saw is the
  reviewer's model; a control and its tooltip never name what they sit on ([Words](ui-rules.md#words)); a control the
  screen already has is drawn the same way again ([Before building](ui-rules.md#before-building)); what a reviewer
  leaves for the owner is said in chat; new or changed texts no picture shows are listed under the pictures.
- Tried before it was written in, on the briefs and pictures of these looks: the changed text-reviewer, given look 12's
  brief as it was, took the line under the chips out and the page out of all three tooltips; given look 16's, it passed
  *Unmark* on to the owner; on the tooltips of look 18 as they stood before, it found the name in each. On the screen as
  it is now it found no name and nothing in the owner's own words; it did find nine faults in texts no picture has
  shown (the lines under the pages box, the question on closing, four tooltips), which are not changed yet. The changed
  ui-reviewer, on look 12's pictures, named
  the words under the arrows first; on look 15's it did not.

The owner, on those rules (2026-12-31): *"the word i passed is the main idea/reference, but that doesnt mean it must be
literally it. and sometimes, at the previous dev, the words / ui slops are missed. sometimes i didnt thought much of it. then
it cause the next session to make reference to it and continue or cause a greater slop. this is what i dont like. but this
is no easy fix either. if its too agressive at reviewing everything, it might even change stuffs i explicitly told the
agents to. so for this one, what do you think"*. Of the nine faults found in Reprint: *"all of them are fine. just start a
new session to fix them"*, and a wish: *"i want arrow buttons to work (next, prev) for the whole pdf pages, not the
reprint"*.

- The first draft of the rules had it wrong twice: a word typed in a request was "built as typed", and what the owner
  had seen and not sent back counted as accepted. Both are out.
- Now ([UI rules](ui-rules.md#before-building)): the question is whose a thing is, never whether the owner saw it. What
  the log has the owner's words for is the owner's, is never changed and is the model; everything else is the agent's,
  is reviewed, and is no reason to copy. A word in a request is the idea, and the agent picks the text. The agent's
  proposal, taken as it was asked for an opinion; the owner can still turn it.
- Tried again: with only the owner's own as its model the text-reviewer called *Unmark* a fault outright, with *Mark as
  not printed* and a note to check it against *Sent*. On the whole screen it raised nothing on the labels the owner had
  only seen (*Order or tracking ID*, both **Add**, **Print**, the heads), found the owner's words for *Search* in this log
  by itself, and named eight of the same nine faults in the texts no picture had shown. The ui-reviewer, told the same,
  still found look 15's arrangement right.

Look 19 (2026-12-31), on the nine faults the changed text-reviewer found in texts no picture had shown: *"for the fix i
think all of them are fine. just start a new session to fix them"*; and a wish: *"then also i want arrow buttons to work
(next, prev) for the whole pdf pages, not the reprint"*.

- Cause: words, in tooltips and lines no picture shows; and a wish.
- The owner's: the reviewer's nine wordings (*Page 31 is already in the list, in 30–35.*; *Page 7 is already in the
  list. Nothing was added.*; *7 pages of 3-A are still in the list. The list will be lost.*; *Read only is on. To turn it
  off, close Reprint and use the switch at the bottom of the page*; *Previous page*, *Next page*; *9-7 is in the wrong
  order. Type 7-9.*; *Go to page*; *Next result (Enter)*); the keys ← and → for the pages of the PDF, not of the list.
- The agent's, every text of the screen read by the text-reviewer (FIX FIRST), what changed read by a fresh one (FIX
  FIRST), the fixes of both applied:
  - *Page 12 cannot be shown here. Click to open it in the viewer.* The app cannot tell why a page is not drawn; the
    viewer draws it its own way, and creates a PDF that is gone again first.
  - *Nothing was added.* after every refusal, as the second of the nine findings said of the others; after **Print**,
    *Nothing was printed.*, and in *9-7 …* it comes before *Type 7-9.* (the reviewer's).
  - *(←)* and *(→)* in the tooltips of **‹ ›**, as *(Enter)* on *1 of 2*. The keys turn no page while the caret is in a
    box, nor under a question or the viewer.
  - One action had three words: *Creating … again* for *Writing … again*, and *… is not in the data folder and could not
    be created again: …* for *… was not made again: …*, as the Day screen's *created again* and the owner's *data
    folder*; *The pages to print did not match …* for *The pages copied from … did not pass the check.*
- Passed on to the owner, not changed: *the bottom of the page* in the tooltip of the grey **Mark as done** may be read as
  the bottom of the label page (both reviewers, with *the bottom of the date's screen*); *Sent* may be read as a parcel
  sent to the buyer (the first reviewer; the owner's word).
- Kept: *group PDF*, where *output PDF* was proposed, as the output PDFs hold the summary PDF too; the tooltip of the grey
  **×** while what is typed is another page, as the reason stands red right above it. Left for the Day screen's round:
  the reason on the grey **Reprint**, *not in the folder* on its rows, *in no output* in the check's findings.
- The keys tried in the tests: a page each way, none past either end, none in each box or with Shift, none under a
  question or another screen; then in the built program (alpha.12, made-up labels), with real presses. There: the caret goes
  back to the Search box after **Add** too, so the keys wait for a click outside the boxes again.

Look 20 (2026-12-31), in chat, before the owner saw look 19 on a screen: *"also i need an arrow on search section to jump
to first/last"*.

- Cause: a wish. Read as Reprint's *Search* part, whose arrows the wish before was about, and the pages of the PDF.
- The owner's: an arrow to the first page and one to the last.
- The agent's: the arrow of **‹ ›** against a bar, the sign video and PDF programs have for it, at the two ends of the row; the
  tooltips *First page* and *Last page*; off on that page; no key, as none was asked for.
- The agent's: **Add** moved from the end of that row to the right of the page's IDs. With four arrows it stood outside the
  card in the owner's window (1026 × 700); there it stands over the **Add** of the pages typed, at the same place in every
  window. What it costs: a button the owner is used to is a line lower, and a label of two pages (104 of 21,710 in the test
  data) takes a third line in a narrow window.
- The text-reviewer: SHOW. The ui-reviewer: the arrangement right; three states it had no picture of (an ID found, one not in
  the PDF, the red line under the pages box) drawn since, **Add** at the same spot in each. Passed on to the owner: **|‹**
  stands where **‹** stood, so a press from habit goes to page 1.
- Drawn on the front end alone with made-up data (the real screen over a faked back end); then tried in the built program,
  alpha.12, on made-up labels: both arrows, off at their own end.

## Every screen's texts

The owner, 2026-12-31, on Reprint's nine faults: *"for the fix i think all of them are fine. just start a new session
to fix them"*. The task: the same review for every screen, each text read by the text-reviewer, the changes by a
fresh one.

**The owner's answers** (2026-12-31, in chat, on alpha.12's list; of its 22 questions the three put first):

- One word for *Variant* and *Variation*: *"variant is the word i prefer to use. variation is from the platform or something
  else i think"*. *Variant* everywhere the app says it, also in the conditions of Search and Sort rules and in a label order;
  the filter's key `variation` stays, as saved sort rules hold it.
- *Data was changed outside the app or damaged*, in place of the owner's *Data tampering or disk corruption*: *"sure"*.
- *100 orders found so far*, in place of the owner's *100+ orders found*: *"sure"*.
- Three faults of behaviour, told with how they would be put right: *"sure fix the faults"*. Built, no new question or outcome:
  Search's export writes beside the file and takes its place once whole, so a cancelled one leaves the old file; **Cancel** of
  a sort rule asks as the screen's **×**, and **Cancel** on New batch's file list as another date does, only when something would
  be lost; **Delete All PDFs** keeps the input PDFs of a date while another PDF of it is open, so the date keeps its tick. The
  message's second ending, *in the date's folder*, went with it.
- **Cancel amend** on the Sort screen still asks nothing: told to the owner, not changed.

**The bug review before the stable version** (2026-12-31, *"sure you can do more checks"*): three reviewers read the saving, the
reading and the window. What the owner sees of the fixes, the agent's, not looked at yet: a screen opened while labels are read
stays open when the read ends; two messages, read by the text-reviewer: *Batch 2 was not reverted: another copy of the app
changed it. Check the batch, then try again.* and *Nothing was saved: a newer version of the app changed this date. Update the
app, then try again.*

**Day.**

Changed, the agent's:

- What is greyed says why and what to do: on a past date, in read-only mode, and on a date read only until the app
  starts again, where a PDF not in the folder is now greyed too.
- Words put right: *data folder*, *input PDFs* in the batch's head, *also saved* and *with the same label* on the
  fold of the 7 dates before, *Page content differs*; no switch has a tooltip.
- The messages every screen shares: a file in use or missing, another copy saving, an unfinished change, Windows'
  errors without their number, Reminders, pdfium.dll, a damaged file, the refusals, the warnings of a saved batch.

Passed on to the owner, not changed: the owner's, raised by the reviewer as possibly unclear.

- *Sent 09:14*
- *3 contents*
- The Revert question's **Discard**

Kept:

- No tooltip on what is greyed during a read or a check: the line that says why stands on the screen, for a moment.
- *Changed since saved: used as it is*: the check and a PDF created again use that file as it is too.
- The grey **Reprint**'s *No group PDF of this date can be printed*: it says why, and there is nothing to do.

**New batch.**

Changed, the agent's:

- One word for a pattern or a label profile that reads an ID, *matches* (was *fits*), and *Not a valid regex*: on the
  questions and on Parse rules alike. The button is **Try disabled profiles**.
- The questions name what they want: *What is the Order ID of this page?*, *Which courier delivers this order?*, *Which
  courier uses this logo?*, *Which copy of this order should be saved?*
- The findings: *no delivery area*, *a packing list total that does not add up*, *values entered by hand*; *1 fixed*
  without *read again*, as going on needs no new read; a file added says which button to press.
- Tooltips: a mark says *Problem* or *Warning* without its number; **Open** and **Ignore and continue** have none; the
  grey **×**, **Use** and **Save** say why.
- Messages: a pattern refused in a box is named, with why; an amend whose batch another copy changed says so in the Day screen's words; a PDF that cannot be written, in
  Windows' words.
- Two rows widened for the longer words: on the tracking ID's question **Try disabled profiles** takes a line of its own,
  as on the logo's; on the copies' question the first column holds *Keep batch 12's copy*. Both looked at in 1026 × 700,
  light and dark, on made-up data, not in the running program.

Kept:

- The tick *Check the 7 dates before*, beside the owner's **Check**.
- **Add** of the courier form without a tooltip: several things grey it, and each fault stands in red under its box.

**Sort.**

Changed, the agent's:

- The header: *12 already saved on this date, left out*, as the date may be a past one and the 12 are not among its orders; the
  files are out, as the line under it counts the input PDFs. *Uncategorised* without *(the rest)*, which can stand on the
  rule's own last group at the same time.
- Tooltips: the grey **Save batch** says why; **Edit** has none.
- Messages: a sort rule disabled or deleted meanwhile, a batch with every order left out, an amend whose batch another copy
  changed, and, on every screen, a date that is read only; *page 0 of 0* is gone.
- The lines of the check before saving, which look 1 of [the words](#the-words-of-dialogs-and-messages) had left in the
  checker's own words: *output PDF*, *input PDF* and *belongs in*, no longer *copy*, *record* or *live*.

Passed on to the owner, not changed:

- The column *Use* (the reviewer offers *Include*).
- *3 shops: … · No shop name* counts the labels without a shop as a shop.
- *Try again?*: nothing says what **No** does with the half-saved batch.

Kept:

- *skipped* on an unticked group: its orders go to the other groups, and *left out* is the word for an order not saved.
- *Nothing is saved yet.*: no step was found that always helps after **Cancel**.

**Search.**

Changed, the agent's:

- A message says what to do, without a line and column no box has: *Add a condition.*, *A group has no conditions. Add one or
  remove the group.*, *Ship by needs a date typed as yyyy-mm-dd, for example 2026-12-31.* (the boxes of Sort rules say the
  same), *Fill in both dates.*, *The first date is after the last date.* (Stats too). An export Excel holds open is said in
  the words of every screen.
- The grey **Reset** and **Export** say why; **Reset** has no other tooltip; the *Saved* head says what a press does, *Sort
  newest first*.
- Words: *All dates* (Stats too), *Item quantity* (was *Line quantity*, also in Sort rules' label order), *Searching: 12 of 31
  dates*, *1 order found so far* (was *1+ orders found*), *Remove* on a condition's **×**, *All PDFs of this date were deleted*
  (the panel too), *Open the input PDF. The output PDF was deleted* (Reminders too).

Passed on to the owner, not changed:

- *Viewed day*, from the owner's words in chat ([D-UI-3](../software-design/decisions/ui.md)): the list now ends with *All
  dates*, so *Viewed date* would match.
- *Display name* beside *Product name*; the CSV's *Variant*, *SKU*, *Read Time* and *Input Hash*; *SHA256*; the arrow that opens
  a card's details; **+ group**, the word of a label group.

Kept:

- *Cannot write …: Access is denied.*, with no way out: the cause may as well be a full disk.
- A shop's and a group's name on hover also when it is not cut: nothing in the front end knows whether a name is cut.
- *not*, the usual word of filters.

**Reminders.**

Changed, the agent's:

- The tooltips of the heads say what a press sorts by: *Sort by Order ID*, *Sort by print status, then date*, *Sort by date
  added* (was *Sort by created*, a word on no screen). The tick over the list is *Select all*.
- Notes typed for a reminder another copy deleted: *The notes were not saved: … is no longer in the list.*
- On every screen: a file of a newer version is *app.toml was saved by a newer version of the app. Update the app to open it.*,
  without its schema and line, and New batch's card then asks for no line to be fixed; the place of a mistake is *line 12,
  column 3* (was *col 3*).

Passed on to the owner, not changed:

- The date above the notes has no word; it may be taken for the last edit. Its tooltip could say *Added Tue, 29 Dec 2026*.

Kept:

- The tooltip with a shop's or a group's whole name also where the name is not cut: the shared part for cut names cuts in
  the middle and always has a tooltip.
- The line about the 7 days in read-only mode too.

**Stats.**

Changed, the agent's (on Summary too, where it has the same part):

- The figures: *1.6 units per order*, *Highest: 301 on Wed, 30 Dec*, and *Average orders per packing day* (was *Orders a
  day*): it leaves out the dates without orders, and a fresh reader of *Average orders per day* counted them in.
- *All dates*, as the screen counts dates; *Reading cancelled*: the reading stopped, not the screen; *Saving the PDF*.
- On a long span the chart's head says *each column is a week's total*, or a month's (was *a column a week*).
- The items' head is *Items*, in the Stats PDF too: *Units* over the numbers says what they count.
- Tooltips: the grey **Save to PDF** says why, and has none when it can be pressed. A head that sorts says *Sort*. The line
  under a figure has none, as it is never cut short.

Passed on to the owner, not changed:

- *212 contents*: someone new may not know that a content is one kind of order; *212 different orders* is one option.

Kept:

- *Order contents (orders per content)* and *212 contents · 1,284 orders*: the PDFs print the same head, and there no head
  over the rows' numbers says what they count.
- The head *Orders per day* over columns of a week: the words beside it say what a column is, and **Table** lists each date.

**Cleanup.**

Changed, the agent's:

- One word for the dates chosen, *selected* (was *ticked*); a month's box says *Select all* and *Unselect all*; the foot
  says the count once: *2 Sep – 26 Nov 2026: 40 of 58 dates selected*.
- The grey **Delete Output PDFs** and **Delete All PDFs** say why, and so does the setting in read-only mode.
- *Delete output PDFs of 40 dates?* without *Permanently*, as they are created again.
- A PDF left because it is open is told in whole sentences with its date and where to delete it, as the line also shows
  at the start and in Settings; the progress counts dates: *date 2 of 3 (Thu, 24 Dec 2026)*.
- The setting: **Disabled** and **Enabled**; the line under it holds in both, *When enabled, …*; one that could not be
  written says *The setting was not saved.* first.

Kept:

- An empty data folder shows the heads alone.

**Check data.**

Changed, the agent's:

- A date's result in known words: *No differences* (was *Matches its labels*), *1 unknown courier logo*, *2 warnings* (was
  *values to look at*), *Data in an older format*. A changed file sends to the Day screen *to see what is wrong*: that screen
  names the file and offers no choice, as *to decide what to do* had said.
- The lines under a date: *3 orders keep their saved courier*, *Its page no longer reads as a label*, *has extra spaces*, *not in
  the parse rules*, *in no output PDF*, *Saved in format 3.2. Fix updates it.*
- Messages: a PDF with another number of pages, a missing one with its date in the app's form, a damaged one without *Download
  it again*, as it is the stored file; *Not fixed, and nothing was changed.* then why, without *the check*, which is a button
  here. A file's name keeps its own letters at the start of a result.
- The grey buttons say why: *Not available while checking*, and **Check all** with no date *There are no saved dates yet*.
- **Name** (New batch's questions too): the box *Pattern*; *The logo was not saved: …*.

Passed on to the owner, not changed:

- The question before **Fix**, the owner's text: *PDF info* may read as file properties; the reviewer's *Saved order data will be
  updated from the input PDFs. Output PDFs will stay the same. Note: This may also break correct data.*

Kept:

- **I don't know** beside **Skip all**: two different answers.
- The place in *parser.toml, line 12, column 3*: the file is edited by hand.
- The path of a damaged PDF: it is where the file lies.

**Shops.**

Changed, the agent's:

- One fact, one line: *A shop is the sender's name on the label, or the sender's phone number when there is no name.* stands
  over the accounts and in an account's form alike.
- The refusals after **Save** start with *Not saved:* and use the form's words, one rule at a time (*an account name must be 1
  to 40 letters, digits, single spaces, - or _*); the name *No account* says what it is used for; an account or a shop another
  copy of the app changed meanwhile says to open Shops again. New batch's question about the accounts has the same words.
- *Saved orders will move to the new name.*; *Spaces are part of the separator: …*; the grey **×** of the only empty box is
  *Nothing to remove*.
- On every form: *The changes cannot be saved yet: a box is empty or wrong.*, and the grey **Save** is *Fill in or fix the boxes
  first*. In read-only mode **Edit**, **×**, **+ Add** and **Save** say that the data can only be viewed.
- On every screen: a panel's title has a tooltip only while it is cut short; a rules file that cannot be written says so once,
  in Windows' words, without the name of the temporary file.

Passed on to the owner, not changed:

- *Data tampering or disk corruption*: answered, above.

Kept:

- *Cannot use …config.toml: Access is denied.* without *Not saved*: one text for every file.
- *An account needs a name.* in red as soon as **+ New account** is pressed: a behaviour, not a text.

**Sort rules.**

Changed, the agent's:

- A rule is *Enabled*, *Can be picked for a new batch.*, or *Disabled*, *Cannot be picked for a new batch.* (was *On* and *Off*,
  and *New batch offers this rule*: it is picked on the Sort screen); its tab says *disabled*.
- One line for one thing: *An order goes into the first group it matches.*, *No filter: takes all other orders*, *Same as the
  rule: …*, *Copy this rule*, *Examples*, *All orders go into one PDF* (the Sort screen too). The line beside *Label order* is
  gone, as each group has its tick *Own label order*; the text of the file stands under *config.toml*.
- What is greyed says why: the switch and **Delete** of the only rule, or of the only enabled one, the switch in read-only mode,
  the arrow that would pass the group with no filter, **Boxes** and **Save** while a mistake stands in red.
- A mistake over the groups names the group, without a line of a file the boxes do not show: *Group B has no condition.*, *Two
  groups have the code X.*, *Group A: No courier has the ID "abc".* The file's text keeps the line and column. A typed filter's
  mistakes say what to type: *Type the text in quotes after name contains.*, *There is no field "colour".*

Passed on to the owner, not changed:

- **+ group**, **× group**: the box of conditions has the word of a label group (the reviewer: *+ condition group*).
- **Boxes** beside **Text** (the reviewer: *Form*).

Kept:

- *Move up* and *Move down* on the arrows greyed at the ends of the list: the place says why.

**Parse rules.**

Changed, the agent's:

- *Text before*, the words printed before an ID or a date, here and in **Add pattern** on New batch (was *Read after*, which
  three reviewers took for *read later*). The lines over the rows are whole sentences that name the boxes.
- Two lines that told how the program works are gone or shorter: over the couriers none, over the profiles *One for each label
  layout of a courier.*
- A refused **Save** names the box and the row: *Fill in Pattern for "Resi".* A logo or keyword two couriers have is told by the
  two profiles' names, without a line of a file never written: *The logo "…" is listed under both J&T Express · Default and SPX ·
  Hemat. Remove it from one of them.*
- A pattern the back end refuses says why again, also on New batch, as its box had shown it as right: look-ahead and
  look-behind in plain words, any other with the regex library's reason.
- Tooltips: the grey **Move to** says *Fill in a valid hash first*, the live one that the move is saved at once; the greyed rows
  say why in read-only mode; *Move up* and *Move down*, as on Sort rules.
- Deleting a profile with no logo no longer says that its logos will be asked about.

Passed on to the owner, not changed: the owner's.

- *Default*, a courier's first profile: the reviewer would keep it.

Kept:

- *no image at the top* in the keywords' line: a shop's strip counts too.
- The line beside *Example ID*, the only one that says what the box is for.

**Settings and the changelog page.**

Changed, the agent's:

- Lines that said a control again are out: under *Theme* and under *Changelog*.
- *Unknown settings* says once that they are kept and not used; each line is the file, the line and the setting.
- **Change**: Windows' window is titled *Choose the data folder*, and the question says *The data folder will change to …*
  (was *New folder: …*, which reads as Explorer's button).
- *Version support*'s last head is *Migrates from*, what it lists; *Built* has the date in the app's own form.
- Messages say what was not done first: *The theme was not saved.*, *The data folder was not changed.* A settings or
  rules file that cannot be written is named once, without the *.tmp* file; a folder or PDF that is gone *was not found*.
- The changelog's tag for a change that asks for a step is *Action needed* (was *To do*, which reads as work not done
  yet); its file keeps the word `To do`.

Passed on to the owner, not changed:

- The rows *Version* (the number beside the program's name again) and *PDFium*: out?

Kept:

- *Migration* on a version of the changelog: the mark the owner asked for, and the line under it says what it means.

**PDF viewer.**

Changed, the agent's:

- A PDF that is gone and cannot be created again is said first, *2-A Shoes x34.pdf is not in the data folder and could not be
  created again.*, then the reason; before, the reason stood alone and spoke of saving. On Day, Search, Reminders and Reprint alike.
- *Cannot open … with the default app.*, without Windows' reason, which is about Explorer and read as if the PDF were missing. A
  PDF Windows does not let the app read is *Cannot open …: Access is denied.*, for input and output PDFs.
- Shared by every screen: *this date was changed at the same time, by another copy of the app or outside it*, no longer day.toml's path; *All PDFs of this
  date were deleted, so the date can no longer be printed or changed.*

Kept:

- *the new file did not pass the check*, with the findings and no next step: none is known.
- The date is not in the message of a PDF that is gone: the row or card just pressed shows it.

**Start cards.**

Changed, the agent's:

- An interrupted migration has **Continue** (was **View**, which opened nothing): *Migrating the data of Mon, 23 Nov 2026
  was interrupted. Continue to complete the operation.*
- What was interrupted reads as a sentence: *Fixing the data of …*, *Marking a PDF of … as done or sent*, *Creating 2-A Shoes
  x34.pdf of …* without *again*; a fix says *Open Check data to complete the operation.*
- *1 PDF could not be checked and was left out. It will be created again when you open or print it.* (was *Make it again from
  the date*, which no control does).
- The older-format card: *1 date is in an older format*; **Details** says what will change, not what was *Added*, and names the
  old file kept.
- Why a file of a date cannot be read, in whole plain words that say which cell, row or batch and what to write: *the order_id
  cell is empty*, *batch 2 uses input PDF 3, which is not in this file*, *it belongs to another date, Tue, 29 Dec 2026*. *This
  version of the app* and *format*, not *this copy* and *schema*.
- Windows' reasons without *(os error 5)*.

Passed on to the owner, not changed:

- *Try again?* (the owner's) does not say what **No** does: the change is cancelled, the date is as before.
- *The data folder cannot be opened* offers read-only, but does not say how to fix it.

Kept:

- *as done or sent*: the change that was left does not hold which mark it was.
- *Some dates are in an older format* for two and more: the line under it has the number.

**Title bar and panel.**

Changed, the agent's:

- The question about changes not saved says what the name is: *Save the changes to the sort rule main?*
- *Search*, *Stats*, *Reminders* and *More* have no tooltip: it repeated the word on the button. The bar's look with icons alone went with
  it, as the window is never that narrow (1024 px at least).

Passed on to the owner, not changed: raised by the reviewer as hard words.

- *Data tampering or disk corruption*, the owner's: answered, above.
- *Migrating*

Kept:

- **⚠ damaged** without a tooltip: no step in the app puts such a date right, and a click opens the date, which names the file
  and why.

## Labels in place of orders

**What holds now.**

- *N labels* is the count on Day, Sort, Cleanup and Search, with the heads, the warnings that count labels and the courier
  questions: the owner's word. A label can hold two orders ([D-LABEL-37](../software-design/decisions/label.md)).
- The other Order ID stands under the main one, in Search and Reprint: accepted on pictures.
- *2 orders repeated*, *2 orders whose copies differ*, *12 orders saved in batch 1* and *also saved on the 7 dates before* keep *orders*: they
  say which Order IDs were met twice. Shown to the owner in the draft of look 1.
- Summary, Day summary and Stats: what was sold in *orders*, what is printed, packed and handed over in *labels*; *combined* on Inputs and on
  each batch's head, 0 when none is ([D-APP-76](../software-design/decisions/date-files.md)).

**Look 1** (2027-01-01). The owner's words, on a draft told as a table of counts: *"okay i wont read all text you sent, because the
terms you use are so confusing and doesnt make sense to ask"*; *"i think in the day page, N orders should just be renamed to N
labels"*; *"show which ui would be affected and needs layout adjustments"*. Why it was needed: the draft told what each count becomes
in place of showing the screens. Sent: five sheets, today over new, what differs in a violet box.

| What | Whose |
|---|---|
| *N labels* on the Day page: the head, each batch, each group | the owner's |
| *Labels* for the same number on Sort, Summary, Stats, Cleanup, Search and the summary PDFs | the agent's, asked (Q1) |
| Search: the other Order ID under the main one, the rest of the card's row beside the main one | the agent's |
| Reprint: the other Order ID under the main one; its line comes out of the room kept for the chips, so the foot stands still | the agent's |
| Reminders: no change of layout; the row shows the ID that was typed | the agent's |

The `ui-reviewer` found Reprint's foot pushed to the edge of the small window (put right), Reminders and the search by the other ID not
drawn (drawn), and made-up numbers that did not add up (put right). The `text-reviewer`'s changes, each with *labels* beside it on the
screen: *Save as a CSV file, one line per item* for **Export**'s tooltip, *No saved labels on these dates.*, *No saved label matches.*,
and the warnings that count labels, *3 labels with an unknown courier*. *2 orders repeated* and *also saved on the 7 dates before* keep
*orders*: they count Order IDs met twice. Left for the owner by the reviewers: nothing says which of the two IDs is the main one; *1612* in
the dates panel and Cleanup beside *1,612* in Stats; the loose dots in Sort's head line.
A fresh one read the texts no picture shows and would change none.

**Look 2** (2027-01-01), on the five sheets: *"everything is okay except for stats/summary. i find it weird to see them fully in terms of
labels"*; a message later *"but some part of stats/summary should use labels tho, since the it only make sense to do so. draft me the parts
that needs to change"*. Cause: words. The one word for every count, the agent's, fits where labels are printed and packed, and not where
the owner reads what was sold. Sent: three sheets, today over new, with *orders* for what was sold and *labels* for what is printed,
packed and handed over (the agent's rule). The `text-reviewer` said every part back right and found
the bracket of *Order contents (labels per content)* saying what its column head says: taken out. It left for the owner: nothing explains
129 orders beside 128 labels; the head *Hash* on Inputs is a developer's word.

Built with look 2's yes, in the program's own words, all the agent's:

| Before | After | Why |
|---|---|---|
| *3 orders with an unknown courier* and the other lines that count labels | *3 labels with an unknown courier* | Under a head that says *256 labels* |
| *1 order with a page that is not a label*, its table's head *Not a label* | *1 label with an unknown page after it*, *Unknown page* | *label … not a label* contradicts itself; where the page is was not said (the `text-reviewer`) |
| *Which courier delivers these 3 orders?* | *Which courier are these 3 labels for?* | The line pressed says *3 labels* (the `text-reviewer`) |
| *4 pages · 4 orders*, *matches 3 of 4 orders* on the questions | *4 pages · 4 labels*, *matches 3 of 4 labels* | The same |
| *Orders* over a group's contents and the input PDFs on Day and Sort | *Labels* | The group's row above says *88 labels* |

The `text-reviewer` would also write *2 labels repeated*, *2 labels whose copies differ* and *12 labels saved in batch 1*: passed on to the
owner, as the draft kept *orders* there.

**Look 4** (2027-01-01), on look 3's sheets: *"yes, but for safety to prevent misinterpretation from previous versions. maybe it needs a schema version
bump. i think its better to say combined. seeing orders and labels having the same number is such a noise. so if there are 2 orders in 1 label,
combined = 1, if no then 0. if 3 orders in 1 label, combined = 2. that will be easier to check"*. Cause: words; two numbers that are the same
on nearly every row. Built.

| What | Whose |
|---|---|
| *combined*, its count, the 0 when there is none | the owner's |
| *Combined* as a column after *Orders*, its 0 faint as *Left out*'s; *129 orders · 1 combined · 156 units* | the agent's |
| A file's line in the PDF says *0 combined* too, *43 orders · 0 combined* | the owner's *"if no then 0"*; the agent had left the 0 out there |
| On Day summary, a group's counts drawn as on its Day card, the digits under each other | the agent's: both reviewers of looks 3 and 4 found them out of line |

The `text-reviewer` read *combined* right everywhere. Passed on to the owner: *Hash*; *printed
15:50* in the PDF for when the summary was made; *contents* as a count; *The dates have not been read. Choose them again* without its reason;
the wording of five warnings. The `ui-reviewer` found the arrangement and
*Combined* to hold. It saw that a group's row said *22 contents* where *Order contents* said *15 contents* for
the same 27 labels: the row counted a content again each time the label order splits it, where the Day page counts it once. Put right, so
Day, Day summary and Order contents agree. The owner, 2027-01-01, of what is stored: *"i think it should be order_count and label_count. they are
the truths after all. then at ui combined will just subtract them"*: done, the screens the same. Left open by it: the pictures' made-up numbers differ between Stats and Day summary; *combined* on top of the page or on Stats, which nothing says there.

**Look 3** (2027-01-01), on the three sheets of look 2, sent again as the question had come without them (*"where is the sample/draft for
stats/summary?"*): *"i think at input, and header of each batch, also say how many orders. so i think day.toml and/or summary.toml needs to be
adjusted to keep order and label count, i forgot which files needs it"*. Cause: a count left out. Inputs and a batch are where the
platform's orders are compared with the packages, so one count there was not enough. Sent: Summary and Day summary with both, and the field
it needs in `summary.toml`.

| What | Whose |
|---|---|
| The number of orders on Inputs and on each batch's head | the owner's |
| *Orders* as a column before *Labels*; *129 orders · 128 labels · 156 units*, orders first as on top of the page | the agent's |
| *Header of each batch* read as the heads on Day summary; the Day page keeps *N labels*, the groups too | the agent's, said to the owner |

The `text-reviewer` found no fault and read *129 orders · 128 labels* right without an explanation. The `ui-reviewer` found the arrangement to hold.
Left for the owner by them: a grey *562 labels* under ORDERS on top; the dates panel's 562 without a word beside ORDERS 563; the
groups' numbers not lined up by digit; *Left out* does not say that it counts pages; *Hash*.

## A past day, told from today

**What holds now.**

- In the sidebar today stands on its own over the past dates, with its *today* chip and a row as large as the others.
  The open date is orange when it is today and grey when it is not, so a past date is not taken for today.
- The title's chip says how long ago the date is: grey where the date is only looked at, amber with the warning icon
  where a batch is made.
- The open date and the buttons over the screen stay in view while it scrolls.
- A sidebar row holds the longest date, its chip and a count of four digits beside the scroll bar. The room at the
  right of the count is the **⋯** menu's, and the owner is fine with it.
- Dropped: a grey bar behind the date; a strip *This is a past day* with **Go to today**; the whole window grey
  (*"ugly"*); *⚠ not today* as the chip's words; a wider sidebar, which broke the counts beside the date in the
  owner's window.

The owner's words (2026-12-24): *"i think overall its visually not really obvious if a day is a past day. suggest several
design improvements, starting from the least amount of change. my idea is that the sidebar color for today and other day
is made different. other days maybe a bit gray or dull when selected, then for today, the color saturation is higher.
then if its not good enough, maybe the header color might need adjustments too."*, then *"not only past day, but also
today, if there is any adjustments. or maybe a layout change might also be possible. think of several ideas"*. And *"i
just noticed that the top bar didnt stay on top when scrolled to the bottom. this needs to be adjusted"*.

- Built at once: the open date and the buttons over a day's screen stay in view while it scrolls, on Day, New batch, Sort
  and Summary, whose table heads now stop under them. With it, **Open folder** stays at the right when a batch's foot
  takes two lines.
- Drawn over the running front end, today and a past day each, none built: 1, the sidebar's open date grey, today's in a
  stronger colour; 2, with a chip beside the date, *today* or *2 days ago*; 3, 2 with a grey bar behind the date; 4, 2
  with a strip *This is a past day* and **Go to today**; 5, 2 with today on its own over the *Past days*; 6, 3 with the
  whole window grey; 7, the agent's pick, 3 and 5 together. Grey and not amber: a past day is looked at every day, and
  amber stays for what is wrong, as *not today* while a batch is made.

Look 1 (2026-12-24), on the seven drawings: *"today separated + today chip+ orange/gray selection for sidebar, N days ago
chip on title. whole window different color is ugly. but make the today's selection same as other dates, no oversized
today's chip"*, with the sidebar sketched: *Dates* and **Cleanup**, today's row with its chip and count, a small space,
*Past days* and the months under it; *"show me a preview first"*. So 2 and the sidebar of 5, with today's row as large as
the others and no grey bar. Drawn again in light and dark, with *yesterday* for one day ago (the agent's).

Look 2 (2026-12-24), on that preview: *"where is the not today chip preview? show me first"*, then, on *⚠ not today* and
*⚠ 2 days ago* drawn on New batch and Sort: *"i think just say N days ago with warning"*. Built in 0.12.0-alpha.5: amber
with the icon while a batch is made, grey where a date is only looked at. The agent's: Reprint's title has the same chip;
a date after today, which only a wrong clock makes, stands with today; today's count stays when its month is folded.

Look 3 (2026-12-28), on the running program (alpha.8): *"the today text is slightly cut. adjust the spacing. the number
is also a bit far from the side"*, with a picture; then, of the number, *"i see. if its for the hover menu then its
fine"*.

- Cause: hard data. A count of three digits beside the scroll bar left the date and its chip 5 px too few; the
  drawings had no scroll bar.
- The owner's: the chip whole, and the number where it was, as the room at its right is the **⋯** menu's. The agent's:
  the room comes from the panel's side margins, the row's gaps and the chip's own, enough for *Mon, 24 Sept* with 1612
  orders, the longest date and the highest count of the test data.
- Tried and dropped: a panel 15 px wider, which broke the counts beside the Day screen's date onto two lines at the
  owner's 1026 px window.

## The workflow checked for traps

The owner's words (2026-12-24): *"recheck for any other possible workflow problems/warnings"*, after a batch had gone into
a past day unnoticed. Read through the code by the agent and by a second one; each finding checked in the code, the
first shown by a failing test before it was fixed. Fixed in 0.12.0-alpha.5:

- **A new batch went into the date opened last**, not the one on screen: after **Open** in Search or Reminders on another
  date, New batch read for it and saved into it under a title that said today. The window now names its date.
- **Past midnight** the program still called yesterday today, and a new batch there asked nothing.
- A PDF dropped while labels were read was left out; another date opened during a read or an amend showed its result
  under the wrong date; files chosen and not read, a read batch at the window's **×**, and unsaved forms closed by `Esc`
  went without a question.
- An error stood at the top of the page only, out of sight once scrolled and behind Search, and never left; it is now a
  red bar over the title bar. A **Printed** tick that failed stayed ticked. Amend did not say that the printed labels are
  to be thrown away.

Tried in the running program in the cloud session (built for Linux, with the test labels): the file dialog, a read that
waits, **Save batch**, Search's **Open** on another date and then a new batch, which went into the date on screen, the
past-day question answered by Enter, Reprint's search and page, the error bar, and the window's × with a batch being
prepared (**Cancel** keeps it, **Discard** closes it) and without. It also showed *Nothing saved on this date yet.* in red
since alpha.4, a slip of the agent's, put right.

Asked, and not wanted: blocking a file that a batch of the 7 dates before read. The owner: *"no need. i'd keep days
separate. checking for another day is an optional feature (check past 7 days)"*
([D-UI-47](../software-design/decisions/ui-screens.md)).

## Day, New batch and Sort, small changes

Look 1 (2026-12-24), on the running program (0.12.0-alpha.3):

- *"for day page, no need to display N group pdfs beside the date. its useless."* Gone; the batches and orders stay.
- *"when reading, if there are any warnings, the page will stay there and user will need to press continue to move to
  the sort page. so i dont need to press back to see which pdf has problems and press continue again"*. Any line of
  the Warnings card holds the batch, as the owner's *any* says; only a read that found nothing goes on by itself.
- *"at sort page, at the top, just display N shops: shop names without order or whatever count that is. its confusing.
  also make the font bigger / normal"*. *3 shops: Toko Alfa · Toko Beta · Toko Gamma*, in the size of the page's other
  text. The agent's: A to Z in place of the most orders first, which nothing would explain any more, so a missing shop
  is seen at its place.

Look 2 (2026-12-24), before alpha.4 was built: *"on adding new batch to a previous day: improve the warning message. add
warning icons for warnings so we know there is something wrong. few days ago i accidentally ignore this warning without
realizing it"*, the title and line written by the owner, *"check other warnings too"*, then *"but dont make it too
dramatic okay. simple obvious not skimable warning is enough"*. The slip came from **Add** standing out and answering
Enter. Now a warning icon before the title, no button standing out and Enter answering **Cancel**, in every question that
deletes, throws away or goes to another day, and in the check before saving; an amber band over the title was drawn and
dropped at the owner's word. Checked and given the icon: *Problems* and *Warnings* of a read, a Day card's warnings,
errors and missing inputs, *not today*, a date's file changed or unreadable, a change that did not finish, a data folder
that does not open. Left without: **Amend**, **Fix** and **Change folder**, which lose nothing, and lines that have a mark
already (*⚠ missing*, *⚠* in the dates).

Seen on the pictures at the owner's window, 1026 × 700, and fixed: the marks on the read's file list stood over the
page counts and its file tags were cut off at the right; on the Day screen *Sepatu Hitam x1* broke onto two lines in
every row and the counts beside the date stood on two. The rows' counts now have room for three digits, not four, and
stand closer in a small window.

Look 3 (2026-12-31), on the running program: *"wait why is it when amending, then add files, then i select the same pdfs
again, it successfully enter the list? when creating a new batch, this is not possible."* An amend lists the data folder's
copies, so the downloads chosen again came in from another path, marked *Same file as file 1* and **Read labels** grey. Now the
same name and the same bytes are one file on both pages, listed once with nothing said, as a path chosen twice is. The agent's:
the same bytes under another name (*labels (1).pdf*) are still listed and marked, as that is a second download the owner may
take for new labels.

The bug review's three questions (2027-01-01, in chat, no picture), answered *"q1 q2 q3 yea"*:

- **A data folder moved or renamed** was made again, empty, without a word. Now the start's card *The data folder cannot be
  opened* names it. While the app runs, the agent's words: *…, so nothing was changed. Put it back or connect its drive, then try again.*
  The card then offered **Open in Read-only** on a folder with no data to view. Asked whether it offers **Choose another
  folder** in its place, the owner: *"q2 yes"* (2027-01-01). The agent's: its line, *was not found. If it was moved or renamed,
  choose it where it is now. If its drive is not connected, connect the drive and start the app again.*, and the title of
  Windows' own folder window, *Choose the data folder*, as Settings has it (was *Choose another folder*, at a first start too).
  The text reviewer: *another* may read as other data when the folder was only renamed (it would say *Choose the data
  folder*), and after connecting the drive there is no **Try again**; both passed on to the owner, neither built.
- **An order saved in two batches of a date** counts once on the day summary, from the newer batch. None of the owner's
  31,639 orders was ever saved so.
- **Save to PDF** on Stats and the Summary screen is grey while labels are read, in place of a dialog with no way out. The
  agent's words: *Wait until the labels are read*, as *Wait until the dates are read* beside it.

## Day, the pages of each PDF

The owner's words (2026-12-23): *"at the day page, also show the number of pages for each pdf"*. Drawn (the
agent's picks): a count of its own after a group PDF's orders, *48 pages*, worked out from the saved label
pages; in a small window it stands under the orders, since a third column there broke the group names onto
three lines. Nearly every label is one page (104 of 21,710 in the test data are two), so the two numbers
mostly match.

Look 1 (2026-12-23), on the pictures of the dev build: *"yes"* to building it. Built in 0.11.0-beta.3.

Look 2 (2026-12-24), in chat: *"i think for the page number at day view, just move it to the
reprint menu. it looks ugly"*. The count is off the group rows; [Reprint](#reprint) shows it, first beside the
name of the PDF picked, then at the owner's word in its list. With it, seen on the pictures: a row with *Sent 10:42* stood 5 px off the others, and
at 1093 × 580 *Sarung Tangan* broke onto two lines beside empty room in the counts' columns. Both fixed. Built in
0.12.0-alpha.2.

The reviewer's pass, SHOW. Asked for, and taken: a picture of a group whose pages differ (305 orders, 310
pages, the PDF's own count). Outside this change, passed to the owner and not changed: the panel's counts do
not line up, today's *0* standing further right; the tick stands before **Print** though it is pressed after;
**+ New batch** looks off on a date that is not today; *No warnings* reads the same on most batch feet.

## The shop typed, and Accounts as View / Edit

**What holds now.**

- In the shop question the shop is a box, so a name read wrong is put right there; before, there was no way to fix
  it. The label page stands beside it, so what to type is in sight.
- A shop is typed only as its labels print it. A phone finds only the labels that print no name, so it never takes a
  named shop's labels ([D-APP-75](../software-design/decisions/accounts.md)).
- Accounts are viewed and edited as Parse rules' couriers are, the owner's wish: a table under **View**; under
  **Edit** one account's form beside the list, **Save** writing that account alone and **Delete** asked at once.
- Dropped: every account typed in place in one table with one **Save** ([Item name
  separators](#item-name-separators)).
- Accepted on the pictures. With no answer yet, from the reviewer: in dark a **Save** that is off looks like one that
  is on; the panels are at full height with few rows; two shops of one account a letter apart; **Fix** far from its
  words.

Drawn on the dev build at the owner's *"let me see how you design a"* (2026-12-22), after a label with no shop
name: *"the parsed shop name is "an Kilat", which is wrong. the fix button asks for which account, but
actually the shop name is wrong in the first place. so there is no way to fix this now"*, *"we need a way to
manually enter this"*, *"or maybe shop detection from phone number might be possible, since shop's phone
number is fully exposed"* and *"i would like to see it like parse rules courier page. with view/edit mode"*.
"an Kilat" was a reading fault (`Pengirim` found inside the receiver's `Pengiriman Kilat`), fixed apart.

- The owner's: A of the two answers asked in chat (a shop only as its labels print it, the phone among them),
  shown to be seen before it is chosen; the Accounts tab as Parse rules' couriers, **View** / **Edit**.
- The agent's: the shop prompt's shop a box on the row, bold as the name stood, *Read as …* under it only while
  it differs, the refusal above the buttons; the Accounts table's shops as chips, as the couriers' profiles;
  one account's form beside the list, **Save** writing that account alone, **Delete** asked at once; the
  couriers table's look moved into `app.css` (`.view-table`) for both pages.

The reviewer's pass on the dev build, at 1920 × 1000, 1536 × 800 and 1093 × 580, light and dark:

- Fixed: the label not in sight while the shop is typed (its page now stands at the left, as in the
  courier question); a refusal that said what is wrong but not what to do (now *… is not on its labels: type
  the sender as the label prints it.*); *Which account are these orders for?* over one order (the title
  follows the count); the account's name bold in its box, unlike every other form; a shop another account
  lists said without the step (*Toko Beta lists this shop: take it off there first.*). Under it, one phone
  printed by several shops: a listed phone now finds only labels that print no name, so it never takes a
  named shop's labels to its account.
- Kept, as the label profile form: *Shops* a heading across the form with its boxes under it, and the typed
  **+ Add shop**; the sticky foot over the last line until it is scrolled to, as on Parse rules. Kept: the
  refusal above the buttons, as the dialog's other refusals, and the account list by account names.

Look 1 (2026-12-22), on the pictures of the dev build: *"sure"*. Built in 0.11.0-beta.2; the stored part, a
phone listed as a shop and a shop only as its labels print it, is
[D-APP-75](../software-design/decisions/accounts.md). The reviewer's notes outside the task were passed on as
they stood (a **Save** that is off looking like one that is on in dark; the Shops and Parse rules panels at
full height with few rows; two shops of one account a letter apart; **Fix** far from its words on one
problem line), with no answer yet.

## Item name separators

**What holds now.**

- The separators stand on the page **Shops**, tab *Item names*: they are how shops write names, neither the program's
  appearance nor parsing. The place was wrong twice, so it is what to judge first.
- **Shops** has a tab for each scope, as Parse rules: the owner reads one at a time.
- The spaces of a separator count, so that *1/2* is not cut. They are tinted between drawn quote marks, to be seen.
- The *Accounts* tab of looks 2 and 3 (one table typed in place, **Delete** waiting for **Save**) is replaced: [The
  shop typed](#the-shop-typed-and-accounts-as-view--edit) holds.
- Dropped: a box under *Theme* in Settings; a tab on Parse rules; accounts and separators under each other on one
  page.

New in 0.11 at the owner's *"i have another thing to add to settings. the item name separator, currently is |. i
want it at config.toml"* (2026-12-21). The need: *"some shops have / some use | so i want it to be
configurable"*, with the spaces, *"so 1/2 isnt mistaken as separator"*.

- The owner's: the key in `config.toml`, the spaces counted, `" | "` alone to begin with. The agent's: one box
  under *Theme* with the list as the file writes it, saved on leaving it; empty for whole names; a wrong text
  refused, nothing saved.
- The reviewer's pass: fixed, the line did not say how to write a second one, the example's spaces could not be
  seen in the app's type (now in the box's), a refused box looked like any other. *Whole names* stands in the
  empty box.
- Tried on the dev build over an open day summary: the names follow at once, both ways.

Look 1 (2026-12-21), on the pictures: *"its not proper to put it at appearance. do you even think what
appearance means? i think maybe just put it at parser. it fits more. but create a new section for that"*, then
*"do you get reviews from ui-reviewer? why do i still see sloppy mistakes"*.

- Cause: job. The agent put it beside *Theme* without asking where it belongs, and told the reviewer to judge
  the row only. From now on the reviewer judges the place first, with nothing said to be accepted.
- Changed: the tab *Item names* on Parse rules, a box each separator with **×**, **+ Add** and **Save**, as
  *Packing list*; the quote marks are drawn, not typed. The row in Settings is gone. The key stays in
  `config.toml`, the owner's word; whether it moves to `parser.toml` is asked.
- The reviewer's pass: fixed, the line said the rule without an example, the boxes had no name, no words for
  an empty list. Kept: the wide card and foot, as on every tab of the page.

Look 2 (2026-12-21), on the *Item names* tab: *"actually moving it to account also make sense. probably it should
be renamed to shop config or something. because its not really parsing, just shop naming convention. then i think
accounts ui can also be reworked/simplified for this"*.

- Cause: job, the same as at look 1: the place. How a shop writes its item names belongs with the shops.
- Drawn: one page, **Shops**. A table of the accounts, a row each with its name and shops typed in place, no
  tabs (4 accounts with 1 to 2 shops); under it *Item names*; one **Save** for the page. The agent's: the name
  *Shops*, one list of separators for every shop, the key staying in `config.toml` beside the accounts.
- The reviewer's pass: fixed, a rename without its line about the saved orders, both lines of explanation, two
  shops side by side in one width and stacked in the other, **Delete** far from its account. Not taken: the quote
  marks at the box's edges, which hide the space at the end.

Look 3 (2026-12-21), on the drawing: *"for shops, i want tabs for each scope instead of stacking everything below.
so like parse rules gets its own tabs inside it. one for accounts, one for items, for now"*.

- Cause: job. The agent put both parts under each other because both are short; the owner reads one scope at a
  time, as on Parse rules.
- Built: **Shops** with the tabs *Accounts* and *Item names*, each its own form with **Reset** and **Save**;
  *Item names* off Parse rules. The accounts are the drawing's table. The agent's: **Delete** waits for **Save**
  as every other change does, and the question comes there.
- The reviewer's pass: fixed, why **Save** is off could be out of sight (now in the foot), a wrong box had no red
  edge, a new row opened behind the foot, the rename's line broke in two, the separator's spaces were not told
  from its quote marks (now tinted), the line on *Item names* said four things. Not taken: **+ Add shop** at the
  account's first line, as it adds under the last shop; the panel's height and the gap at its right, which every
  page has.

Accepted on the pictures (2026-12-21): *"sure. build it"*. In alpha.14, [D-UI-55](../software-design/decisions/ui-screens.md).

## Reminders

**What holds now.**

- One table, *Order | Label | Notes*, three lines a row, the owner's own layout. Over it stand Search's box and the
  line that counts, so the page reads as the others do. **No word is added to it**: *Found*, *saved*, *created*,
  *ship by* and *2 items* were taken out.
- *Order*: the shop with no chip, the Order ID not bold, then the courier's chip and the tracking ID close together;
  both IDs in monospace. *Not found* stands in the shop's place.
- *Label*: the date with its weekday; the group's code and name close together; the page, also when the PDF is
  deleted, with a grey *Not printed* or green *Printed* chip and no check mark. *Looking until* and *Stopped looking*
  have their date on the line under.
- **Open**, **Delete** and **Details** stand one under another, each a word: a bare **×** or arrow was not clear.
- An order's items are folded. Opened, they are a framed table of their own, a step in, never on the row's columns
  (*"ugly and great waste of space"*).
- When a reminder was made is shown and sorts, to find stale ones; the line about the 7 days stays, so nobody is
  confused; several can be ticked and deleted at once.
- Dropped: a card for each reminder or each state; a list with the picked one at its right; rows of two lines; *3
  days ago* for a date; items with no box, in one frame with their reminder, or in a drawer across the table.
- Waits: the owner's look at what alpha.9 built. Left to the owner, not drawn: *Not found* told apart from a shop
  name, *Not printed* standing out from the other grey chips.

Drawn before anything was built, at *"show me the proposal. rework if its ugly"* (2026-12-21), from the
owner's plan: *"fill in an order ID, then add notes to it. if the order is found, then it shows the reminder
for that day. but reminders dont get removed automatically after its found. i prefer manual removal for now.
but just marked that the order is found ... if its found, i need to see where its saved at"*. The agent's
first drawing, with *Waiting* and a folded list of the saved ones, was dropped at these words, not shown.

- The owner's: Order ID and notes; *Found* or *Not found*, with where; only the owner deletes; shown on the
  day; `app.toml`; `found_date`; the delete setting moved there.
- The agent's: a page in the title bar after Stats; one table, Not found first; the place in one column
  (*Found Tue, 6 Oct 3-A p. 41*); a card on top of Sort; the line under its group PDF on the Day screen.

The reviewer's pass on the drawing: fixed, *Not found* too faint, date, group and page in three columns (now
one), two lines of the list lost after the save, no line drawn while it is edited.

Look 1 (2026-12-21), on the drawing: *"use found_date. then i think date only isnt enough. how will you know
which exact location the order is without more data? do you search at pages.csv or what?"*. Cause: words. The
page said only that the date is kept, not how the place is found from it; it now shows the order's line of
`pages.csv`. Then *"sure then. but if batch is reverted, will the reminder says not found again?"* (yes) and
*"build it after a9 is done"*. The read goes on to Sort without waiting for **Continue**: the agent's
pick, accepted with the drawing.

Built in alpha.10 from the drawing. The agent's choices in building it:

- Date, group and page stand under one another from line to line, the group's mark as wide on every line, as
  on Sort and Day. The *Order* column is wider than drawn: *Mon, 14 Dec 14-SH1 p. 289–290* ran into the notes.
- On the Day screen no rule stands between a group PDF's row and its reminders, so they read as one block.
- *… is already in the list.* is said when **Add** opens a listed line. The delete question's line is the
  agent's: *Its notes go with it. Saved labels are not changed.*

The reviewer's two passes on the built screens, at 1920 × 1000 and 1093 × 580, light and dark:

- Fixed: a listed order's line opened without a word; a refusal under *Notes*, though the Order ID was wrong
  (now under its box); the group's mark of another width on each line; the notes narrower than the room
  they had; *PDF deleted* close to the notes; a page pair of three digits close to the notes on Day; a
  delete question that was not true of a reminder not found.
- Kept, as in the accepted drawing: the column's head *Order*; *1-SH1* on the Sort card over a table that says
  *SH1*; no bell on that card's head; *PDF deleted* in the page's place; what was typed staying in the boxes
  when the order is listed already.
- Not taken, a rule the owner did not ask for: refusing an Order ID of an unusual length. Left: lines found on
  one date stand in the order they were added, not in the day's; the panel's right margin is wider than its
  left, on every such panel.

Look 2 (2026-12-21), on the built page of alpha.10: *"i also need create_time so i know when i made it. if its
already stale then i can just delete it"*; *"for found, no need to add Found text in front. its redundant and
takes space. for pdf which is deleted, still show page number. display must be consistent"*; *"add and open
button, same behavior as search"*; *"the ui looks a bit odd. it doesnt look the same like other uis. make ui
experience consistent"*; *"dont name the column order. ... name it Label or something"*; *"make create time,
order id, and the so called "order" column sortable"*; then *"add 7 day limit from creation date"* and *"also
add note that it search within 7 days, so users dont get confused"*.

- Cause: looks, and a wish. The page had loose boxes on the panel's background and a table of its own, where
  Search and Stats start with a white box, a bold line and cards or tables under it. The need: every page is
  read the same way, so nothing on this one has to be learned.
- Changed: the page is made of Search's parts, moved into shared ones (`OrderCards`, `OpenPrinted`), so the
  two cannot drift apart: the box on top, the line that counts, a card for each reminder, its notes across it.
  *Label* says the place in Search's words, its page also when the PDF was deleted; **Open** is Search's;
  *Created*, *Order ID* and *Label* sort. The Day screen says *page 5* too, no longer *p. 5*.
- The owner's: `create_time`, the 7 days, the note, *Label*, no *Found*. The agent's: *from creation date* read
  as the 7 days after it, the same limit on Sort and Day, the note's words and its place under the boxes; the
  first click on *Created* puts the oldest on top, to find the stale ones.
- The reviewer's pass: fixed, the ones not found in no order (now the newest made first), the cursor not in
  *Order ID* on opening, *Created* close to the label's date, a wide ×, a plain **Save**. Kept: the ones not
  found on top and in bold, as in the accepted drawing; an order listed already opens its card. Not taken, it
  adds a word to remember: a mark on a reminder whose 7 days are over.

Look 3 (2026-12-21), on alpha.11: *"also i want reminders view to be improved. now its not that ugly, but its
just not really the way i want to see it. i prefer using list view instead of cards"*, then *"design some
prototypes"*.

- Cause: looks. Cards fit Search, where each hit holds an order's contents; a reminder is a line or two, and
  the page is read down its columns.
- Drawn, nothing built until the owner picks: **A** one table, the notes in a column; **B** one list, the
  notes on a line of their own under each order; **C** one table in two parts, *Not found* and *Found*, where
  the notes of those not found take the empty Label column too. The same eight made-up reminders in each:
  no real ones are kept yet, so the notes' lengths are the agent's guess. The group names are as long as the
  real ones (7 to 16 letters).
- The reviewer's pass: fixed, *Created* between the page and its **Open** (now after *Order ID*), the pages
  in no column in B, bare **Edit** and ×, a faint *PDF deleted*, the parts' heads in C like rows, *not found*
  counted twice in C. Kept: at 1040 px wide the long note takes five lines in A.

Look 4 (2026-12-21), on the three drawings: *"maybe A but try with different date/datetime format. also try
with 2-row layout"*, drawn by the owner: created, Order ID and **Open** over found, label and ×, the notes a
field two lines tall beside both.

- Cause: looks. Drawn again: **A** and the owner's two rows (**D**), each with *21 Dec 09:12*,
  *2026-12-21 09:12* and *Today 09:12*, *3 days ago*. The found time is when the batch was saved: nothing new
  is stored.
- In D the notes are typed in place and saved on leaving the field, so **Edit** is gone, and a wrong Order ID
  is deleted and added again.
- The reviewer's pass: fixed, *Not found* under *Label* with an empty *Found*, × close to **Open**, a long
  note cut on a small screen, group names cut in A.

Look 5 (2026-12-21), on those: *"nah i dont like the N days ago. i think showing day (mon tue wed ..) is still
necessary, but maybe just the font makes it not aligned"*; *"for the label location, dont make the spacing too
far. its ugly. just make them stick together"*; *"since the button says open, maybe the x button should also
say delete"*.

- Cause: looks. **D** goes on: the weekday back, with day, date and time each at its own place in the normal
  font, a monospace one beside it to compare; the label's parts together; **Delete** as wide as **Open**.
- The reviewer's pass: fixed, the found dates out of line with the created ones, *Label* over a date (now
  *Found*, with *Label* under *Order ID*), *PDF deleted* wider than the buttons, the widest label close to the
  notes. Found by the agent: the two rows apart beside a long note.

The verdict (2026-12-21): *"normal font is better. i think the reminder layout is okay for now"*. Built from the
drawing. The agent's, in building it: Enter or leaving the notes saves them and `Esc` puts the saved ones back;
an order already listed gets the cursor in its notes; a wrong Order ID is deleted and added again, as there is
no **Edit**.

Look 6 (2026-12-25), on the built page of v0.12.0-alpha.6: *"then rework reminders view first. its a bit ugly
and not providing enough infos i need"*.

- Cause: information, and looks. A found order showed its ID and its page, not what is in it or whether it is
  printed.
- Drawn, nothing built. All the agent's picks: the note under its Order ID, across the row; under it the order's
  items as on every list of contents; shop, courier, tracking number and ship-by date beside the Order ID; on
  the left *Printed* or *Not printed* (the Printed tick of the Day screen), the page, the group's name, when it
  was saved and *created*; *looking until 1 Jan*, or *Stopped looking*; found and not printed on top, counted
  in the line. Nothing new is stored.
- The reviewer's pass: fixed, the order to act on stood fourth, the group's name gone, stopped looking too
  quiet, items running together, two kinds of notes box, the heads scrolling away. Not taken, a rule not asked
  for: the ship-by date in colour once it has passed.
- Counts: an order has 1 item line in 94 of 100, at most 6; product names are about 100 characters, at most
  178; 1,689 of 1,707 group PDFs are ticked Printed.

The verdict (2026-12-25): *"sure but with items remain collapsed. the batch text is a bit ugly"*, then *"then
there must be ability to select multiple reminders, for batch actions, which is only delete for now"*. Built in
alpha.7.

- The owner's: items folded; ticking several to delete them.
- The agent's: *batch text* read as the group and page, stacked on lines of their own in the drawing, now on one
  line as under Search's *Label*; a tick a line and one in the heads, Shift as on Cleanup; *2 selected*
  and **Delete** in the heads, which stay in view.

The reviewer's pass on the built page, FIX FIRST: fixed, the found date with no word and on a line of its own
(now *found …* beside the printed state, a line less a row), *stopped looking* counted as *not found*, the
ticked lines' **Delete** right above one line's **Delete** (now beside *Order ID*), two forms of a date, a bare
*Unknown* (*Unknown courier*), the ticks low. Kept: the two sort heads over the left column, **Total** as
Search words it, the items reaching under the buttons. Not taken, a mark or a rule not asked for: the ship-by
date in colour once it has passed, *stopped looking* above the ones still looked for.

Look 7 (2026-12-26), on the built page of alpha.8: *"yes the ui indeed is weird, but i have no time to properly
think about the layout. so design several better layouts, then ill review."*

- Cause: looks. Two heads (*Found*, *Created*) stood over one stacked column, the list was not in the order its
  arrow said, and the count line left the printed ones out.
- Drawn over the running program, nothing built; the same seven made-up reminders in each (none are kept in
  production yet). **A**: a card for each state (*Not printed*, *Not found*, *Stopped looking*, *Printed*), no
  sort heads. **B**: one table, one thing a column, every head over its own data. **C**: a short list at the left,
  the one picked open at the right. All three keep the box on top, the items folded in A and B, the ticks.
- What each gives up: A, the sorting by *Order ID* and *Created* asked in Look 2 (there to find stale ones, which
  *Stopped looking* now holds together); C, the items and notes of several orders at once.
- The reviewer's pass: B first, then A, then C. Fixed: the found date with no word, four-line rows, *created*
  without a time, the ticked count scrolling away, *Stopped* against *Stopped looking*, no tick for one kind. Not
  taken, not asked for: a ship-by date in colour once passed.

Look 8 (2026-12-26), on the Look 7 drawings: *"i think the row one, but the columns are: Create Time | Order |
Label | Notes. which status will be merged into label column, if label is not found yet. show me the preview
again"*.

- Cause: information and order: the status had a column of its own beside the label it belongs to.
- The owner's: drawing **B**; the four columns in that order; the status inside *Label*.
- The agent's: in *Label*, the status, then *saved* and the date as the link, then the code, group and pages; a
  label not found says *looking until* or *not found by* there. The items fold under the order and open across
  to *Notes*. The count line and the heads stay in view. The list stays sorted by *Label*.
- The reviewer's pass: the fold stood under *Notes*; the saved place was split and read *found*. Fixed, and
  drawn: the fold open, 25 rows scrolled. Not taken: a single item shown unfolded (the owner asked for folded).
  Drawn only; nothing is built.

Look 9 (2026-12-26), on the Look 8 drawing: *"it still looks ugly. how about: Order | Label | Notes / order:
<shop name> <order id>; <courier> <tracking id> / label: <datetime>; <group code> <group name> page <N> / notes:
<create date>; <notes> / side: open button; delete button; details toggle"*.

- Cause: the arrangement: rows of three and four uneven lines. The third look at this table, so it was not right
  in two.
- The owner's: the three columns, the two lines of each, and the three things at the side. No other arrangements
  drawn, since the owner gave one.
- The agent's: the ticks kept; the shop and courier in their own column so every Order ID starts at one edge; the
  state (*Not printed*, *Printed*, *Not found*, *Stopped looking*) first on the label's first line, then *saved*
  and the date; *ship by* moved into the details; the item count under the arrow only when there is more than one;
  *Open* over *Delete* in a small window.
- The reviewer's pass: the state stood in two places; the date read as when it was printed; ticks and buttons sat
  in the middle of tall rows. Fixed. Not taken: the Order ID before the shop, which would close the gap on an
  order not found but is not the owner's order.
  Drawn only; nothing is built.

Look 10 (2026-12-27), on the Look 9 drawing: *"as expected, your ui drawing is ugly again. make it exactly like
the one i said before. no extra words"*; no extra spacing between shop name and Order ID, or courier and tracking
ID; *"print/not printed should just be a chip at the right side of date. no checkmark"*, gray and green; *"does the
reminder still says reprint?"*; *"no created <datetime>. only <datetime> on notes"*; *"Looking until"*.

- Cause: the drawing: words of the agent's and of the reviewer's added to the owner's layout (*saved*, *created*,
  *ship by*, *2 items*), and the shop given its own column, against *"<shop name> <order id>"* as one line.
- The owner's: all of the look. The words are gone, each pair stands one space apart, the state of a found label
  is a chip after the date, and each line starts with a capital.
- The agent's: *PDF deleted* in Open's place is a greyed **Open** with those words on hover; the count line is the
  app's own, without *printed*; the Order column fits a 20-character shop name, the usual one in the data; *ship
  by* is shown nowhere, since the layout has no place for it.
- *Reprint*: Reminders says it nowhere (the app's texts, the drawing, the design).
- The reviewer's pass: two spaces before the page number; Open and Delete nearly touching; two sizes of date on a
  line; names shorter than the real shop names. Fixed.
  Drawn only; nothing is built.

Look 11 (2026-12-27), on the Look 10 drawing: *"i think it's still ugly. try 3 row layout for order. shop name;
order id, courier+tracking id. if not found, then replace the shop name with not found. no bold order id. it looks
ugly. label: date; group; page + printed/not then buttons will also stack, not spread sideways"*.

- Cause: the arrangement: two long lines a row spread sideways, with a wide Order column and a bold ID.
- The owner's: the three lines of *Order* and of *Label*, *Not found* in the shop's place, the Order ID not bold,
  **Open**, **Delete** and the fold one under another. Sent three times back, but no other arrangements are drawn,
  since the owner gave one.
- The agent's: a label not found has *Looking until* or *Stopped looking* and its date in *Label*, and *not found
  by* is gone, since *Not found* stands at the left; on a row not found **Delete** stands where it does on the
  others, so it is never where **Open** is.
- The reviewer's pass: *page* without its capital; *2 not found* over three rows that say *Not found* (now *2
  still looking*, the app's own line reworded); *Stopped looking* split from its date; two ticked rows running
  together in the dark. Fixed. Not drawn, the owner's to decide: *Not found* told apart from a shop name, the
  printed counted, the printed on top.
  Drawn only; nothing is built.

Look 12 (2026-12-28), on the Look 11 drawing, with a picture of a shop chip and Order ID over a courier chip and
tracking number: *"try to make it like this for 2 rows and 3 rows. i want to compare"*; then *"also, are ids using
monospace fonts? if no, try it too"*.

- Cause: looks, and a choice the owner wants to see side by side.
- The owner's: the chips of the picture (the sister app's order cards), both heights, and the monospace try.
- The agent's: 2 lines is the picture's two lines with the Look 10 *Label* (chip after the date) and the fold arrow
  beside **Open** and **Delete**, since three do not fit under one another in two lines; 3 lines is Look 11's with
  the chips. The shop chip holds the whole shop name. The IDs are in the app's own font, monospace only as the try.
- The reviewer's pass: the courier chip fainter than in the picture, no ticked found row drawn, a long list that
  showed only rows not found, and *Label* tight for a three-digit page pair. Fixed. The real shop names are
  narrower in the chip than the made-up one. Not drawn, the owner's to decide: the short shop name in the chip
  (the app keeps none), *Not printed* standing out from the other grey chips.
  Drawn only; nothing is built.

Look 13 (2026-12-28), on the Look 12 drawings: *"i definitely want chips on the courier and use monospace fonts. but
for shop name, try without chip. draw on 2 and 3 rows"*.

- Cause: looks. With the shop in a chip, a long shop name made a box heavier than the Order ID beside it (the
  agent's reading).
- The owner's: the courier's chip; the Order ID and tracking number in monospace; the shop name without a chip.
- The agent's: the shop's icon went with its chip; the shop name is in the muted colour, as under Search's heads.
- No reviewer's pass: two parts changed as named on a drawing it had read.
  Drawn only; nothing is built.

Look 14 (2026-12-28), on the Look 13 drawings: *"without chip is better on 3 lines, with chip is better on 2
lines. try to draw both with small windowed layout. i want to see the ui if window/space is small"*.

- Cause: information: the drawings had not shown what a small window does to them.
- The owner's: the shop in a chip on 2 lines and without one on 3; a look at both in a small window.
- The agent's: drawn at the smallest window the app allows (1024 by 640) and at 1093 by 580. Under 1200 wide the
  columns stand closer; on 2 lines *Label* holds a 16-letter group name and a three-digit page pair whole, and
  *Notes* takes what is left.
- The reviewer's pass: that group name cut on 2 lines; pictures of the two not taken at the same place; made-up
  orders sharing one page; product names shorter than the real ones. Fixed. Not drawn, the owner's to decide: the
  printed ones counted, the add box's height in a small window.
  Drawn only; nothing is built.

Look 15 (2026-12-28), on the Look 14 drawings: *"for the collapse button, add the text "details". just plain v
button is not really clear"*; *"i choose 3 lines."*; *"and also for looking and stop looking, try to adjust the
layout. since the text is quite long in both case"*.

- Cause: words (a bare arrow), and two long lines in *Label*.
- The owner's: 3 lines, so no shop chip; the courier's chip and the monospace IDs as chosen before; *Details*.
- The agent's: *Looking until* and *Stopped looking* with the date on the line under, the two alike; *Details*
  with a capital, as **Open** and **Delete**.

Built from the drawings, in the source; no exe yet. The agent's, in building it: *Notes* sorts by when each was
added, so look 2's sort by create time stays; *ship by*, which the drawings had left out since look 10, is now
shown nowhere; the notes box and *Unknown courier* are the app's own. No reviewer's pass: the two changes are the
owner's words on a drawing it had read.

Look 16 (2026-12-28), on the built rows with **Details** open: *"is this item table layout borrowed from
search?"*, then *"im considering to add headers. i dont know why it doesnt look as good as it is in search. try to
show me the design. ill compare"*.

- Cause: the same list as Search's, drawn in a shaded box inside a table row: its SKU chips vanish on the box,
  and it starts partway across, on no column.
- Drawn to compare, nothing built, beside Search's: (1) a line in place of the box, no heads, (2) the same with
  heads *Qty*, *Item*, *Variant*, *SKU* (the Day screen's words but *Qty*), (3) heads inside the box, (4) a line and
  heads, the items on the table's own columns, where names wrap the most. All the agent's; the agent's pick is (1):
  an order has one item line in 94 of 100, so heads mostly stand over a single line.
- Reviewer, before the owner saw them: the line under a reminder fainter than between two, the four heads alike,
  *Qty* inside the table's edge, the box added without heads to the comparison, a closed reminder between open ones,
  the longest name drawn.

Look 17 (2026-12-28), on the Look 16 drawings: *"no box is ugly and hard to visually separate it from the other
components. following reminder table's column boundary is a disaster. show me the proper options"*.

- Cause: looks. The items need a place of their own; the drawings had taken it away or tied it to the row's
  columns. The agent had not reached for the rule Sort and Day already gave ([UI rules](ui-rules.md#small-parts):
  a list opened under a row is a table of its own).
- The owner's: a box; columns of its own.
- Drawn, nothing built, each with heads *Item*, *Variant*, *SKU* and no head over the quantity, as Sort and Day:
  **A** a framed table under the reminder, a step in; **B** the opened reminder and its table in one frame; **C** a
  darker drawer across the whole table. All the agent's; the agent's pick is A.
- Reviewer, before the owner saw them: C's drawer too like the rows in dark and its quantity nearly on the row's
  columns; B's frame too loud and its row moving; one SKU chip in all three; A's head faint in dark; a ticked
  opened reminder drawn. All made.

The verdict (2026-12-28): *"option A is obviously the choice. B is not good and C is so ugly"*, with *"i often
find that following parent's column boundary for data significantly different from the parent's data as ugly and
great waste of space, simply disastrous"*.

Built in alpha.9. The agent's, in building it: the table is `ItemTable`, with the item lines Sort and Day draw;
Search's list is unchanged.

Looking back (2026-12-30), the owner's words on this rework: *"given 3 ui options, only 1 is not a slop. so
basically its not really a choice, just selecting which one is not a slop"*; *"so far the most ui slop is at
reminder after ui-reviewer is here"*; *"ui samples are real samples not partially slop"*, or *"users wouldnt like
it and sack the app instead"*.

- Cause: options drawn to fill the number three, at Look 7 and at Look 17, each time beside the one the agent would
  pick; and a reviewer that fixed small parts of every option and every drawing, and never said that an option was
  not worth showing or that a whole drawing was at fault (looks 8 to 11 came back for the whole of it).
- Changed, with the owner's yes: every option shown is a real sample, and three is never a number to fill
  ([UI rules](ui-rules.md#few-looks)); the `ui-reviewer` weighs the whole before the parts, and says of each
  option whether the owner could pick it.
- Checked on the drawings of this entry still on disk. Of Look 7's three it kept **B** alone, the one the owner
  picked, where the reviewer before ranked all three and fixed small parts of each. The Look 8 drawing it sent
  back for its uneven rows, with two even lines a row in their place, close to what the owner typed at Look 9. The
  2 and 3 lines of looks 13 and 14 it let stand. Not caught, by its own rule: a layout the owner typed and found
  ugly once drawn (the Look 10 drawing), which is drawn as typed.

## Parse rules set in full

**What holds now.**

- Everything the parse rules hold can be filled in within the app, in a way that needs no guessing: the owner's need.
- **Move to** on a logo's row acts at once, after asking about unsaved changes: it changes two profiles, a form saves
  one.
- **Save** of a form in the read's questions reads the label with the new rule first, and refuses a rule that reads
  nothing, saying which part is wrong.
- The line before that **Save** says where it will write, *Save writes it into Parse rules: …*. *Saved in …* read as
  done.
- A warning that a parse rule puts right says so in one line under its opened table. As a column it was wide and
  pushed the file name into two lines.
- Dropped: a **Change** in the courier question. The owner chose the logos' pictures on Parse rules, not built until
  their schema is agreed; until then a logo shows by its hash.
- Waits: the owner's look.

Built 2026-12-18 at the owner's word, "everything settings must be possible to fill in within the app
itself, with a sensible way, dont make it unintuitive", and the answer "q4 yes" to the nine gaps
([D-UI-53](../software-design/decisions/ui-screens.md)). Where each part went, all the agent's:

- **Move to** is a choice on each logo's row, between the description and **×**, on a profile and on *Not
  couriers*: a logo answered wrongly is put right in one choice, where its hash and note already stand.
- The **Example ID** box stands under a pattern's rows, named before it, its verdict after it, never saved.
- *Read after* stands before *Form* in **Add form** and **Change form**, the order Parse rules' rows have.
- The two new warnings' fix stands as one line under the opened table, not in a column: a column of the
  same sentence on every line was wide and pushed the file name into two lines.

The logo pictures ([D-APP-70](../software-design/decisions/app.md)): asked to draw both ways first ("q3 try to
draw the ui first. i want to see"), the agent drew (a) **Change** in the courier question with nothing
stored and (b) the pictures on Parse rules, a column of tiles beside the keywords and a picture on each
logo row while editing. The owner chose (b): "saving icons is way nicer tho. its superior in many ways".
Not built until the pictures' schema is agreed.

Found in the agent's own look before the reviewer: *J&T Express · Default* broke at its dot on a narrow
window (now kept on one line); the example box lost its only name, the placeholder, once an ID was in it;
the list beside *Not couriers* drew its divider with nothing above it on empty parse rules.

The reviewer's pass, at 1920 × 1000 and 1093 × 580, light and dark, on the bundled rules and on empty rules:

- Fixed: *Read after* was never checked against the page, so **Save** could keep a rule that reads nothing:
  **Save** now reads the label with the new rule first and refuses in a line. Both questions say where
  **Save** writes in one short line, the profile's name never broken;
  the *Read after* hint no longer repeats its placeholder. The warning tables' pages stand under *Pages*, in
  one place in every table; the two hints are written as steps. *Couriers* in the empty table's line opens
  that tab. The example row stands on the rule rows' columns.
- Kept: **Move to** acts at once, as **Delete** does, after asking about unsaved changes (the agent's: a move
  changes two profiles, a form saves one). Logos shown by their hash, and **+ Add** by hash, wait for the
  pictures (D-APP-70). The list beside a form scrolling on its own, the questions' two rows of buttons, the
  *Not couriers* words and count: as approved before, not touched here. A button from a warning to Parse
  rules: for the questions the owner chose a line over a button (D-UI-52).

The reviewer's second pass, on the redrawn parts:

- Fixed: the pages column ran into the file name where a span's style also hit the column. A refused
  **Save** says which is wrong (the words not printed, or no ID after them), in place of the *Fits* line
  that said yes beside it. The line before **Save** read as done (*Saved in…*): now *Save writes it into
  Parse rules: …*. The *Read after* hint says again that empty reads anywhere, since the placeholder goes
  once words are typed. The example names no row number, which the rows do not show: the fitting pattern's
  box is shaded. A description too long for its box ends in … and shows whole on hover, in the logos too.
- Kept: *no area read* points nowhere, since no parse rule reads the area; the other warnings are not
  rule faults. The Parse rules panel's list and form scrolling apart: as approved before.

## Search and Day without reprints

Taken out 2026-12-18 at the owner's word ([D-APP-69](../software-design/decisions/app-features.md#d-app-69--no-reprints)):
*"i dont need the reprint feature. i can just directly print it after searching and opening it."* Search
lost each card's tick, **Select all**, the bar with **Reprint** and the *Reprinted* mark; the Day screen lost
its *Reprints* card. The card's columns close up: the shop first, under *Order*. An order of a date whose PDFs
were cleaned up says *PDF deleted* in grey where **Open** would be, as the Day screen does, its tooltip
*All PDFs deleted*.

The reviewer's pass, at 1093 × 580 and 1920 × 1000, 240 orders over 8 dates, one date cleaned up:

- Fixed: the archive icon first put where **Open** was said nothing; now the Day screen's words.
- Kept, as the owner's design and not touched by taking reprints out: the first boxes and the conditions
  ([D-UI-36](../software-design/decisions/ui-screens.md)), cards under heads (D-UI-16), *210+ orders found*
  while a search reads (D-UI-24), the details with the input's short hash, the group name and page moving to
  the details on a narrow window. Not built, as features not asked for: **Print** on each row (the owner's
  words: "i can just directly print it after searching and opening it"), the form fixed while the list
  scrolls.

Found while taking the guide's pictures again: the read's *3 repeated copies left out* opened a table of one
row, as the table left out an order still waiting for its pick that the count counted. The table now lists
what the count counts, as the Sort screen and the Day card do (the agent's: a count and its table agree).

## The logo question

**What holds now.**

- It is laid out as the read's other questions: the label page at the left, the couriers on lines of their own, **New
  courier** and **Not a courier** a group apart. With three couriers or more the answers were one heap.
- Every logo is scaled into one box size, so the buttons stand still while the owner presses through many.
- A box is drawn round the logo on the page, and the courier question names both couriers when two logos disagree:
  the owner's *"q1 both"*.
- An answer for this batch only says that Parse rules remember it for good, the owner's wish.
- Not built, as not asked for: a courier suggested from the tracking ID, *Fits 329 of 329 pages*, a way back to the
  logo before, a zoomed strip of the label.
- Waits: the owner's look. Q3 below is answered in [D-APP-70](../software-design/decisions/app.md): the courier
  question gets a box round each logo on the page, not built yet.

Reworked 2026-12-18 from a walk the owner asked for: *"test if parser is blank, how pleasant/unpleasant the
experience is to slowly populate"*. Nine batches were read from empty parse rules, a few new couriers in the
first ones and one at a time later. What the walk found in this dialog, and what changed (the agent's):

- With three couriers or more the answers wrapped into one heap: **Close** alone on a line, then **I don't
  know** among the couriers; with six to eight the dialog scrolled at 1536 × 800, and **New courier** put its
  form under the label page, out of view. Now it is laid out as the read questions: the label page on the
  left, the couriers on lines of their own, **New courier** and **Not a courier** a group apart, and **I don't
  know**, the count and **Close** in the questions' foot.
- A logo that only an answer's read brought up showed its hash, no picture: it is drawn now.
- The separator of *Logo 4 of 4 ·1 page* was wrong; the count went to the foot.

The reviewer's pass, at 1093 × 580 to 1920 × 1080, with sixteen couriers, long names among them:

- Fixed: the buttons moved with each logo's height, so pressing through ten logos landed on the wrong
  courier (now the logo is scaled into one box size); **New courier** and **Not a courier** read as two more
  couriers (now a group's gap above them, on the courier question too).
- Kept: the Courier ID field of the form (the owner's, [D-UI-48](../software-design/decisions/ui-screens.md));
  *I don't know* and *Logo 1 of 3* (the design's words). Not built, as features not asked for: a courier
  suggested from the tracking ID, *Fits 329 of 329 pages*, a box drawn round the logo on the page, going
  back to the logo before.

The walk's two questions to the owner, answered 2026-12-18 (not a look: nothing had been shown):

- *"q1 both"* ([D-UI-51](../software-design/decisions/ui-screens.md)): the box round the logo on the page,
  and the courier question naming both couriers when two logos disagree. The box is drawn into the page
  picture, in the accent, a little clear of the logo (the agent's: a box laid over it in the screen would
  drift, as the page is fitted into its frame).
- *"there should be a text where it says to permanently remember rules, change parse rules"*
  ([D-UI-52](../software-design/decisions/ui-screens.md)): the line under a batch-only answer says so; the
  wording is the agent's.

The reviewer's pass on both, at 1093 × 580 and 1920 × 1080, light and dark:

- Fixed: the box was thin where the page is shown at about half its size; it is drawn thicker and a little
  further from the logo.
- Q3, the courier question names the couriers of two logos but shows neither picture, is answered in
  [D-APP-70](../software-design/decisions/app.md): a box round each logo on the page, not built yet.
- Kept: the couriers a clue names in bold (the design's), the couriers in the order they were added (the
  code's), *I don't know* and *Skip* (the design's words). Not built, as features not asked for: **Back**
  in the logo question, its file and page line, a zoomed strip of the label's top.

## The Sort screen, simplified

**What holds now.**

- For daily use the screen only picks a rule and unticks groups; every other change is made on Sort rules, through
  **Edit**.
- A group's filter is not shown: the owner's are long and ugly there. Product names are never in monospace.
- A group's contents are the Summary's own table, SKU too, in a frame set in one small step from the group's code, so
  it reads as a part of the group. The Day card has the same.
- The contents never take the row's columns, nor the row theirs: the row is about a group, the list about items
  (*"why do you have to force align the contents"*). The row keeps *Group, Orders, Contents, File name*.
- Dropped: a content as one string; the list on a grey band in the heads' colour; the list on the row's columns; the
  row's columns moved to make room for it; every group a card; the four other indents.
- Waits: the owner's look at what alpha.13 built.

Reworked 2026-12-18 ([D-UI-50](../software-design/decisions/ui-screens.md)) from the owner's words, not a look
at something shown: *"its useless and ugly for daily use"*; the owner chose *Rule pick + untick only*. Moving,
**Add Group**, the file name boxes and the label orders went; **Edit** stands beside the rule (the agent's).

The reviewer's pass, on a rule of five groups (one empty, one unticked) and long contents:

- Fixed: the ▸ alone at the far right, 600 px from what it opens (now the contents count is the fold,
  *12 ▸*); a content's orders as *1 order* under the Contents head (now a bare number under Orders); a
  content with no item showed nothing (now *No packing list*); mono type and tall rows in the contents
  (now the table's type, tight rows); a filter wrapping to four lines at 1093 (now one line, cut, whole on
  hover, since gone: look 1); an empty group's *0 orders — no PDF* in the file name column (now *0* under
  Orders, *No PDF*).
- Kept: the word *Use* (the owner's); the two cards open under the groups (the foot stays in view); no
  label order line (the owner dropped it with its **Change**; **Edit** shows it on Sort rules).

**Look 1** (2026-12-18, the owner's words): *"no need to show
the filter text. mine is long. its ugly when displayed"*. Needed because a filter is the rule's working, long
and technical, on a screen that only checks counts. Changed: the line under each group's name is gone, and
the plan row no longer carries the filter. In the same round: *"and dont use monospace font for product names.
its ugly and inconsistent with other uis"*: the contents list had already left mono in this rework; no other
screen sets a product name in mono (the rest of mono is hashes, patterns and SKU chips). Both written into
[ui-rules.md](ui-rules.md#small-parts).

**Look 2** (2026-12-21, on alpha.8): *"the ui of sort page needs improvement. the list of order contents is
ugly. improve it. see other views for reference"*. Cause: looks. The contents were one string a line,
*Sepatu Standar Samping Motor — Hitam ×1*, in the table's own cells: the quantity at a ragged end, name and variation
run together, while Stats and Search already set the same thing in columns. Counted first: half the
groups have 1 content, 1 in 10 has 10 or more, the most is 72; nearly every content is 1 item, at most 4;
names of 16 letters at the middle, 60 at 1 in 10, 128 at most.

What changed in alpha.9 (the agent's picks): quantity, name and variation in columns, a ruled row a content
in printing order, no heads to sort by, on a band under the group from the names' edge, its orders in bold
under the group's own, so a part stands under its total. The item lines are one part with Stats and Summary
(`ItemLines`), the list one part with the Day card's (`ContentRuns`), which showed the same strings. The
group's own count is bold, the code chips are one width so the names start at one edge, and the file name's
column is narrower, its room given to the item names.

The ui-reviewer's first pass, taken: a name that wrapped on a wide screen beside an empty strip (the file
column's room); in a small window, where the list takes the whole card, each number says *orders*; the
group's count no lighter than its parts. Second pass, SHOW. Not taken: the contents' orders in normal weight
(Stats and Search, the owner's reference, have them bold). For the rest of the screen the reviewer named, and
nothing was changed: a shop's count reads as part of its name; 911 pages beside 906 orders with no word why;
the file name repeats the row and could be greyer; loose dots in the head line.

**What to learn.** The same thing on a new screen starts from the part the other screens show it with.

**Look 3** (2026-12-21, on alpha.11): *"the order contents are not properly aligned in sort page. looks like the
list itself is glitching to the right"*. Cause: looks, the list's second time back, so the ground under it was
looked at first. The list was a table of its own with its own columns, laid under the group's row: the names
began 44 px right of the group names, the quantities under nothing, and in a window under about 1190 px the
orders left the *Orders* column for the card's right end.

What changed in alpha.12: the list has no columns of its own any more. It takes the row's: quantities under the
code, names under the name, orders under *Orders*, at every width. The Day card's list had the same fault and
has the same fix. Measured: both edges fall on the group's own to a tenth of a pixel.

The reviewer's pass: fixed, long names wrapping beside a half-empty variation (the name has two thirds of the
room now), the quantity 5 px short of the code's edge (the gap after the code is the Day card's).

Before it was built, of the grey under the list (2026-12-21, still on alpha.11): *"is the color the same as the
header? it looks ugly"*. It was: the same token, so each open list looked like one more head. Changed in the
same build: no shade, and no line between a group and its contents; the group's name is bold as on the Day
card, and the contents' orders are plain, which takes over telling the two apart (it was the shade's job). The
reviewer's second pass, taken: the Day card's number of orders in bold as on Sort.

Of the Sort page, still before the build (2026-12-21): *"at sort view, it looks like the full width isnt
utilized"*. Cause: looks, and the ground under the list again: *Contents* and *File name* stood after *Orders*,
so a list ending under *Orders* left 350 px of the card empty while its long names wrapped. Changed: the
columns are *Group · File name · Contents · Orders*, *File name* a third of the card, so the variations stand
under the file names and the list has the card's width. At 1920 the longest name stands on one line, in a
small window on two. Drawn beside it as pictures: the old columns with the variations after the orders, and
the list over the whole card with its orders at the card's end. The reviewer's third pass, SHOW: every name
wraps at the variations' edge, with a variation or without.

Of the Day view (2026-12-21): *"how about at day view? did you even ask ui reviewer agent to review first?"*.
Cause: mine. The last pass was of the Sort page only, and the same empty right part was left on the Day card,
said here and not to the owner. Changed: the row's order is *contents, orders, Sent*, the tick, so the list
under the orders is 110 px wider and only the longest names wrap; the lines between contents run on under the
buttons to the card's edge. In a small window *Sent* stands before the counts, so the list ends
under the row's orders there too, and the numbers' own word *orders* is gone. The reviewer's pass on that,
FIX FIRST, taken: *Sent* had been moved away from its tick at every size, and is beside it again; the rows not
printed yet and a closed row with a reminder looked at too. A last pass of both pages, FIX FIRST, taken: Sort
had *Orders* before *Contents* where Day had them the other way round, so *Orders* is last on Sort too; a line
between a reminder and the contents. Not taken: *Sent* before the counts at every size, for 110 px more (the
two passes disagree; printing and ticking is the daily job, the list is opened now and then); lighter lines in
the dark, as every table's lines have that colour. The owner's verdict: look 4.

**Look 4** (2026-12-21, on alpha.12): *"for day & sort page. i dont like the new design either. the old one looks
better. why do you have to force align the contents with the batch's alignment? its totally ugly. do not build
exe until the design is proper. see summary page. it looks okay"*, and *"dont even check coverage before the
design if proper. i want dev efficiency"*. Cause: looks, and under it what was grouped with what. The list was
drawn as more columns of the group's row, but the row's columns are a group's (name, file, counts) and the
list's are an item's (quantity, name, variant, SKU, orders); no order of the row's columns fits both.

Sent as pictures, Sort and Day together, before any build: A, Summary's own table of a group's contents in the
group, the row's columns back as in alpha.11 (the agent's pick, and the reviewer's); B, every group a card as on
Summary; C, the list of alpha.11 with the SKU. The reviewer's pass, taken in A: the group's name and its orders in
bold; heads over the variant and the SKU, on Summary too; the longest name on one line; the line between two
contents of the last group. Of Summary, not taken, since the owner called it okay: the label order's line on every
group; the picks and groups above Inputs and Sort rule.

In the same message: *"i think summary page used to have SKU shown, but now it doesnt. i want to see sku too"*. No
earlier Summary in the repository's history shows it; Search does. Drawn: the Seller SKU in the order contents and
the picks, so on Stats, Sort and Day too.

The owner chose A: *"A. but maybe slightly reduce the table width to make it look like a subitem of the group"*.
The table was set in from the left, first partway under the group's code.

**Look 5** (2026-12-21, on the pictures): *"the indentation looks off. how about trying another indent size"*, then
*"just show me different levels of indentation later. ill see which one looks good"*. Cause: looks. The table's
left edge stood in line with nothing in the row above it. Sent: five sizes of the same groups in one picture a
page: in line with the code, a small step in, halfway under the code, under the group's name (the agent's pick,
the one edge the row has there), a step past the name.

The owner's pick: *"2"*, the small step in. Built in alpha.13 with the SKU in the saved PDFs too. Found while
drawing the five: a count of two digits broke over two lines in a narrower table; it now keeps its line and its
column's width, so the tables of several open groups stand in line.

## The read's problems and warnings

**What holds now.**

- The files stand in the order they were added, each with its marks (*P1*, *W1*). The findings stand under the list,
  each naming its files, so a finding about two files is said once, for both.
- A warning is one line a kind for all its files, since many files give the same few kinds. A problem is one line a
  file, as its **Fix** asks about that file. Repeated orders are one line for each set of files.
- **×** on a file takes away only what was about that file. **Fix** and **Check** work after **×** and after a file
  is added; only a file added and not read holds going on. Losing or greying the rest was *"a disaster"*, *"fragile
  ui"*.
- A solved finding is grey with its mark and words struck through, no tick: the owner's pick.
- Examples are what the owner really sees, the usual 2 files and the hardest 5, never a pile-up.
- Dropped: the warnings under each file; the files that share an order grouped in the list; a count beside the file
  in place of marks (*"hard to check"*); the findings beside the files (*"weird"*).
- Waits: the owner's look at what alpha.7 built, with the reviewer's points at the end of look 6.

Reworked 2026-12-18 ([D-UI-49](../software-design/decisions/ui-screens.md)) from the owner's request, not a look
at something shown: *"now its unclear where these fixes go"*. The read no longer stops to ask; each file says
*OK*, *N problems* or *N warnings*; under the list a Problems card (a row a kind, each with **Fix**) and a
Warnings card. The answers chose: the list waits for **Read labels** after a fix; the files with problems show
as soon as they are read; the button *Ignore and continue*.

The reviewer's pass, on pictures with seven long-named files and every kind found:

- Fixed: the drop area kept its full height after files were listed and pushed the cards out of view at
  1536 × 800 (now one slim line); a file of 3 pages said *7 warnings*, counting an order once per kind (now
  each page or order once); an order no clue names had an empty *Clues* cell (now *No logo, tracking ID fits
  none*); *13 fixed: read again* was small grey text (now the row's own size and colour); the question's
  line broke *13 / orders* (now kept whole).
- Kept, being the owner's earlier choices: the files with nothing on top (D-UI-39, the owner's words); the
  tick *Check the 7 dates before* beside **Check** after a read (D-UI-47); the courier a clue names drawn in
  bold on the question; red counts on *Problems ignored*, so it stays seen that they were ignored.

Look 1 (2026-12-19), on alpha.4: *"i think for warnings, better put in below each pdf. problem stays below."*
Cause: job (which file holds which warning was one press away, in a card apart from the files). What changed
in alpha.5 ([D-UI-54](../software-design/decisions/ui-screens.md)): under each file a line a warning kind, an
amber ⚠ in the number's room, the file's own count and ▸ opening that file's table (no File column, the
copies' table without the left-out file's name); beside the name only *OK* or *N problems*; no Warnings card
on New batch (the Sort screen keeps it).

The reviewer's pass, on seven test files with every warning kind: fixed, the warning lines read as the
problems named beside the name (now the ⚠), and the copies' table repeated the file's name on every row.
Not taken, being the owner's earlier choices: the files with nothing on top (D-UI-39); *Read labels* always
pressable (D-UI-49); the tick and **Check** both for the dates before (D-UI-47). Not taken, from before this
change: a file's problem count against the card's (a file counts each order once, the card each kind).
Left for the owner's look: many warnings push the Problems card down; folding them behind *4 warnings ▸* would
undo "below each pdf".

Look 2 (2026-12-20), on alpha.5 with the owner's test files: *"i find it odd that 2 files that causes the
warning is written as 1st pdf ok, 2nd pdf warning ... they should be mentioned together, grouped together"*,
and *"removing a pdf automatically remove all warnings and problems ... this is a disaster"*. Causes: job (a
finding about several files was drawn under the later file only) and lost (the lines of the other files went
with any change of the list, against D-UI-33, since alpha.1). What was shown, a mock-up and no build: the
files that share an order standing together in the list with one line under them, and a change of the list
keeping every line still true. The agent's choice.

Look 3 (2026-12-20), on that mock-up: *"i think the proposal isnt good enough yet. how about trying to put N
warnings (warning #1, #2 .etc) beside the pdf. order may follow original pdf order then. then warnings goes
below the pdfs. if pdfs are removed, the warning stays but greyed out"*. Cause: job. The same part sent back
twice, so three arrangements in one message, a mock-up on 12 and on 30 files: A, the owner's (a mark *#n*
beside each file, the findings under the list, each naming its files); B, the agent's (no second numbers: a
count beside the file, each finding starting with its files' numbers); C, the agent's (A with the findings
beside the files). In all three, the agent's choices: problems numbered with the warnings; one finding per
set of files, so a chain is several findings and needs no grouping; a finding that names a file taken off
turns grey with that file crossed out; a file added says *Not read*; **Fix** and going on wait for **Read
labels**, as today (asked as Q1).

The reviewer's pass on the three: fixed, the marks read as file numbers (now *#n*); three looks for a file
taken off (now one); two wordings for repeated orders (now one, ending in *left out*); the words and **Fix**
starting at a different place in each read; what the page goes against stood at the bottom (now beside Q1);
only an easy set of 12 files (a set of 30 added, with a chain of five files and a file in eight findings).
Left for the owner's look: with 30 files the findings start two screens under the first file in A and B; C
shows both at once but loses the download time and is A on a narrow window.

Look 4 (2026-12-20), on the three: *"i think view A is okay, B is hard to check, C makes layout looks weird"*;
*"i want to try using P1 for problem 1, W1 for warning 1"*; *"try to add tick or whatever sign as an indicator
that its solved or something? color only is not really good"*, then *"or maybe strikethrough instead of tick?"*.
On the examples: *"12 or 30, then a single pdf with 8 problems. this is not good for examples. very
unrealistic ... lean toward real view ill most likely see (both in dev or prod)"*. On the box "It goes
against": *"this feature is still WIP. there is no such thing as against. there is just, fits or did not / no
longer fit well"*. Causes: wish (the marks, the sign), hard data the wrong way (a pile-up no read has), words
(the box). What was shown, a mock-up: A alone with *P1* / *W1*; four sets sized from counts of 321 real reads
(the usual 2 files, the hardest 5, one case of 3, all 35 cases); steps Read labels, × on a file, Fix, Add a
file, Read labels again. The agent's choices: a finding solved by × or by **Fix** stays until the next read
with a ✓ and grey on its mark, and strikethrough means only a file name taken off (the reviewer's "one sign
per meaning"; strikethrough on the mark is on a switch for the owner to compare, the two-letter marks are hard
to read struck); a finding that still holds for the files left stays as it is with the one file crossed out;
an added file takes the next number never used and says *Not read*; **Fix** at one place on every row and the
marks at one left edge. Going on after a change of the list waits for **Read labels**, as today, no longer
asked.

The reviewer's pass on look 4's page: fixed, an added file's number shown as "undefined"; the main button
changing place between steps; the wider ✓ mark pushing a solved row out of its columns; an × inside a
taken-off file's tag that read as a button; file names in the tags cut where they differ. Left for the
owner's look: with 35 files the findings start more than a screen under the first file.

Look 5 (2026-12-20), on the page with the sign for solved on a switch: *"i think strikethrough looks more
natural. the design is already good. we can start building it"*. Accepted on the mock-up: a solved finding
has its mark and its words struck through, grey, with no tick.

Built in 0.11.0-alpha.6 (2026-12-20), not yet seen by the owner. What differs from the page: **Fix** is grey
after a change of the list, so a fix comes before ×; *All n orders* counts every order the set's files hold.
Pictures of the built screen were taken on made-up files only: five files through all the steps, and the 35
cases in a data folder with no accounts, where every file adds a line *1 order from a shop with no account*
(about 30 lines no read of the owner's has). The reviewer's points left for the owner's look: one line per
file for the same shop; the cards are long with 35 files; the numbers change at **Read labels**; every
**Fix** goes grey after any change of the list; a struck dark mark is faint. No D- number yet: the answers
stay here until the owner accepts the built screen.

Look 6 (2026-12-20), on alpha.6 with the 35 test files: *"for warnings. i see there are many similar warnings
if i test it with samples/cases. i think its better if they are grouped (for compatible ones only, like no
ship-by date, no packing list, etc.)"*. Cause: hard data (a warning kind drew one line per file: 12 warning
lines for the 35 files, the same two kinds four times). What changed in alpha.7: a warning is one line per
kind, naming every file that has it in reading order, its count theirs summed, its table every file's rows
in reading order; solved when all its files are taken off. A problem stays one line per file (its **Fix**
asks about that file), repeated orders one line per set of files. The 35 files now give 6 warning lines.

Look 6 went on (2026-12-21), on the picture after × on a file, where **Fix**, **Check** and **Ignore and
continue** were grey: *"so its not fixable after a pdf is removed? it should be fixable, as long as the
problem is independent of the pdf removed. but why is ignore and continue also greyed out? i thought only
greyed out if new pdfs are added."* On the zoomed solved marks: *"yes, kinda true. maybe needs a little
adjustment"*. Then, on the rules for × and an added file: *"the built one should be the correct one"* (the
*All n orders* line counts every order its files hold, as built), and *"i think, after adding a file, the fix
button should still works. its not like problems suddenly disappear after you add a pdf file. its more like
you might see more problems than less. you need to think about these cases properly. dont make ui mistakes
that makes no sense. fragile ui"*. Causes: job (× and an added file changed the list only; the batch kept
the file, so everything waited for **Read labels**) and looks (a solved mark faint on dark). What changed
in alpha.7: × takes the file out of the batch, worked out again from the pages already read, no file read
again, and each line says what is left of it, matched by its orders or pages (the copy kept moves to the
next file; differing orders count while they still differ). **Fix** and **Check** work at any time on what
was read. Only a file added and not read holds going on, with *1 file not read. Read labels to go on.*
under the list. A solved mark has no fill, a grey outline that shows on dark, and a thin fainter strike.

The reviewer's passes: fixed, a table ordered by Order ID, so a file's pages jumped and a struck row went
to the top (now file by file, page by page); the copy pick after × naming files by the batch's new places
(now the list's numbers); a struck copy in a line's table paired with a copy kept it never had (its copy
kept is now empty); a strike in the letters' own colour made *P1* read as *P+* (now thin and fainter); a
file taken off stood first on a line still live (now after the files still listed). Left for the owner's
look: *no ship-by date read* and *no packing list* name the same files in every read seen, so the two
lines say one thing twice; a solved finding keeps its room and its struck mark beside a file still listed
(the reviewer would fold it to one line); the reviewer would strike only the words and leave the mark's
letters plain, which look 5's strikethrough does not ask; **Read labels** stays the main button while a
problem is left; **Fix** stands in its own column, apart from the words; at 1093 wide the foot sits on
the last card with no gap; the main button changes place between a read with problems and one with
warnings only (from before).

## New batch, the PDF preview

Look 1 (2026-12-21), on alpha.7: *"can you also add the ability to view pdf at the read labels page for
easier preview without leaving the app"*. Cause: wish. Built in alpha.8 (2026-12-21): **Open** before ×
on each file's row shows the file in the app's one viewer
([D-UI-26](../software-design/decisions/ui-screens.md)) at page 1, titled with its name, at any time;
in a finding's table the pages open the line's file at their first page (the Sort screen's stay plain
text). An input PDF that keeps its page sizes packed (21 of the 66 sample PDFs) now gives the viewer
its label width too, not A4's. The 201-page sample opens in about 0.1 s with the CPU slowed 4 times.

The reviewer's pass: left for the owner's look, all needing more than this change: the viewer is the
Day screen's, so a label shows at 100 % in a 44 rem panel and the web view's toolbar (with **Print**)
stays; the title names the file only (no file number, no page); going from page to page of a line's
table means closing the viewer each time; an error line about a file gone from disk stands at the top
of the window and stays until the program restarts, as every error line of that place does (from
before); a *copies differ* table lists one file's copies (from before); at 1093 wide the file tags of a
line with many files cut to look-alike names (from before).

## Stats, the shares

Look 1 (2026-12-20), on alpha.6: *"at stats i think it would be nice if items can also show % of total, order
contents too"*. Cause: wish. Built in alpha.7 (2026-12-21): each item row (a variant, an item, the variants
opened under an item) with its units' share of all units, each order content with its orders' share of all
orders, one decimal (*12.4%*, *<0.1%*), muted, standing between the name and its number as the Accounts'
share does; the Stats PDF the same. The Summary of one date shows none.

The reviewer's pass, on the real 31 dates: fixed, the share of Order contents stood after its number (now
before it, as on every other card). Left for the owner's look: Accounts and Couriers keep whole percents
(*<1%*) beside one decimal in Items and Order contents; the Items head names no total of units; the heads'
counts have no thousands comma (*3732 orders*, also in the PDFs, from before); two items whose names shorten
to the same words show as two rows that read alike (from before).

Look 2 (2026-12-21, on alpha.14): *"i find it strange that picking list's unit number and order contents'
order numbers are displayed in different places. one is on the left, the other on the right. make both of them
on the right. show me first"*. Cause: looks. The units stood first since the table's first form, when Search's
items (quantity, name, variation) were its model; the two tables stand under each other here, so the same kind
of number at two ends had no reason.

Changed: *Item, Variant, SKU, share, Units*, so the units, the shares and the SKUs of the two tables stand in line
to the pixel, on Stats and on Summary (the same table), and in their PDFs. The room at the left went to the
name (45 % of the card): on the real 31 dates 39 of 290 rows break over two lines in a wide window, 52 before;
in the small window 64, 129 before. An opened item's SKU chips had the shade of their row; they stand out from it now.

The reviewer's pass, SHOW. Fixed: the arrow of an item whose name takes two lines stands on the first. Not taken:
the variations of the two tables in line (tried: 13 variations break over two lines in a wide window, most in the
small one); a head *Share* (its `%` says it); the couriers' orders at the PDF's right edge (they stand under the
accounts' orders, whose units are to their right). Told to the owner, not changed: variations that differ only in
capitals (*Biru, Honda* and *Biru, honda*) are rows of their own; the heads scroll away in a long list.

The owner's verdict on the pictures: *"Build the beta"*.

## Flow diagrams

Made 2026-12-18 from the owner's words: *"now app flow review and handling is very complicated. can you make
some sort of diagram for each functionality?"* A private claude.ai page beside the docs, not part of the app:
one diagram for each of 18 functions, drawn from [software-design/](../software-design/README.md). Each shows
what the owner presses, what the app checks and asks, and where each case ends. The agent's choices: a box's
colour says how a case ends (done or saved, a warning, left out, stopped, nothing changed); a link to another
diagram is its underlined name; a map on top; the legend under the side list on a wide window.

The ui-reviewer's first pass, taken: presses and stops in colours set apart (presses violet), a grey end for
"nothing changed", every question's answers drawn to an end, file names and inside words said plainly,
legend words that fit every function. The second pass, taken: an end colour only on a path's last box; one
wording for a stop (*Stops, nothing written: …*); the rules-file check moved under **Read labels**; boxes
that held two cases split; the source lines folded into one closed *Sources*. The third pass, taken: one
colour for one case in every diagram, notes drawn as notes, Check data's eight results drawn from their step,
one example batch, stronger dark fills. Not taken: what closing the folder picker at a first start does (not
in the docs, so not drawn); a hint that a diagram scrolls sideways in a narrow window.

## Parse rules

**What holds now.**

- A tab for each part, so not every detail shows at once. No dialog over the page: a form takes the table's place.
- **View** and **Edit** are apart. In **View** a row opens nothing, so its text can be selected and copied, and there
  is no **+**: adding is in **Edit** only. **Save** stays in the form, **View** leaves it, and there is no
  **Cancel**.
- The label profiles' table is for comparing: each courier in bold over its profiles, a tracking ID as *caption:
  pattern*, the pattern as code. In **Edit** the tree beside the form opens any profile in one press.
- A profile's switch stands on top of its form, *Enabled* or *Disabled*, not *Use* in the middle. A courier's first
  profile is *Default*.
- A logo's hash shows in **Edit** only, where it can be added and moved. The bar of tabs stays in view while
  scrolling.
- A courier's ID is shown, and set when the courier is made, as saved orders and sort rules name it so. A new courier
  needs no tracking ID and no label profile.
- Dropped: the page drawn from the file, a group a part; a card for each courier; the form under its row; a courier
  and its one profile on one row; a press on a row that opens it.
- Waits: the owner's look at what beta.3 built.

Built in 0.10.0-alpha.14, its boxes redone in alpha.16. Look 1 (2026-12-16): *"i think the parser page looks ugly,
some other dialog uis are fine"*.

What the pictures show (the builder's reading, not the owner's words):

- It was drawn from the file: one group for each part of `parser.toml`. The same ten couriers stand twice, under
  *Couriers* and again under *Label profiles*.
- It copies Settings, which is for a few different settings. Here are ten rows alike, with the same line under
  nearly each (*1 label profile*) and the same **Change** a whole screen away from the name.
- Seven rows fill the small screen; the rest is below. What the owner comes for, a courier that is not read, is
  not marked.

Look 2 (2026-12-16), on alpha.16, before look 1 was redrawn: *"i think the couriers could just use table layout.
the then label profiles is ugly. it displays so many infos and its messy. same for order ids and ship by too. the
edit label profiles actually looks fine. but i dont like that its a dialog inside a bigger dialog. and the use
should just be enable or something"*, then *"or make the enable or disable separate, not in the middle, but on top
or something"*. Causes: looks (every part's detail at once), job (a dialog over a page that is itself over the
screen), words (*Use*).

What changed in alpha.17 ([D-UI-42](../software-design/decisions/ui-screens.md)):

- A tab a part, so one part fills the screen. Couriers and label profiles are tables with column heads, like
  Check data; a courier's profiles are chips in its row, the profiles listed by courier.
- The profile form the owner liked is kept, but in place of the table with a foot band (**Delete**, *Unsaved
  changes*, **Cancel**, **Save**), the name as the title; the courier form the same. No dialog over the page.
- *Use* became a switch on top of the form, *Enabled* or *Disabled* with what it means.
- The ui-reviewer's pass, before the owner's look: profile names joined by commas were unreadable (chips); a
  courier's profiles stood apart (grouped); no title on the form; forms too wide on a wide screen (a cap); **+ Add**
  out of line; an empty *Read after* said nothing (*Anywhere*); hints that read as riddles (plainer); **Save**
  live with nothing changed (grey until a change). Not taken: a switch on each table row, a second way to do one
  thing.

Look 3 (2026-12-16), on alpha.17: *"most looks decent, but for label profiles, i want it to be improved. show more
infos there. now its tiring to check each profile by pressing change. also test couriers with multiple label
profiles. i think it will get messy real quick."* Causes: job (the table showed names only, so comparing meant
opening each), hard data (drawn with one profile a courier). It was the part's second time back, so three
arrangements went as pictures first, from a mock-up with several profiles a courier: A a table with every column,
B a list with the details beside it, C a card each courier.

The owner on them: *"i dont like C"*; A's *"main stength is that comparisons is so easy. but display for tracking
id is bad. we would normally read it better with<caption>: <pattern>"*, without *"courier field on the side"*;
B's tree view and editing *"1 click away"*, but *"info comparing should be a higher priority"*; and *"name the
label profile "Default" for all of them"*. Round 2, after two ui-reviewer passes: one table (each courier a bold
row kept under the heads, its profiles indented; tracking IDs as *caption: pattern*), and three ways to edit: the
tree beside the form, the form under its row, the form in place of the table. Dropped before showing: one-row
couriers (a bold row was sometimes a heading and sometimes a profile, and hid *Default*). The owner picked the
tree beside the form, and asked for patterns *"displayed like inline code blocks"*, *"no need for change button
... just open edit view on row press"* and *"a save, discard/reset, cancel"*.

What changed in alpha.18 ([D-UI-43](../software-design/decisions/ui-screens.md)): the profiles' table as picked,
a pattern as code in a box, a row (here and on Couriers) opening its form, the tree beside the form, **Reset** on
the profile form and in place of the list forms' **Cancel**, and profiles named *SPX · Hemat* where they stand
alone. The ui-reviewer's pass on the built screen: the list and the form each scrolling in a still page left
the small screen a strip of form (built back as picked: the page scrolls, the list stays beside it); **+ Add**
at the right read as adding a logo (after the courier's name); *Disabled* drawn three ways (the tag in the
list too); a rule's description lost from the table (on hover); heads over no rows; **Save** grey with no
reason (*Nothing changed yet*); two changes reading as three in the start's question (a dot each). Found in
the pictures before it: the list's lines squeezed to nothing. Not taken: *Anywhere:* before a bare pattern
(the same word on most rows) and keywords as plain text (a keyword may hold a comma).

Look 4 (2026-12-16), on alpha.18: *"the add button looks uglier than expected. the position is not good. on save,
stay on this view. add back button so i can stay in edit mode"*, then *"or just make a button on top for
edit/view. currently when viewing, its not possible to select and copy the text because when releasing the click,
it will go to the edit view. so add button will go to edit view. maybe also show me the add button right aligned
with just a + icon"* and *"at the label profile view, the column size looks weird, like its not evenly
distributed"*. Causes: job (a row that opens on press takes away selecting and copying, the owner's first job on
a table; **Save** and **Cancel** both sent the owner out of the form after every change), looks (**+ Add** after
the name; the keywords column took the leftover width). Then *"many things just looks weird on large screen"*:
the screens were drawn for the small screen and never pictured at the owner's 1920 × 1000.

What changed in alpha.19 ([D-UI-44](../software-design/decisions/ui-screens.md),
[D-UI-45](../software-design/decisions/ui.md)): **View** / **Edit** at the right of the tabs, on Couriers too; no
row press; **Save** stays in the form, **View** and Esc leave, no **Cancel**; a courier's **+** an icon at the
right of its head in the list; the profiles' columns at set shares; the panel as wide as the
list beside a full form, centred on a big screen; the list as tall as the view below its top. The
ui-reviewer's pass, taken: **+ New courier** scrolled out of the list (kept in view), the name column wrapping
on the small screen (a floor of 17 rem), the **+** above the name's middle line, an open disabled line hard to
read, Name, logo and keyword boxes 1000 px wide on the big screen (a reading width), pictures with easy data
(redrawn with a 30-letter disabled name, a long pattern, three tracking IDs, nine keywords, six profiles).
Not taken: *Default* first (the owner chose plain A–Z), the list scrolling beside a scrolling page (the
owner's pick in look 3), *Disabled* as a word on the Couriers chips and the Sort rules words (not asked).
Before the build, *"why even add + button on view mode"*: the **+** on each courier's row of the viewed table
and **+ New courier** under the viewed Couriers table were taken out; adding is in **Edit** only.

**What to learn.** A press on a whole row was asked for and built without asking what else a table is for; the
owner reads and copies there first. Once a mode for editing exists, every change goes in it, adding too: a
button left in the viewed table undoes the split the owner asked for. A screen is pictured at the owner's biggest size, not only the smallest.

Look 5 (2026-12-17), on beta.1: *"there is a gap in the parser.toml editing. i cant move a known logo between
label profiles. make the hash also visible in edit mode. only in edit mode. check if there are any other gaps in
editing"*, then *"i notice that scrolling will making the top bar at parse rule go up. make it still stay"*.
Causes: job (a logo could be forgotten but never added, so never moved, and a new profile could get none; the
images that are not couriers only forgotten all at once, by a button on a viewed tab), looks (the bar of tabs
scrolled away with a long table or form).

What changed in beta.2 ([D-UI-46](../software-design/decisions/ui-screens.md)): a profile's logos as rows of
**Hash** and **Description** with **×** and **+ Add**, in **Edit** only, shown with none; *Not couriers* at the
end of the list beside the form, set apart, with the same rows; no button under the viewed table; the bar of
tabs and **View** / **Edit** kept at the top, the table's heads and the list under it. Found in the pictures
before the review: the logo rows ending past the keyword boxes (now at their edge). The ui-reviewer's pass,
taken: **Save** grey with no reason (its tooltip says a box is not right), *Not a hash* not saying what is
(*16 characters, 0 to 9 and a to f*, across the row), two alike long names cut to the same words in the list
(they wrap). Not taken: a picture of each logo (no picture is kept, only its hash; keeping them is new stored
data), a **Move to** choice on each row (the owner asked for the hash to move one by), logos in the viewed
table (the hash in **Edit** only, the owner's words), the logo rows lined up with the tracking IDs' (they end
with the keyword boxes, the form's other list of words), the list scrolling beside the page (the owner's pick
in look 3). A second pass, taken: no red edge on a wrong hash box. Not taken: the list wider, a disabled
name without its grey.

Look 6 (2026-12-17), on beta.2: *"when creating new courier, there is no way to set courier id"*, *"there is no
way to see courier id"*, *"new courier forces me to enter tracking id. it doesnt make sense. i should be able to
just create a new courier without label profile"* and *"check again all ui flow of parse rules"*. Causes: job
(the ID, which saved orders and sort rules name a courier by, was drafted unseen and never shown; New courier
was the questions' form, which needs a tracking ID to read the label, so with none it wrote an empty
*Default*). The walk of every flow found two more: the couriers in the file's order, not A–Z as designed, and a
new profile's **Save** grey until something changed, so a profile kept as it opened could not be saved.

What changed in beta.3 ([D-UI-48](../software-design/decisions/ui-screens.md)): a *Courier ID* column on
Couriers and the ID on a courier's form, as code, with why it does not change; New courier asks the name and a
*Courier ID* drafted from it (*-2* past one used), refused when used or with other signs, and writes the courier
alone; the read's questions ask the ID too, and keep their *Default* profile; couriers A–Z; a new profile's
**Save** live as it opens. The ui-reviewer's pass, taken: the help line kept under an error (it said why the ID
matters only until a fault), a rule over **+ New courier** at the list's foot, a 43-letter ID on the small
screen (it fits, no sideways scroll). Not taken: the error naming the courier that has the ID (the read's
questions know no names; one wording), *New courier* as the title, the list's line and the button (as before),
*Disabled* as a word on the Couriers chips (not asked, as in look 4), pictures of the parts not changed (walked
in the dev build instead).

**What to learn.** A form reused from another job brings that job's demands with it: the read's New courier
needs a tracking ID, the rules page's does not. What other data names a thing by is shown, and set where the
thing is made, never drafted out of sight.

## Try disabled

Built in 0.10.0-beta.2 ([D-APP-65](../software-design/decisions/app.md)), from the owner's words (2026-12-17):
*"when reading pdfs if any all enabled profile cannot match a page/label, offer to match from disabled profiles
too for that one only. if a match is found, confirm use, or cancel (go back to the first dialog, which will allow
manual input) and also offer to enable that label profile"*. **Try disabled** after the answers of the logo
prompt, the courier question and the tracking-ID question, shown only while a profile is off; the profiles that
fit in the answers' place, a row each with **Use** and **Enable**, then **Back**. Pictured on a real read of the
made-up labels with J&T's profile off: the fit read the tracking ID, **Use** moved to the next order, **Enable**
switched the profile on and its questions went. The ui-reviewer's pass, taken: **New courier** and **Try
disabled** among the couriers' buttons (a line of their own), **Try disabled** still live after nothing fit
(grey, the line as its tooltip, the answers' line kept), the line about **Use** and **Enable** under them and
**Back** alone on a third row (the line on top, **Back** beside them), several fits never drawn (drawn with two
of one courier, a long name; each set apart by a rule). A second pass, taken: **Back** under several fits
read as the last one's (set apart by a rule too). Not taken: *Use* (the word of the other questions' button
for this batch only, and the owner's: "confirm use"), one compact row a fit.

## Summary inputs

**What holds now.**

- Each file shows its orders, its pages and how many were left out, and its warnings and errors: what the owner asked
  for.
- *Written* and why pages were left out stay off the table: more than the owner asked for. The PDF's line of pages
  read has them.
- How many errors and warnings a file has is a line under its name, only where there are any, never a column: they
  are rare, and a column takes a window's width from every file.
- That line is closed at first and opens them all, so a long list stays out of the way. The PDF prints every line.
- Dropped: the columns *Written* and *Warnings*; the reasons beside each count; the first three findings with *27
  more*.
- Waits: the owner's look.

Asked 2026-12-17, on beta.1: *"at summary, inputs should also display order count and number of left out
pages, and warnings/errors per pdf. this needs ui adjustments"*; only UI may change in this release
(*"since v0.10 is already beta, all schema changes go to next version"*, D-APP-67). Built in beta.2
([D-LABEL-36](../software-design/decisions/summaries.md)): the Inputs table has *Orders*, *Pages*,
*Written* and *Left out* with why beside it, so a file's pages add up across its row; its errors and then
its warnings stand under it; a *Total* row, and each batch's totals on its line of the day summary. The PDF
gives each file a line of the same figures, then its findings.

Three ui-reviewer passes before the owner's first look. Taken:

- Pass 1: totals in the columns, in place of the screen's line of pages read; errors counted under Inputs;
  the words *Warning* and *Error* in a column of their own; zeros left out of the reasons; shop names
  never broken; *1 repeats* fixed in the PDF.
- Pass 2: the *Written* column, since removing the line of pages read had lost the written pages; the
  reasons beside each file's number; errors first; the word on the first of each kind only; past four
  findings, three and **Details**; a message ends where the numbers start; every 0 faint; on a narrow card
  the shops under the file's name.
- Pass 3: the whole file name, not cut; one kind's word alone (*2 not read*); a batch's and the total's
  reasons on one line, in the hash's empty cell too; **Details** after the last line when open; the heads
  and a batch's line kept in view, as in Parse rules; a line for errors and one for warnings under Inputs
  in the batch's Warnings card.

Not taken:

- Grouping alike warnings (*27 × Slip total differs*): it needs a parse of the message text, which the
  code rules forbid; it waits for typed findings in v0.11 (Q-APP-31).
- The PDF drawn as the screen's table, asked in passes 2 and 3: every part of the PDF is one layout of
  facts rows with two count columns, and seven columns on an A4 page would crush the file's name; each
  file's line and the ledger add up.
- A head over the reasons: one kind reads on from its number (*2 not read*).
- The file's row kept in view while its open findings scroll: **Details** after the last line closes them.
- Red on the Warnings card's error line: the card's rows are the PDF's facts rows, plain.

**Look 1** (job), before the pictures were sent: *"dont include written row and left out details"*. The
*Written* column and the reasons beside each count were the reviewer's and mine, more than the owner asked
for (orders and pages left out). Taken out of the screen and of each file's line in the PDF; the batch's
line of pages read, written and left out, with why, stays in the PDF, as before this change.

Reviewer pass 4, after look 1. Taken: Shops a share of 35 %, so five shops take two lines; a 0 of orders
plain, faint only for nothing left out; the line above a batch's row drawn in the file's last row, since
the batch's cells that stay in view hid the table's own; the heads' rule made to win over the card's, whose
border left a strip of the rows behind under the heads; the PDF drawn with the hard data, which showed a
file of 30 warnings moving whole to page 2 and leaving page 1 half empty: a long row now breaks between its
lines, its name again on the next page. Not taken: amber on every count left out (repeats are routine);
the open file's row kept in view (turned down in pass 3); the PDF's orders and pages as two count columns
(the second is the hash's place); *Warning* once over many PDF lines (on paper each line says what it is).

**Look 2** (job): *"did you make the warning/error hidable too? in case its long or to make it look clean.
we can also make it just say N warnings N errors if its hidden"*. A column *Warnings* with the count, *1
error · 29 warnings*, the numbers in their colours; closed at first, the count opens every line under the
file. It replaces the first three and *27 more* **Details**. The PDF keeps every line.

Reviewer pass 5, after look 2. Taken: **Hide** under an opened list of more than four, so it closes where
it ends; File the larger share (Shops 25 %), the long name in two lines; the batch's row a pixel under the
heads, as their height is measured whole and a strip showed at 125 %; the PDF's file line counts errors and
warnings as the screen does; a file carried over a page marked *(continued)*. The day PDF drawn with three batches showed
the bar *Inputs* alone at a foot and a long batch moved whole, half a page left empty: the bar now keeps
its first batch with it, and a batch stays whole only when it takes a third of a page or less. Not taken: amber on a 0 of
orders (a file read again, its orders saved earlier, has none and is fine); *Error:* bold on paper (errors
stand first, each with its word); shop names allowed to break (pass 1 asked that a name never split).

Reviewer pass 6. Taken: **Hide** drawn as the count that opens the list, in the text colour (its orange
stood close to the errors' red); Shops at 30 %, between pass 4's 35 % (the long name in three lines) and
pass 5's 25 % (five shops in four lines); the PDF leaves out *0 pages left out*, as it does zero errors
and warnings; a shop's name never broken on paper either, as on the screen; a hairline between the stuck
cells covered, and the rule under a batch's row, a pixel lower from the counts on, drawn straight. Seen
by me on the day PDF: a batch's files going on over a page stand under *Inputs · Batch 1 · 24 files
(continued)*. Not taken: counts and a *Total* on the day PDF's batch lines (each batch's line of pages
read is its count on paper); *Warning* once on paper and orders in the count column (pass 4); the open
file's row kept in view (passes 3 and 5: **Hide** closes the list where it ends).

Reviewer pass 7. Taken: the count and **Hide** in the link colour of the Day screen's links that open a
list (pass 6 asked for plain, pass 7 for a colour that reads as pressable: the app's own link colour meets
both, far from the errors' red); the day PDF drawn again from test data whose pages add up, with shops
and a finding of two lines. Not taken: the PDF's line of pages read on the screen (the owner had it taken
out); the shops on a line of their own on paper (D-APP-50 set *name · shops*); width moved back from Shops
to File (a third swing; 30 % kept for the owner to judge); *1 order* on the name's line on paper (every
file's count line stands in one place).

**Look 3** (job), before the pictures were sent: *"dont put the warnings/errors as a column. in windowed
mode it will take space. put it below. warnings/errors rarely happens so this is a real waste of space.
you should remember this"*, then *"ui space is precious. components fight for it. some must be
prioritized, spaces reserved for it, some dont. this must be always considered when designing uis"*. The
*Warnings* column was mine (pass 4's idea of a count per file, put where the counts were); it took a
window's width from every file for what few have. The count is now a line under the file's name, only on
a file that has any, and the Total row no longer counts them (the Warnings part does). Its room went back
to File. New rules in [ui-rules.md](ui-rules.md): *Space is shared out, never given*, *A rare thing never
gets a column*, and a checklist line.

Reviewer pass 8, after look 3. Taken: a day batch's line says after its name how many errors and warnings
its files have (*Batch 3 · 6 files · 2 errors · 30 warnings*), so a batch of 24 files says whether to look,
and it stays in view while its files scroll; an opened file's lines start on its name's own edge, two left
edges, not three. Not taken: *Warning* on every line (the word once for its kind since pass 2; the error
stands first, under a count that names it); a line kept inside the File column at any width (tried: at
1920 every *Slip total differs* line wrapped in two; at 33 rem they end at the column's edge there); more
space above the first line (measured: the same 4.5 px as between lines).

## The dates before

**What holds now.**

- The tick stands beside **Read labels**, before the read, where the owner starts. The Day screen has one **Check**
  for the whole date, so there is no guessing which batch.
- What is found is one line, closed at first, as every list that could be long.
- It stands last on each screen, so an open list never moves **Print**, **Open** or **Save batch**.
- The table says which file and pages hold each order: the owner looks at the page, or takes the file off.
- Found orders keep the batch on New batch until **Continue**, as no file can be taken off on the Sort screen.
- *2 copies left out ▸* of look 2 is on the Day card only now; on New batch and Sort it is a line of [the read's
  warnings](#the-reads-problems-and-warnings).
- Dropped: a **Check** shown only after a read with findings; one on each batch card; one in the Day screen's bar; a
  row for each date an order was saved on.
- Waits for the owner's word: the file's row says *OK* while its found orders hold the batch, and **Continue** stands
  left of **Read labels**.

**Check** of the 7 dates before was built in 0.10.0-alpha (D-UI-37) under the New batch list after a read.
Look 1 (2026-12-17), on beta.1: *"where is the button to check orders from the past 7 days? when reading
orders"*, then *"the check option is supposed to be there on adding batch even before reading. then after
saving too on day screen, just a simple check button."* Cause: job (a read with nothing to warn about goes
straight to the Sort screen, so the button under the list was never seen; nothing on the Day screen). The
owner chose a tick before the read over a button that reads, then checks; then the whole date over a
**Check** on each batch card: *"checking per day would be better"*, *"so no need to guess which batch"*.

What changed in beta.2 ([D-UI-47](../software-design/decisions/ui-screens.md)): *Check the 7 dates before*
beside **Read labels**, off for each batch; ticked, the read checks once its questions are answered and the
Sort screen says *none* when nothing was found; the Day screen's **Check** in its bar lists the date's orders
found under it. The ui-reviewer's pass, taken: the found orders' lines all in amber (the count only, as
the rules say). Not taken: the found orders as a table behind the Warnings card's **Details**, one phrase
(*Find repeats*) in place of **Check** (the owner's word), and the older lines of the read's repeats.

**What to learn.** A button shown only after something else happens is not there for the owner: put it where
the owner starts.

Look 2 (2026-12-18), on beta.4: *"the saved on the 7 dates before: N orders. you should make it collapsible.
remember that for data that could be long, this feature is required."* Cause: hard data (drawn with one or two
orders found; a busy date's check opens every order it finds, 30 and more lines, and pushes the batches or the
foot a screen down). The Sort screen folded the same list already; the New batch list and the Day screen did not.

What changed for 0.10.0: the found orders are one line, *33 orders saved on the 7 dates before ▸*, closed at
first, the same on New batch, the Day screen and the Sort screen (one part, `ReadSaved`, on a shared
`FoldedList`); *not checked* with **Check**, *none* and the error line stay as they were. The same fault
elsewhere: the Day screen's input PDFs missing or changed, a line each and always open, are now one line, *4
input PDFs missing or changed ▸*; the Sort screen's copies left out use the same part. Not folded: the changed
orders on the file list (each waits for the owner's pick before **Continue**) and the check before saving's
findings (what **Save anyway** is decided on). The rule is in [ui-rules.md](ui-rules.md): *Data that could be
long is folded*.

The ui-reviewer's pass on look 2, FIX FIRST, taken (the reviewer's choices, not the owner's): the open list a
table, *Order · Saved on · Differs*, one row an order with each date and batch that saved it, the true repeats
(*Nothing: the same label*) first, counted in the head, then by date, newest first, then by Order ID, in the Summary
screen's card; the count counts orders, not dates (*33 orders* was 30 orders, three on two dates); on the Day
screen the line and its **Check** stand under the cards, so an open list never moves Batch 1's **Print** and
**Open** (**Check** left the bar, where nothing said what it checks); on the Sort screen it stands under the
warnings; the header leaves out *0 already saved* and says *12 already saved today* otherwise, as it stood
beside *33 orders saved on the 7 dates before* and seemed to deny it; New batch's *2 orders repeat, every copy
the same: 2 copies left out (file 2: 1, file 3: 1).* is the Sort screen's fold, *2 copies left out ▸*; the Day
screen's inputs missing or changed are a fold of their batch's foot, the files under *Missing: an amend cannot
use them* and *Changed since saved: used as they are*, not one sentence a file above the batches; every fold
reads *count, words, ▸* (*21 warnings ▸*, *3 left out ▸*, *2 errors, saved anyway ▸* in place of *Warnings:
21 ▸*, *Left out: 3 ▸*, *Saved with 2 errors ▸*: the owner's own words were "N warnings N errors", in
[Warnings after a read](#warnings-after-a-read)) and ▸ turns to ▾ while open, everywhere; the lines over and
under the cards 8 px apart and 16 px from a card, as the tokens `--gap` and `--gap-group`. Not taken: the
stale list of inputs after a revert (the owner has not decided on it).

The ui-reviewer's second pass on look 2, FIX FIRST, taken (the reviewer's choices, not the owner's), drawn on a
week of 210 hits (30 orders on 7 dates): the open table stood over **Save batch** and **Continue** about 6,000
px down, so the dates before stand last, under the groups on the Sort screen and under the Warnings card and
the changed orders on New batch, and both screens' foot stays in view at the window's bottom; one row an
order, not one a date (210 rows became 30), *Saved on* one date written out or a run, *7 dates, Fri 11 to Thu
17 Dec*, *Differs* only what differs and on which date, *Tracking ID on Thu 17*, or *Same label*; the counts
*18 the same on every date · 12 differ on some date* on the fold line, which is the table's only head (the
card's own title under it said the same words again), the same-on-every-date orders first with an amber ⚠ on
the mark alone; the Sort screen says *not checked*, as the other screens, where it said nothing (no
**Check** there); a Day card's open lists each under a small head, *Left out of the output PDFs*, *Errors the
check before saving found*, *Warnings*, so two open lists no longer run together; one wording for the copies
left out on all three screens, *2 copies left out ▸* (*1 copy and 3 pages left out ▸* on a Day card), each
line naming its file and pages by name, *580000000000000042 · labels_3.pdf p. 12–13 · the copy in
labels_1.pdf p. 4 stays*, where New batch said *file 2 p. 4* and the Day card *repeat in this batch: …*; the
Sort screen's *4 input PDFs ▸* with a count, its card with no head under the fold line, the shops' column
wide enough for two shop names. Not taken: the Warnings card's *2 repeated copies left out*, which the fold
under it repeats, and how warnings read (both wait for the owner, R-UI-61); the changed orders' *File 2 p. 4*
and the file list's *also in file 3*, which stand beside the numbered list.

The ui-reviewer's third pass on look 2, its points taken (the reviewer's choices, not the owner's): the Sort
screen's *2 copies left out ▸* stood at the top and pushed the Warnings, the label order and the groups down,
so it stands last, under the groups, over the dates before, as on Day and New batch; each left-out line named
two long file names and wrapped onto two or three lines, so the open list is a table on all three screens,
*Order* · *Left out* (file, p.) · *Copy kept* (file, p., *batch 1's copy* or *none*), with set column widths,
a long name cut with … and whole on hover, and on a Day card the pages in no copy as a second table,
*Pages in no copy* · *Why*; *3 dates, Sat 12 to Wed 16 Dec* read as five days, so the dates are listed as
they are, *Sat 12, Tue 15, Wed 16 Dec*, a run only for three or more days that follow on, and no batch on any
row (one row had it, the others could not); *Same label* under the head *Differs* read as if the label
differed, so the head is *Label* with *Same* or *Tracking ID differs on Thu 17 Dec* (the clearer of the two
offered; an empty cell would leave the ⚠ alone to say it); when every order has the same dates (the busy
week's 30 rows of *7 dates, Fri 11 to Thu 17 Dec*) the fold line says *each on Fri 11 to Thu 17 Dec* and the
column goes; New batch's wrapped file name and its *1 order also in file 4* note started under the row number,
so the number hangs in the row's left room and both stand under the name; a Day card's open lists had a blank
line between some and none between others, so one gap token stands between every two. A fold's label no
longer wraps in a narrow window; what stands beside it wraps on its own. Kept: the Sort screen's **Cancel
amend**, an earlier design the reviewer took for new.

The ui-reviewer's fourth pass on look 2, SHOW, its four small points taken: the pages table's head *Pages*,
and each reason as plain as *No Order ID read* (*Packing list, not a label*, *Not a label or part of one*,
*Names another order than its label*); the pages in a narrow column of their own, so they line up, and a
long file name cut in the middle, so its end (where names differ) stays in view; each count on the fold line
kept in one piece (at 1093 px *12 differ on some / date* broke inside a count); the left-out rows by Order
ID on every screen.

Look 3 (2026-12-21, on 0.11.0-alpha.8): *"now if i choose check from 7 days before, it shows the list, but
doesnt tell which file its from. i need this info."*, then *"if there is any orders saved on 7 dates before,
stay at read page first, then only move to next view after i press continue"*. Cause: job. The list was drawn
to say how risky each order is, not what the owner does with it: look at the page, or take the file off with
×; and a clean read went on to the Sort screen, where no file can be taken off. Counted: 21 of 31 dates have
found orders, usually 1 to 7 in 1 file, the hardest 38 in 1 file.

What changed in alpha.9: *File* and *Pages* in the table, as the findings' tables have them, the pages opening
the file on New batch; the fold line names the files by the list's numbers, as a finding's line does (not on
Day, whose files have no numbers); the file is worked out from the batch as it now is, so × and a pick move
it. Found orders keep a clean read on New batch until **Continue**, as a check that failed did: no question,
no new state. The rows go file by file and page by page after the true repeats, in place of newest date first
(that order was for a list without files; the agent's).

The ui-reviewer's first pass, FIX FIRST, taken: a file name cut in the usual case (the column holds a whole
download name); a cut name's end starts at its last word; the line's files go under it in a small window,
where they were cut to nothing. Second pass, SHOW. Waits for the owner's word: the file's row says *OK* while
its orders hold the batch (the reviewer would put an amber *2 saved before* there), and **Continue** stands
left of **Read labels**. Not taken: the count of orders in the tags in place of the file's number (the
Warnings lines, accepted, name files by number); the found line's words, from look 2; a scroll to the opened
table in a small window. The owner's verdict: waits.

## Sort rules

Look 1 (2026-12-16), on alpha.18: *"at sort rules, if the screen is big, the move up, down, delete button becomes
so far on the right. the layout or size or something else needs to be adjusted"*. Cause: looks (drawn on the
small screen; on a big one the group's buttons stood a screen away from its boxes, which stop at a reading
width). What changed in alpha.19 ([D-UI-45](../software-design/decisions/ui.md)): the panel as wide as a group's
widest boxes, centred, with **Save** under the rule. The ui-reviewer's pass: the buttons still stood 400 px
after Boxes / Text at every size, while the label order's rows have theirs right after their switch; moved
right after Boxes / Text, in one column from group to group, and the name box given room for 40 letters.

**What holds now.** The filter language of [D-RULES-12](../software-design/decisions/rules.md) is the owner's, looks 1 to 8.
The boxes that say it, their words and their layout are the agent's, built at look 9 and not seen by the owner yet.

**The rework: what a filter can say about an order's items** (proposed 2026-12-31, built 2027-01-02). The owner's
words: *"it isnt robust enough to filter some items. e.g. "orders that contains only XXX, as long as all items is
XXX", then also per item case. propose ways to rework this. btw since i see balm, i am also interested to use balm
like syntax for this, if possible"*.

- The agent's reading, asked as Q1: *only*, every item of the order passes a condition; *per item*, several
  conditions hold on the same item. Today a comparison on an item field looks at the lines on its own and is true
  when one line passes ([filter language](../software-design/rules-file/conditions.md#the-items-of-an-order)), so
  neither can be said, and a rule stands in for both with `distinct_items = 1`.
- Counted in the owner's data folder, 53 dates, 31,639 printed orders: 322 (1%) have two or more item lines, about
  6 a day. 173 of them hold only sepatu, in more than one variant, and every one was printed in the group with no
  filter.
- Way 1, the agent's pick: one new box in the boxes, *Every item* or *Any item*, whose rows are all about the same
  item; in the text `every_item ( … )` and `any_item ( … )`. A row outside the box means what it means today, so no
  saved filter changes and nothing migrates. The words are the agent's.
- Way 2: the same box, the whole text written like Balm
  (`items.all(i => i.name.contains("sepatu")) && total_quantity == 1`), read by the app's own parser. It costs a new
  text for every saved filter, in `config.toml` and in each date's `day.toml`, and a text that looks like Balm and
  compares its own way (case and the spaces of a name ignored, a courier by ID or by name).
- Way 3, not recommended: kinds of items named once in a rule, and groups that say *only* a kind. It adds a second
  list to keep.
- Asked: Q1, whether the reading is right, and counting left out (*the sepatu of the order add up to 2*); Q2, the
  text in today's words or like Balm. The screen's open words (**+ group**, **Boxes**, *Display name*) are settled
  with its drawing, after the answers.

Look 1 on the proposal (2026-12-31): *"i mean i want to use .contains(), x and y, .variant == null or "" (which one
is better?) i dont like <attr> <op> <value> its hard to check but i think it should be simpler, since this is only
for rules, not a full blown language"*.

- Cause: words. The agent drew *balm like* as Balm itself, with `i =>`, `&&` and `||`; the owner means its way of
  writing a condition, in a language small enough for rules.
- Q2 is answered by it: the text changes. The owner's: `.contains()`, `and` between conditions, a field written
  after a dot (`.variant`), and no `field operator value` in bare words, which is hard to check by eye.
- Proposed in chat, the agent's: an item's field is written `item.name`, `item.display_name`, `item.variant`,
  `item.sku`, `item.quantity` (the names of `order-contents.csv`) and stands only inside `items.all( … )`, every
  item passes, or `items.any( … )`, at least one does; an order's fields keep their names; text has `==`, `!=`,
  `.contains("…")` and `.starts_with("…")`, a number and a date `==`, `!=`, `<`, `<=`, `>`, `>=`; `and`, `or`,
  `not` and brackets join them. No `=>`, no variables, no functions. It is not valid Balm any more.
- *null or ""*, answered `""`: a rule sees no null, as a variant, a courier, a tracking ID, a Seller SKU or a
  ship-by date that is not there reads as an empty text; with both, each field would have to be known as one or
  the other, and the wrong one would match nothing without a word. `is_empty` goes with it.
- Follows from it, not asked: every saved filter gets its new text once, with the same meaning, by the question
  the start already has for files of an older format
  ([start](../software-design/ui/start.md#older-dates)); a comparison of an item's field outside `items.all` and
  `items.any` is gone, and with it the rule that each one looks at the lines on its own.
- Asked: Q3, whether *hard to check* is about the typed text alone, the boxes kept with one new box for the
  items (the agent's pick), or the text is to be the main way on Sort rules. Q1 was not answered: the two limits
  alone, without counting, until the owner says otherwise.

Look 2 on the proposal (2026-12-31): *"yea i think its better to make it consistent. if its a string then just ==
"" and is it also possible to like a item to .contains(A) and .contains (B)? i will need that filter. e.g. group 1
item contains sepatu & samping, then group 2 item contains sepatu & bediri, or maybe like item contains sepatu,
variant contains samping or something like that, depending on the shop's listing. not every shop has the same
method of listing. bcs in the future there will be 2 types of sepatu (item), and 2 colors each (variant)"*, then
*"i mean hard to check in code, not ui"*.

- Cause: wish, and words (the agent asked whether *hard to check* meant the boxes too).
- The owner's: `== ""` for a text with no value; two conditions on one item, on its name or on its variant, as
  each shop lists it; the boxes stay, the typed text changes (Q3 answered).
- Answered: yes, as conditions inside one `items.all( … )` or `items.any( … )` are about the same item.
- The draft for Review 2 is written, `sort-rule-filter-draft.md` of the reviews, with the coming
  rule of two types and two colours as its hardest case. It asks Q1, counting left out, and Q2, the names
  `variant`, `sku` and `quantity` in a filter for `variation`, `seller_sku` and `line_quantity`.
- The schema-reviewer's first walk, applied before the owner saw the draft: no `item.` in front of an item's field
  (the brackets already say *items*); a label order keeps its names, so `day.toml` becomes 4.1 and read-only still
  looks at every date before **Migrate**; two examples that sorted an order into the wrong group drawn again; the
  type of a sepatu looked for where each shop writes it. The second walk's: after **Migrate** v0.12 opens nothing of
  the data folder (the draft said it still shows the dates); no `!=` on a text, as `not … == ""` says it; the
  hardest case by account, not by shop. The two walks differed on a row on an item's field outside the new box:
  it waits for the screen's look as Q3, drawn on staying as today.

Look 3 on the proposal (2026-12-31), while the draft was being walked: *"its also possible that a shop chooses to
put all under sepatu, then variant contains samping & hitam, or berdiri hitam or something. can the new method
filter this?"*, *"how about if any items' name contain spion or knalpot?"*, then *"okay i think this is decent for
now. for sort rule i think the syntax itself needs to be versioned, maybe as sort_rule_syntax = N. no minor since
usually any changes will cause previous parser to scream error (is this correct?)"*.

- Cause: wish. Both filters were answered in chat as written in the draft's language.
- The owner's: `sort_rule_syntax`, one whole number. Answered: correct, as an older reader cannot pass over a word
  of a filter it does not know.
- Drawn into the draft, the agent's: the line stands in `config.toml` and in each date and covers `filter` and
  `order_by`; today's words are 1, which no file names, the draft's are 2; `config.toml`'s `schema` still goes to
  3.0 this once, as v0.12 passes over a line it does not know; a later change of the syntax raises only the
  number.

Look 4 on the proposal (2026-12-31): *"yea anyway this will be for next version, v0.14. ui would also probably
need to be reworked"*.

- Cause: wish. The rework is for v0.14, the Sort rules screen reworked with it; nothing of it is built in v0.13.
- The draft says v0.14. How the boxes say *every item* and *the same item*, and whether a row on an item's field
  stays on its own (Q3), go to that screen's rework; Search keeps its boxes as today.
- The schema-reviewer's third and last walk, applied before the owner saw the draft: one set of names for an
  item's fields, `variant`, `sku` and `quantity`, in a filter and in a label order alike, as *"variant is the word
  i prefer to use"* ([every screen's texts](#every-screens-texts)) and the syntax number says which names an older
  file holds; **Fix** always takes the batch's own copy; a `config.toml` the reader refuses never reaches the
  **Migrate** card. Left for the owner in chat: a text has `==` and no `!=`, as `not … == "…"` says it.

Look 5 on the proposal (2027-01-01): *"just use common sense. if there is == then why not != and the negation
not? i mean it's pretty much a standard thing to have. anyway it's the draft/spec done?"*.

- Cause: job. The agent took `!=` on a text out because no words of the owner's asked for it, and asked.
- Changed: a text has `==` and `!=`, and `not` stays; the rule for what comes with a thing asked for is in
  [schema rules](schema-rules.md#checked-before-the-owner-sees-it).
- Answered: the draft is whole; it waits for the owner's answers to Q1 and Q2, and is the design only once it is
  written into `software-design/` at the owner's yes.

Look 6 on the proposal (2027-01-01): *"what's q1 and q2"*, then *"what is the counting you mean? quantity? total
qty? i didn't see any form of counting besides total quantity"* and *"yes rename them, original one is totally
ugly"*.

- Cause: words. *Counting* was the agent's word for something no filter does, asked as a question though it would
  serve at most 47 of 31,639 orders. A case that practically never happens gets no question.
- Q2 answered: `variant`, `sku` and `quantity`, in a filter and in a label order. Q1 taken back: a filter does not
  count the items that pass, said in the draft as a limit. Both questions are out of the draft; Q3 waits for the
  screen's rework.
- The owner's answers are [D-RULES-12](../software-design/decisions/rules.md), for v0.14. The design pages keep
  describing v0.13 until it is released; the draft is written into them when v0.14's work begins.

Look 7 on the proposal (2027-01-01): *"you mean count any orders that has item x and their variants, with other
items and then count only the total for item x and it's variants?"*, then *"i have thought of some weird cases
too but i think it's out of scope for now. it needs a proper programming language for that. those can't be purely
represented as expressions only"*.

- Cause: words. *Counting* did not say what was meant: adding up the quantity of the items that pass.
- Answered: yes, that. It stays out, at the owner's word; the draft and D-RULES-12 say it as *adding up the
  quantity of the items that pass* and no longer as *counting*.

Look 8 on the proposal (2027-01-01): *"yea so the main focus is on building a robust expression syntax, a solid
foundation for the future, extensibility"*, then *"anyway not that i need those weird programming-like features
now, so I'll leave it for the future to decide. now just improve it the best that we can, while not gambling on
future needs"* (*"speculating i mean"*).

- Cause: wish. The draft listed the words of a filter and left how they join to *as today*.
- Changed, the agent's: the language is said to be strict. A field comes first and its value after it; whatever
  the list does not hold is a mistake, never guessed at, so a later version can give a new word a meaning without
  changing a saved filter; `items.all` says that the order has items; nothing is in it for a later need.
- A fresh review of the language (awkward texts tried against it) found no word to add and nothing there for a
  later need. Its pin-downs, applied: `!=` is the exact opposite of `==` for every field, so `ship_by != …` also
  takes an order with no date, the one change of meaning, told to the owner (no saved filter names `ship_by`); a
  file of the new format must hold the line `sort_rule_syntax`; *a comparison is read whole, then not, then and,
  then or*; a single `=` and a `courier ==` that names no courier are among the mistakes. The rest (an empty
  text in `.contains`, spaces inside the quotes, a date that does not exist, which neighbours share one
  `items.any` at **Migrate**) is in the builder's notes, written anew as one page.

Look 9 (2027-01-02), no picture shown yet: *"okay i think just implement this in current version"*, then *"btw there is a
schema schange because a new case is found. so this needs to be adjusted"*.

- Cause: wish. The rework goes into v0.13, alpha.14. The agent's reading of the second message, told to the owner to be
  corrected: the new case is the label of two orders, whose `pages.csv` gained `other_order_ids` in between, so a filter's
  `order_id` is every Order ID of the label, and the file gets its name `label-pages.csv` in this migration.
- Built, the boxes, all of it the agent's: **+ Item conditions** adds a box that says *Every item*, *At least one item*, *No
  item* or *Not every item*, and with two conditions *matches all of these* or *matches any of these*. Needs: *"orders that
  contains only XXX"* and two conditions on the same item (look 1 on the proposal).
- Replaced, the agent's own: the *not* tick on every row and box, now an entry of the lists (*does not contain*, *None of
  these*, *is known*); **+ condition** and **+ group** under each box, now **+ Condition** and **+ Condition group** on the
  box's own line; the red ✗ in the count column beside a mistake said in red under it; *Group* and **+ Add group**, now *Groups*
  and **+ New group**, as **+ New rule** of the same screen.
- The ui-reviewer, three rounds. The first two found the whole arrangement at fault: a staircase of frames with a × far from
  its row, a *not* on every line, links at each box's foot of which nobody could tell the box. Drawn again twice. The third:
  the arrangement holds. Applied from it: one width for each column of lists, each × of a box in one column, the boxes as wide
  as their rows, a mistake as wide as the boxes, the cursor in the value of what is added, two shades in the dark look too.
- Not taken from it, with why: the list *All of these* hidden while a box holds one part, because **+ Condition** would then
  move away under the pointer at the second one; the line *Same as the rule: …* under each group, older than this rework.
- The text-reviewer, three rounds. Applied: *Put the text in brackets, like …*, *Type a whole number without quotes, like …*,
  a field's name in quotes in *"name" is a field of an item.*, the changelog's lines.
- Search has the same rows and no **+ Item conditions**: it was to stay as it was (look 4). *Account equals* is a list of the
  accounts, as *Courier equals* is of the couriers.
- Left for the owner, in chat: whether a row on an item's field (*Product name contains sepatu*) stays on its own, meaning at
  least one item, or stands only in a box of item conditions (Q3 of the draft; built as the first, the reviewers' pick is the
  second); a typed filter broken into lines at each outer *and* and *or*; a **Duplicate** on a group; the fields listed under
  *Examples*; the calendar of Search for *Ship by*; *Boxes* beside *Text* (*Form* or *Visual*); *Display name* beside *Product
  name*; *Same as the rule: …* taken out; **Edit file as text**, which does not look like a button; **Save** orange while it is
  off; the group's name kept in view while its boxes scroll.

## Every screen on a big screen

Look 1 (2026-12-16): *"bcs my prod pc used to use a small screen, everything is optimized for that size. now
many things just looks weird on large screen"*. Cause: looks (every screen was drawn and pictured on the small
screen; at 1920 × 1000 a row's name, numbers and buttons stood up to 1700 px apart: Settings, Accounts,
Cleanup, the day's batch rows, the plan's table, the new batch's file list). What changed in alpha.20
([D-UI-45](../software-design/decisions/ui.md)): the day's screens in a centred column of 80 rem, with one
edge for all four and the scroll bar's room kept, so nothing moves sideways from step to step; each panel as
wide as its content (60, 56 or 80 rem). Found on the way: Settings › Version support showed parser.toml 1.0 as
saved by alpha.16 to alpha.15; star marks in the 0.10 changelog entries showed as stars.

The ui-reviewer's pass on all fifteen screens, taken: the column's left edge moving between the day's
screens, the stars, Check data still spread at 80 rem (60 now). Not taken, as not asked and older than this
change: panels as tall as their content (with the owner's 42 dates Cleanup and Check data fill the window,
and a panel that changes height from tab to tab jumps), a blank box before **Print**, the left-out counts worded
differently from screen to screen, the hash and versions on the day summary, the plan's small parts (*Use*, a
lone ▸, two **Change**), the changed orders' block, a sticky foot on New batch and the plan, Search's label
column cut on the small screen, Cleanup's words.

**What to learn.** A screen is pictured at every size the owner uses, the biggest first; a fault found on one
screen is looked for on all of them in the same round.

Look 2 (2026-12-25), told after alpha.7 that the **Add** button stood higher than its boxes and a window's
right margin was wider than its left: *"fix those layout problem"*.

- Cause: looks. The scroll bar's room was kept at the right only, and a button and a box had their own paddings.
- The agent's: that room kept on both sides, on every panel and the day's column; one padding token for
  buttons and boxes, the date box trimmed to it. The same kind of fault fixed where the pictures showed it: the
  search rows' second box of one width, every date's count at one place, the Sort rules' bar as wide as its
  cards.
- Found on the way: closing Sort rules before it had loaded asked to discard changes nobody made.

## Check data

Look 1 (2026-12-16), on alpha.16: *"when i press stop, make a button to continue checking where i left off. the
button should just be named check all to prevent misunderstanding. then after i press name on a date, it
unexpectedly proceed to auto check the others. this unexpected auto check has happened before, it should be fixed
and never happen again."* Causes: job (naming started a check the owner did not press; **Check** after **Stop**
started over), words (**Check** over the dates read like the row's **Check**).

What changed in alpha.17 ([D-APP-63](../software-design/decisions/date-files.md)): **Check all**, which after
**Stop** carries on with the dates left; **Name** checks nothing and marks each date *1 courier logo named: check
again*. The rule went into [UI rules](ui-rules.md): nothing runs that the owner did not press.

## Warnings after a read

The card on New batch and Sort, built in 0.10.0-alpha.12
([D-UI-39](../software-design/decisions/ui-screens.md)). Asked for beforehand: *"WHEN SHOWING WARNINGS OR ERROR,
NEVER SHOW A WALL OF TEXT OR MESSY TEXT. IT HAS TO BE DISPLAYED NICELY."* Look 1 (2026-12-16): *"it isnt like what
i expected. looks ugly at first glance, but i need to look more into it"*.

What the pictures show (the builder's reading, not the owner's words):

- The owner's typed list became a bulleted list, up to eight whole lines in amber, none more important than another.
- The counts stand inside the sentences, some at the start and some in the middle, so they cannot be compared.
- **Details** opens a table that scrolls inside a page that scrolls, and no line of the summary leads to its rows.
- The file list does not say which file has the problems.

## Repeated orders

Look 1 (2026-12-14): what each choice meant was unclear, *"the ui itself is a bit confusing"*, and *"this ui doesnt
fit well for both cases. it needs rework"*. Settled on the file list instead
([D-UI-35](../software-design/decisions/ui-screens.md)).

## Summary, the picks

All in one evening, 2026-12-09 ([D-UI-31](../software-design/decisions/ui-screens.md)).

| # | The owner asked for | Cause | Built |
|---|---|---|---|
| 1 | The table looks ugly, a better layout | looks | Variations in boxes side by side, 502219f |
| 2 | Harder to see than the table: the table back, the item's name on every row | looks, lost | 88320b1 |
| 3 | An opened item's variations too far from their units: like a tree | looks | With lines from the item, 5390cff |
| 4 | A tree without the lines | words | Indented only, 6bbfd92 |
| 5 | Cards of the variations, drawn on the owner's asking: uglier than expected | wish | Dropped, the table kept |

**Not to be drawn again:** variations in boxes side by side; lines from an item to its variations; a card for each
variation; a blank under a repeated item's name.

**What would have saved the most:** pictures of three arrangements in the first answer, not one build at a time.

## PDF viewer

0.9.0-alpha.6 to alpha.9 ([D-UI-26](../software-design/decisions/ui-screens.md)).

| # | The owner asked for | Cause | Built |
|---|---|---|---|
| 1 | Just wide enough for the page, not the whole window; the button *Open with default app* | looks, words | 6f8c6e2 |
| 2 | A little wider: on a label's width **Print** was only in the ⋯ menu | lost | 8724074 |
