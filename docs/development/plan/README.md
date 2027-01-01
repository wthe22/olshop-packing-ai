# Plan

Only the unfinished work. A finished task is deleted from this folder in the commit that finishes it; a
finished phase moves to `archive/`. Phase and task numbers live only here.

The status block holds the handoffs since the last release, newest first. A release moves them to
`docs/archive/` in its commit, so the block stays short.

## Status (2026-12-29)

- **Handoff of 2026-12-31 — the rules for words, after Reprint's looks 12 to 18.** Every text of a changed screen
  is reviewed, those in no picture too; a control and its tooltip never name what they sit on; a control the
  screen already has is drawn the same way again ([UI rules](../ui-rules.md#few-looks);
  [UI log](../ui-log.md#reprint), under look 18). What to look at: the summary in chat, and from the next screen
  on the list of new or changed tooltips under its pictures. Where to answer: in chat. The rule on whose a thing
  is ([UI rules](../ui-rules.md#before-building)) is the agent's proposal, asked for by the owner and still the
  owner's to turn. Done at the owner's word: the nine faults the changed reviewer found in Reprint's texts
  that no picture had shown, and the keys ← and → for the pages of the whole PDF ([UI log](../ui-log.md#reprint), look
  19; what to answer is in chat). Done since for every
  screen ([UI log](../ui-log.md#every-screens-texts)).
- **Before the stable v0.13** (the owner, 2026-12-31): *"this round is more on optimization, preparation for stable release. there is
  only 1 feature id like to change tho before the stable release, which is the sort rule. it has limitations and i want to rework
  it, but on another session"*. Then, the same day, in that session: *"yea anyway this will be for next version, v0.14. ui would
  also probably need to be reworked"*. So: no new feature in v0.13, and nothing of the sort rule rework is built in it.
- **Handoff of 2027-01-01 — one label for two orders: built, and a question on the summaries.** Built at the owner's *"everything is
  okay except for stats/summary"*: both Order IDs kept, either one finds the label, *labels* on Day, Sort, Cleanup and Search
  ([D-LABEL-37](../../software-design/decisions/label.md), [UI log](../ui-log.md#labels-in-place-of-orders)). Summary, Day summary and
  Stats built too, at the owner's *"yes ... its better to say combined"*: orders for what was sold, labels for what is packed, *combined* on
  Inputs and each batch's head, `summary.toml` 1.1 ([D-APP-76](../../software-design/decisions/date-files.md)), in the same alpha as
  `pages.csv` 1.1. Left: why a group's row says *22 contents* where *Order contents* says
  *15 contents* for the same labels, and the owner's look at the pictures `tmp/look-two-orders/` 11 and 12; what both reviewers
  passed on is in the UI log, look 4. Its changelog lines are in the handoff for alpha.13 below.
  Passed on with it, unanswered: Day counts a group's different contents and Sort the rows it opens, so the two differ where the label
  order splits one content (48 of 1,707 group PDFs of the owner's data); *All orders go into one PDF* stands on Sort and Sort rules
  alike, so it was left for the rework.
- **For v0.14, the owner's word: the sort rule rework.** Its questions are answered
  ([D-RULES-12](../../software-design/decisions/rules.md)); the owner's words on what limits it, the counts and the
  owner's looks at the proposal are in the [UI log](../ui-log.md#sort-rules). The draft,
  [sort-rule-filter-draft.md](../../reviews/sort-rule-filter-draft.md): a filter written with `.contains()` and `and`, an
  item's fields inside `items.all( … )` or `items.any( … )`, the owner's `sort_rule_syntax = 2` in `config.toml` (3.0) and
  in each `day.toml` (4.1), migrated by the start's card. Nothing of it is in v0.13, and the design pages keep describing v0.13 until it is released. When v0.14's
  work begins: the owner's yes to the draft as a whole is asked first (of what chat showed the owner said *"okay i think this
  is decent for now"*; the draft itself may not be read yet); then it is written into `software-design/` and deleted; the
  Sort rules screen is reworked on drawings for the owner's look, with Q3 (how the boxes say *every item* and *the same item*)
  and the open words of alpha.12's list (**+ group**, **Boxes**, *Display name* beside *Product name*,
  [UI log](../ui-log.md#every-screens-texts)); then all of it is built in one v0.14 alpha with its migration, which also gives `pages.csv` its new name, `label-pages.csv`
  ([D-LABEL-37](../../software-design/decisions/label.md)). The builder's
  notes are in `tmp/sort-rule-filter-notes.md`.
- **Handoff of 2026-12-31 — for v0.13.0-alpha.13: the owner's answers on alpha.12's texts, and three faults.** *Variant* for
  *Variation*, *Data was changed outside the app or damaged*, *100 orders found so far*; Search's export, the two **Cancel**
  buttons and **Delete All PDFs** ([UI log](../ui-log.md#every-screens-texts), the owner's answers). Not built: the owner says
  when. The build writes its changelog entry, under *New batch*'s area *Reading labels*: `[Improved] Cancel asks before it
  drops the files listed`; under *Search*: `[Fixed] A cancelled export keeps the file that was there` and `[Improved] One word,
  Variant, for what the platform calls Variation`; under *Sort rules*: `[Improved] Cancel asks before it drops changes`; under
  *Whole app*: `[Fixed] Delete All PDFs while a PDF is open leaves the date ready to be cleaned up again`. The other questions
  of alpha.12's list wait for the owner. From the bug review before the stable version, also for alpha.13: under *New batch*:
  `[Fixed] Amend keeps an order picked over the one an earlier batch of the date saved`, `[Fixed] A picked copy stays picked
  when an Order ID is typed on another page`, `[Fixed] A PDF dropped just as a read ends is no longer lost`, `[Fixed] Amend no longer lists
  its own PDFs a second time when they are added again`, `[Improved] An answer to a problem of a big batch shows sooner`; under *Day*:
  `[Fixed] An amend or a revert is refused when the other PC amended the same batch meanwhile`; under *Whole app*: `[Fixed] A
  screen opened while labels are read stays open when the read ends`, `[Fixed] A date saved by a newer version is never written
  over`, `[Fixed] Delete Output PDFs keeps PDFs that cannot be made again`; under *Search*: `[Fixed] An order in two batches of a
  date opens one card at a time`; under *Parse rules*: `[Fixed] A keyword typed twice no longer breaks the label profiles`;
  under *Cleanup*: `[Improved] The page opens four times as fast`. From the owner's answers of 2027-01-01, under *Whole app*: `[Fixed] A
  data folder that was moved or renamed is no longer replaced by an empty one: it can be chosen where it is now`; under *Day*: `[Fixed] The day summary counts an
  order saved in two batches once`; under *Stats*: `[Improved] Save to PDF is grey while labels are read`; under *Reading labels*: `[New]
  A label of two orders keeps both Order IDs`; under *Search*: `[New] Either Order ID of such a label finds it, and the export has both`; under
  *Reprint* and *Reminders*: `[New] Either Order ID of a label of two orders finds it`; under *Day screen*, *Sort screen* and *Search*: `[Changed] N orders is
  now N labels`; under
  *Summary* and *Stats*: `[Changed] Orders for what was sold, labels for what is packed` and `[New] Inputs and each batch say how many orders
  are combined into another's label`; under *Settings*: `[To do, Fixed] Check data adds the second Order ID of labels saved before: press Check all, then Fix`.
- **Handoff of 2026-12-31 — v0.13.0-alpha.12: Reprint gone through page by page, and clearer texts.** Built at the owner's
  *"then build exe and send it here"*. What to try: in **Reprint**, **‹**, **›** and **×** over the chips, the arrows with a
  bar to the first and the last page, the keys ← and → after a click outside the boxes, **Add** at its new place beside the
  page's IDs, and **Mark as done** once the list is empty ([UI log](../ui-log.md#reprint), looks 12 to 20); on every other
  screen the messages, the labels and the tooltips, before and after in a table a screen in chat
  ([UI log](../ui-log.md#every-screens-texts)). Where to answer: in chat.
- **Handoff of 2026-12-30 — v0.13.0-alpha.11: an interrupted operation opens its own screen and asks *Try again?*** What to look
  at: the pictures sent in chat. Where to answer: in chat. Not built: the owner says when.
- **Handoff of 2026-12-30 — v0.13.0-alpha.10: Open in Read-only beside a resumed save's PDF errors.** What to look at: the
  picture sent in chat. Where to answer: in chat.
- **Handoff of 2026-12-30 — v0.13.0-alpha.9: the card of an interrupted save guides.** Each state says what can be done;
  **Resolve Error** on top; no restart. What to look at: the pictures sent in chat. Where to answer: in chat.
- **Handoff of 2026-12-30 — v0.13.0-alpha.8: a date with an interrupted save is named.** The owner's words: *"i didnt
  think of the case of partial edit or inconsistent state. this should be mentioned too, especially if read only is
  selected"*. What to look at: the pictures sent in chat. Where to answer: in chat.
- **Handoff of 2026-12-30 — v0.13.0-alpha.7: the card of an interrupted save.** The owner's title, line and three
  buttons, **Discard**, **Open in Read-only**, **Resume Operation**. What to try: nothing by hand, as it needs a save
  cut off; the picture sent in chat. The dark theme's text is softer on every screen: whether it is soft enough.
  Where to answer: in chat.
- **Handoff of 2026-12-30 — v0.13.0-alpha.6: Search finds the orders of no account.** The owner's words: *"that search
  method should be added"*. What to try: Search, *Account · equals*, *No account*, the last of the list. Where to
  answer: in chat.
- **Handoff of 2026-12-30 — v0.13.0-alpha.5: the questions in the owner's words.** The owner's words: *"use proper
  english"*, with the texts to use. What to try: **Amend**, **Revert**, **Cleanup**, **Fix** in Check data, **Delete** of
  an account and of a reminder ([UI log](../ui-log.md#the-words-of-dialogs-and-messages)). Where to answer: in chat.
- **Handoff of 2026-12-29 — v0.13.0-alpha.4: long messages cut short.** The owner's words: *"too long. people need to
  think what this is"*, *"check other texts too"*. What to try: **Amend** and **Revert** on the newest batch (each can
  be cancelled), **Cleanup**, the hints in Settings, Shops and Parse rules
  ([UI log](../ui-log.md#the-words-of-dialogs-and-messages)). Where to answer: in chat.
- **Handoff of 2026-12-29 — v0.13.0-alpha.3: the words of the dialogs and messages.** The owner's words: *"dialogs or
  messages, check the wordings again"*. What to try: **Revert** and **Amend** on the newest batch (each can be
  cancelled), and a day's work ([UI log](../ui-log.md#the-words-of-dialogs-and-messages)). Where to answer: in chat.
- **Handoff of 2026-12-29 — v0.13.0-alpha.2: unsaved rules and shops asked about when the window closes.** The
  owner's answer: *"yes add save/discard/cancel"*. What to try: change a sort rule, a shop or a parse rule, then
  close the window, and press another tab: both ask *Save the changes?*
  ([UI log](../ui-log.md#the-save-and-changes-not-saved)). Where to answer: in chat.
- **Handoff of 2026-12-29 — v0.13.0-alpha.1: the whole repository made faster and simpler.** The owner's words:
  *"next version will be full repo optimizations"*, *"all goes to v0.13"*, *"alphas should not be slow"*. All that the
  review found is built; the changelog says what the owner sees of it. No stored file
  changed its shape, so nothing migrates. What to try: a day's work, most of all a read of many labels, another date
  opened during it, **Save batch**, a summary PDF, Search over many dates. Look at the save's dialog, and at *Edit
  file as text* in Sort rules ([UI log](../ui-log.md#the-save-and-changes-not-saved)). Where to answer: in chat. A
  fault is fixed in the next alpha.
- **Handoff of 2026-12-29 — v0.12.0 released.** At the owner's *"make release build"*: the program is
  v0.12.0-beta.2's, only the version changed, built on the PC (`var/packing-0.12.0.exe`) and tagged `v0.12.0`. No
  stored file changed its shape since v0.11.0, so nothing migrates. Its changelog entry sums up the 9 alphas
  and 2 betas; the handoffs since v0.11.0 moved to
  [the archive](../../archive/handoffs-to-v0.12.0.md). What to try: a day's work on it; Settings › About says
  *v0.12.0*. Where to answer: in chat. A fault found is fixed in v0.13.
- **To ask the owner:** whether the title of a past date should also show that **Read only** is off, as the
  switch is out of view from the top ([UI log](../ui-log.md#a-past-date-read-only)).
- **Reprint has no D- number yet** ([UI log](../ui-log.md#reprint)): the owner's *yes* to the feature in use
  gives it one in `decisions/app-features.md`.
- **Not in v0.12.0: the logos' pictures** ([D-APP-70](../../software-design/decisions/app.md)), chosen and not
  built. The draft, [logo-pictures-draft.md](../../reviews/logo-pictures-draft.md), waits for the owner's answer
  to Q4 (a removed logo's picture file kept or deleted) and the owner's yes; then it is written into
  `software-design/` and `decisions/` (D-APP-52 gets Check's one write) and built in an alpha. It needs no
  migration.
- **Not in v0.12.0: Search reads only what its filter needs** (the owner's words of 2026-12-18: "let it be at
  v0.11a"): no date's file read that cannot change what it finds. Search still reads every file of each date
  of its range ([search](../../software-design/app/search.md#reading-the-dates)).
- **To ask the owner:** removing **Read labels again**, and a change writing only the files that differ, came
  with the date files' draft the owner said to build, with no words of the owner's of their own.
- **Open from the owner's first look:** the warnings are not as expected, [R-UI-61](../../reviews/ui.md),
  drawn again by [UI rules › Few looks](../ui-rules.md#few-looks).

## Where to work

A **local** session on the owner's PC (Windows, Git Bash): it runs the checks and
commits, and runs `tools/make-portable.sh` when the owner says to build. A cloud session cannot run commands on the PC; it can only read and write files there.

Outside Windows the summary PDF tests fail, because the summary writer loads its fonts from
`C:\Windows\Fonts` (16 tests of `packing-pdf`, `packing-batch` and `packing-app`); that is not a regression.
