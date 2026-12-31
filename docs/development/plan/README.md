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
  19; what to answer is in chat). In work in a session of its own: the same pass over the other screens.
- **Handoff of 2026-12-31 — for v0.13.0-alpha.12: Reprint's list gone through page by page.** **‹**, **›** and
  **×** over the chips, the title *Pages to reprint*, and **Mark as done** once the list is empty
  ([UI log](../ui-log.md#reprint), looks 12 to 18). What to look at: the pictures sent in chat. Where to answer: in
  chat. Not built: the owner says when; the build takes the version to alpha.12 and
  writes its changelog entry, under *Reprint*: `[New] Arrows go through the pages to reprint`,
  `[New] An X beside them takes the page shown off the list, also out of a range`,
  `[New] Mark as done when the list is empty`, `[New] The keys ← and → turn the pages of the PDF` and
  `[New] Arrows to the first and the last page of the PDF`; under *Day screen*:
  `[Fixed] Sent goes at once when Printed is ticked or its X is pressed`; under *Whole app*:
  `[Improved] Tooltips no longer repeat the name of what they point at` and
  `[Improved] Clearer messages and tooltips`.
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
