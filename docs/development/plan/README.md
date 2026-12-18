# Plan

Only the unfinished work. A finished task is deleted from this folder in the commit that finishes it; a
finished phase moves to `archive/`. Phase and task numbers live only here. The code rules apply to every
task: a task report states *size gate passed, no new lint suppression, coverage not lower*.

The status block holds the handoffs since the last release, newest first. A release moves them to
`docs/archive/` in its commit, so the block stays short.

## Status (2026-12-17)

- **Handoff of 2026-12-18 — the date files draft, review 2.** [day-toml-draft.md](../../reviews/day-toml-draft.md)
  now has the four faults the owner agreed to fixed, and those a second reviewer found, walked five times. The
  owner reads its two *Filled in* sections and answers Q1 to Q5 at its end in chat (Q6 to Q8 can wait). Each answer goes into the draft
  (review 3), then the reviewer walks it again; nothing is built until the owner says the draft is ready.
- **v0.11 is built on branch `v0.11`, in this checkout, once v0.10.0 is released** (the owner's words of
  2026-12-18: "do it here"). The owner's words of 2026-12-17: "start a new branch for v0.11 dev", "schema
  change and major breaking stuffs should be v0.11". `main` stays v0.10 until its release: only changes that
  touch no stored data and no screen's workflow. **Not started:** the owner's words of 2026-12-18: "wait stop
  dev first"; the date files wait for the owner's draft ("still drafting"), the reminders' file name is open
  ("tbd").
- **Next, once v0.10.0 is released: v0.11, reminders** ([v0.11-reminders.md](v0.11-reminders.md)). The
  owner's words of 2026-12-17: "this will only be a plan for the future": nothing of it is built in a
  v0.10 build. The owner chose a new file for the reminders, its name still open
  ([Q-APP-30](../../software-design/questions/app.md)), and a reminder marked done when its order is saved
  ([D-APP-66](../../software-design/decisions/reminders.md)).
- **v0.11 also: a review of `day.toml`'s schema** ([Q-APP-31](../../software-design/questions/app.md)): the
  warnings and errors as data, not messages kept twice; the left-out pages per input. The owner's words of
  2026-12-17: "all schema changes go to next version, v0.11. then for this release only ui changes"; "i need
  a thorough review of day.toml schema". It opens v0.11, before the reminders' code, so every change to the
  date's files is one migration.
- **v0.11 also: Search reads only what its filter needs** (the owner's words of 2026-12-18: "let it be at
  v0.11a"): no date's file read that cannot change what it finds; the date files' draft names what each
  filter reads ([day-toml-draft.md](../../reviews/day-toml-draft.md), *Who reads what*).
- **v0.11 also: check the code of a one-off group** (Sort screen › **Add group**). The owner's words of
  2026-12-17: "note this down for v0.11 check". A code in `config.toml` must be 1 to 3 letters or digits,
  once in its rule ([config.md](../../software-design/rules-file/config.md)); a one-off group's code is taken
  as typed (`app/src-tauri/src/commands/batch/plan_view.rs`, `PlanEdit::Add`): no length or character check,
  none against the other groups' codes. It goes into the group PDF's name and `orders.csv`. Done: the same
  check as the rules file, the refusal shown in the Add group form, with a test.
- **Open from the owner's first look:** the warnings are not as expected, [R-UI-61](../../reviews/ui.md),
  drawn again by [UI rules › Few looks](../ui-rules.md#few-looks).
- **Handoff of 2026-12-17 (latest) — v0.10.0-beta.4: a hash that does not match only warns.** The
  owner's words of 2026-12-17: "dont enforce hash match, just warn. i cannot create dummy data set because
  of this", "i mean data file like day.toml or something", and all three of the date's hash checks when
  asked ([D-APP-68](../../software-design/decisions/date-files.md)). A changed `orders.csv` or
  `order-contents.toml` is read as it is with the yellow card's warning, and **Accept** is gone; a changed
  input PDF is used as it is; a `hash_sha256` that is not a SHA-256 is read; a `day.toml` edited by hand,
  its seal wrong or missing, is read with the same warning. A missing file or input still
  stops, and a file that does not agree with `day.toml` is still damage. No stored data's shape changed; no
  migration. What to try: a copy of a date with `orders.csv` edited and an input PDF swapped for another:
  the date opens, warns, and a mark or an amend saves. Where to answer: in chat.
- **Handoff of 2026-12-17 — v0.10.0-beta.3: a courier's ID, set and shown; New courier
  alone.** The owner's words of 2026-12-17: "when creating new courier, there is no way to set courier id",
  "there is no way to see courier id", "new courier forces me to enter tracking id. it doesnt make sense. i
  should be able to just create a new courier without label profile", "check again all ui flow of parse
  rules" ([D-UI-48](../../software-design/decisions/ui-screens.md)). Found in the walk and fixed too: the
  couriers not A–Z; a new label profile not savable as it opened. The builder's reading, to confirm: the ID
  never changes once saved (saved orders and sort rules name it), and the read's questions' New courier asks
  it too. No stored data changed; no migration. What to try: Parse rules › Couriers, the *Courier ID* column;
  **Edit** › **+ New courier**, type a name, change the drafted ID, type one already used; save with no
  label profile; then add one with the courier's **+** under Label profiles and save it as it opens. Where to
  answer: in chat. With each answer: change the part named ([UI log](../ui-log.md#parse-rules), look 7).
- **Handoff of 2026-12-17 — v0.10.0-beta.2: each input's orders, pages left out and warnings;
  schema changes only in an alpha.** The owner's words of 2026-12-17: "at summary, inputs should also display
  order count and number of left out pages, and warnings/errors per pdf", "dont include written row and left
  out details", "did you make the warning/error hidable too?", "dont put the warnings/errors as a column"
  ([D-LABEL-36](../../software-design/decisions/summaries.md)); "breaking schema changes are only allowed on
  alpha versions" ([D-APP-67](../../software-design/decisions/versions.md)). New UI rules: *Space is shared
  out, never given*, *A rare thing never gets a column*. No stored data changed; no migration. What to try:
  a batch's and a day's **Summary** › Inputs, in a small window too: the count under a file's name opens its
  errors and warnings, **Hide** under a long list; a day batch's line counts its own; **Save PDF**, a file
  of many warnings going on over the page. Where to answer: in chat. With each answer: change the part named
  ([UI log](../ui-log.md#summary-inputs), look 4).
- **Handoff of 2026-12-17 — v0.10.0-beta.2: logos by their hash; Try disabled; the tabs stay;
  Check of the 7 dates before.** The owner's words of 2026-12-17: "i cant move a known logo between label
  profiles. make the hash also visible in edit mode. only in edit mode. check if there are any other gaps in
  editing", "when reading pdfs if any all enabled profile cannot match a page/label, offer to match from
  disabled profiles too", "scrolling will making the top bar at parse rule go up. make it still stay"
  ([D-UI-46](../../software-design/decisions/ui-screens.md), [D-APP-65](../../software-design/decisions/app.md));
  "the check option is supposed to be there on adding batch even before reading. then after saving too on day
  screen, just a simple check button", "checking per day would be better"
  ([D-UI-47](../../software-design/decisions/ui-screens.md)). Gaps found and closed: a logo could not be
  added, so a new profile got none; the images that are not couriers could only be forgotten all at once. No
  stored data changed; no migration. What to try: Parse rules › Label profiles › **Edit**, make a profile of
  a courier, add a logo's hash from another profile, × it there, switch the new one off; **Not couriers** at
  the end of the list; scroll a long table. Read labels the off profile names: **Try disabled**, **Use**,
  **Back**, **Enable**. Tick *Check the 7 dates before* beside **Read labels**; press **Check** on a saved
  date. Where to answer: in chat. With each answer: change the part named in the next beta
  ([UI log](../ui-log.md#parse-rules), look 5; [Try disabled](../ui-log.md#try-disabled);
  [The dates before](../ui-log.md#the-dates-before)).
- **Handoff of 2026-12-17 — v0.10.0-beta.1: the first beta.** The owner's words of 2026-12-17,
  on alpha.20: "seems good. release as beta". The program is the same as v0.10.0-alpha.20; only the version
  changed, and the next builds of 0.10.0 are `0.10.0-beta.N`. No stored data changed; no migration. What to
  try: Start and Settings › About show *v0.10.0-beta.1*; **View Changelog** shows the beta.1 entry on top; the
  tries of alpha.19 and alpha.20 below still apply. Where to answer: in chat.
- **Handoff of 2026-12-16 — v0.10.0-alpha.20: every screen keeps its rows together on a big
  screen.** The owner's words of 2026-12-16: "now many things just looks weird on large screen"
  ([D-UI-45](../../software-design/decisions/ui.md)). The day, a new batch, the plan and the day summary stand
  in a centred column with one edge; Search, Stats, Accounts, Settings, Cleanup, Check data and the changelog
  are centred panels as wide as their content; a smaller window looks as before. Also fixed: Settings ›
  Version support for the old `parser.toml`, and star marks in the changelog. What to do: use the program
  maximized and windowed for a day's batch, and open each panel. Where to answer: in chat. With each answer:
  change the part named, in the next alpha ([UI log](../ui-log.md#every-screen-on-a-big-screen), look 1; the
  reviewer's older findings not taken are listed there).
- **Handoff of 2026-12-16 — v0.10.0-alpha.19: Parse rules View / Edit; Sort rules buttons by their
  group; panels fit a big screen.** The owner's words of 2026-12-16: "on save, stay on this view", "just make a
  button on top for edit/view … its not possible to select and copy the text", "the add button right aligned
  with just a + icon", "the column size looks weird", "why even add + button on view mode"
  ([D-UI-44](../../software-design/decisions/ui-screens.md)); "at sort rules, if the screen is big, the move up,
  down, delete button becomes so far on the right", "many things just looks weird on large screen", the
  screen 1920×1080 at 100 % ([D-UI-45](../../software-design/decisions/ui.md)). Viewed, the couriers and
  profiles are tables with no button, text free to copy; **Edit** puts the form beside the list, a courier's
  **+** and **+ New courier** there; **Save** stays, **View** leaves. A Sort rules group's ↑ ↓ 🗑 stand right
  after Boxes / Text. What to do: on Parse rules copy a pattern, press **Edit**, save a change, add a profile;
  on Sort rules look at a group's buttons with the window wide. Where to answer: in chat. With each answer:
  change the part named, in the next alpha ([UI log](../ui-log.md): Parse rules is at look 4, Sort rules at
  look 1).
- **Handoff of 2026-12-16 — v0.10.0-alpha.18: label profiles compared in one table; `parser.toml`
  1.0 migrated.** The owner's words of 2026-12-16: "show more infos there. now its tiring to check each profile
  by pressing change", "name the label profile "Default" for all of them", "info comparing should be a higher
  priority", "displayed like inline code blocks", "just open edit view on row press", "for editing, i think 1
  is good. i would also like a save, discard/reset, cancel" ([D-UI-43](../../software-design/decisions/ui-screens.md));
  "the app needs to be able to migrate from v1.0 to v2.0" ([D-APP-64](../../software-design/decisions/app.md));
  "is the profile names sorted? it better be … i mean at the ui", plain A–Z.
  Label profiles is one table, each courier with its profiles under it, A–Z; a row opens its form beside every
  profile; **Reset** on the forms; new couriers get a profile named *Default*. The start migrates a 1.0
  `parser.toml`, keeping the old file as `parser 1.0.toml`. Builds alpha.16 and alpha.17 refuse a file where
  two couriers each have a *Default*: update every PC together. What to do: start a copy of the live install
  with this build, press **Migrate**, then on Parse rules compare the profiles and open a few. Where to
  answer: in chat. With each answer: change the part named, in the next alpha ([UI log](../ui-log.md): Parse
  rules is at look 3).
- **Handoff of 2026-12-16 — v0.10.0-alpha.17: Parse rules in tabs and tables; Check all.** The
  owner's words of 2026-12-16: "the couriers could just use table layout … i dont like that its a dialog
  inside a bigger dialog … the use should just be enable or something", "make the enable or disable
  separate … on top" ([D-UI-42](../../software-design/decisions/ui-screens.md)); "make a button to continue
  checking where i left off … named check all … after i press name on a date, it unexpectedly proceed to
  auto check the others" ([D-APP-63](../../software-design/decisions/date-files.md)). Parse rules has a
  tab a part; couriers and profiles are tables; a courier or a profile is edited in place, the *Enabled*
  switch on top. Check data's **Check all** carries on after **Stop**; **Name** checks no date. What to
  do: on Parse rules change a profile and switch it off; on Check data press **Stop**, then **Check all**,
  and **Name** a logo. Where to answer: in chat. With each answer: change the part named, in the next alpha
  ([UI log](../ui-log.md): Parse rules is at look 2).
- **Handoff of 2026-12-16 — v0.10.0-alpha.16: `parser.toml` 2.0, label profiles.** The
  owner's words of 2026-12-16: a product name "might contain this word"
  ([D-LABEL-35](../../software-design/decisions/label.md)); ship by "use format", "use description
  everywhere", "enabled = false as if that entry doesnt exists", "add name", "bump version but only once",
  "make sure app can read future schemas", "just say rename/backup file"
  ([D-APP-62](../../software-design/decisions/app.md)). Labels are read from their label part; couriers are
  named by label profiles; rules are tried in order. What to do: start `var/`, rename its `parser.toml` as
  the start says, start again, then on Parse rules change a profile, switch one Off and read a batch. Where
  to answer: in chat. With each answer: change the rule or screen named, in the next alpha.
- **Handoff of 2026-12-16 — v0.10.0-alpha.15: Check data closes its gaps.** The owner's words of
  2026-12-16: "the check should allow fixing any records that the previous app doenst parse correctly",
  then "sure, close the gaps" ([D-APP-61](../../software-design/decisions/date-files.md)). Check data pairs
  each order with its label by its page: an Order ID read wrong shows as *Order ID: … → …* and **Fix**
  writes the label's. Pages that read differently now are listed and left as saved. What to do: run
  **Check** on a copy of the data folder and look at any *Order ID* line or *pages read differently now*.
  Where to answer: in chat. With each answer: change the line or the Fix named, in the next alpha.
- **Handoff of 2026-12-16 — v0.10.0-alpha.14: Parse rules; the Plan screen is Sort.** The
  owner's words of 2026-12-16: "i want a view dedicated for parser.toml related things, so the settings page
  is not bloated … also build ui for them" ([D-UI-40](../../software-design/decisions/ui-screens.md)), and
  "dont name the page as plan, name it sort" ([D-UI-41](../../software-design/decisions/ui-screens.md)).
  **Parse rules** in the title bar holds every part of `parser.toml` in boxes: each courier (name, tracking
  ID, caption, printed words, **Forget** its logos, **Delete** unless a sort rule picks it), the images that
  are not couriers, the Order ID forms, the ship-by captions and the packing-list words. Settings has no
  Couriers group. What to do: on a copy of the data folder, change a courier and a list, forget a logo and
  read a label of it, and delete a courier no sort rule picks. Where to answer: in chat. With each answer:
  change the screen or rule named, in the next alpha.
- **Handoff of 2026-12-16 — v0.10.0-alpha.13: one Instant courier; the reading rules in
  `parser.toml`.** The owner's words of 2026-12-15: merge the instant couriers "as a single courier:
  instant"; "kode pengambilan is a tracking ID"; more rules into `parser.toml`; Gojek its own courier,
  checked against the platform's export ([D-APP-60](../../software-design/decisions/app.md)). An instant
  label's pickup code is read after `Kode Pengambilan`; `GKS` names Gojek, every other instant label is
  Instant. The Order ID forms, ship-by captions and packing-list text are in `parser.toml`; the tag
  question is gone. What to do: add the lines **Read labels** shows to `parser.toml`, add `instant`
  where a sort rule filters on Gojek and Grab, then read an instant label. Where to answer: in chat. With
  each answer: change the rule named, in the next alpha.
- **Handoff of 2026-12-15 — v0.10.0-alpha.12: one page the app cannot read never stops the
  batch.** The owner's rule set of 2026-12-15, which replaced Q-APP-29
  ([D-APP-59](../../software-design/decisions/app.md), [D-UI-39](../../software-design/decisions/ui-screens.md),
  all of it in [outcomes](../../software-design/workflow/outcomes.md)). A file that cannot be read is
  marked and greys **Read labels**; a page that cannot be read is asked about (Order ID, tracking ID,
  courier: **Skip**, **Skip all**, **Abort**) or left out and listed on the Day card (`day.toml` 3.2, one
  migration); the warnings are one card counted by kind, with **Details**; nothing to warn about opens the
  Plan screen. What to review: the screenshots sent in chat, then on a copy of the data folder: read
  `testdata/labels-problems.pdf`, answer and skip the questions, save, and see **Left out ▸**; add a text
  file renamed `.pdf` and the same file twice. Where to answer: in chat. With each answer: change the
  screen or rule named, in the next alpha.
- **Handoff of 2026-12-15 — v0.10.0-alpha.11: New courier, and couriers in Settings.** The
  owner's words of 2026-12-15: "i want a ui for creating new courier"; "you draft the regex then i fix it
  if its wrong"; "Also a Couriers card in Settings"
  ([D-UI-38](../../software-design/decisions/ui-screens.md)). The logo question has **New courier**: a name and a tracking ID regex drafted from the label, with a
  line saying whether it fits; **Add** writes the courier into `parser.toml` and names the logo. Settings
  has **Couriers**: each with its form, **Change** and **Add**. What to do: on a copy of the data folder,
  take a courier's logo out of `parser.toml`, read one of its labels, press **New courier** and check the
  drafted form; in Settings, change a courier's form and add one. Write anything wrong in chat.
- **Handoff of 2026-12-15 — v0.10.0-alpha.10: JNE labels; a shop question can be skipped.**
  The owner's input PDF of 2026-12-15 held a JNE label whose shop, already in an account, was asked about
  after every answer ([D-LABEL-34](../../software-design/decisions/label.md)); and the owner's words: "it
  should be savable even if no account match right? order.csv, day.toml, order-contents.toml doesnt require
  it" ([D-APP-58](../../software-design/decisions/accounts.md)). The sender is now also looked for in the
  caption's own run, so the JNE label finds its shop. The shop question has **Skip**: its orders save under
  No account with the shop as read. A new data folder knows JNE (`TG` + 10 digits, from one label). What to
  do: read the 2026-12-15 input PDF again and see no shop question; read a file with a shop no account
  lists, press **Skip**, save, and see the orders under No account in Search. Write anything wrong in chat.
- **Handoff of 2026-12-15 — v0.10.0-alpha.9: orders saved before are named, chosen or checked.**
  The owner's words of 2026-12-15: "if its within the same day, exact same orders labels will be left out
  (and say which order and which batch), if different, will be offered an option to include or exclude";
  for other dates "a button to check ... warning only"; on the stored data, "allowing it is fine ... more
  like an order print history" ([D-UI-37](../../software-design/decisions/ui-screens.md)). Every read now
  stays on the file list. An order saved earlier today that prints the same is left out and named with its
  batch; one that prints otherwise waits in **Changed orders** with **Keep batch 1's** or its new copy.
  **Check** lists the batch's orders found on the 7 dates before, on the Plan screen too. `orders.csv` is
  2.2: an order may stand once per batch; Search shows both copies, the older without a tick. What to do:
  on a copy of the data folder, read a file already saved today, then the same order with another label;
  press **Check** after reading a file from yesterday; search the order and see both copies. Write anything
  wrong in chat.
- **Handoff of 2026-12-15 — v0.10.0-alpha.8: Search starts with the last 7 days and both ID
  boxes.** The owner's words of 2026-12-15: "make date search last 7 days by default on today's date, and
  show order id contains and tracking id contains by default"
  ([D-UI-36](../../software-design/decisions/ui-screens.md)). Search opens, and **Reset** sets it back, with
  *Last 7 days* and the boxes *Order ID contains* and *Tracking ID contains*; a box left empty holds every
  order. What to do: open Search from an older date and see the last 7 days; find an order by part of its
  tracking ID in the second box. Write anything wrong in chat.
- **Handoff of 2026-12-15 — v0.10.0-alpha.7: old dates lose only their output PDFs.** The
  owner's words of 2026-12-15: the Settings option should "delete output PDFs only instead", "show a better
  info below it", "by default, 30 days"; the number goes into `config.toml` as
  `delete_output_pdfs_after_days`; "data related settings should go to config. app related (not touching
  data) should go to app" ([D-APP-57](../../software-design/decisions/date-files.md)). Settings reads
  *Delete output PDFs of dates older than [30] days*, off until turned on, and under it *Done each time
  Packing starts. The input PDFs and the orders stay: Open and Print make an output PDF again.* Turning it
  on asks the output PDFs question; each start then deletes the old dates' output PDFs, and the open Day
  screen shows it at once. What to do: on a copy of the data folder, turn it on and read the question; open
  Cleanup and see the old dates as *Output PDFs deleted* with their inputs; open one and **Open** a group
  PDF; look at `config.toml`. Write anything wrong in chat.
- **Handoff of 2026-12-15 — v0.10.0-alpha.6: repeated orders are settled on the file list.** The
  owner's words of 2026-12-15: the Repeated orders screen was confusing and did not fit the two cases the
  owner knows, a download printed again and an order whose shipping changed; a read problem keeps the batch
  on the read screen until everything is settled ([D-UI-35](../../software-design/decisions/ui-screens.md)).
  Now: two files with the same orders stop the read, each marked *Same n orders as file m*; copies that
  print the same are kept once with a line counting those left out; an order printed again otherwise lists
  each copy (file, page, courier, tracking ID) with nothing picked, and **Continue to the plan** waits for a
  pick or **Leave out, save it later**. Each listed file shows its number. What to do: read a download with
  its reprint and see both marked; read two overlapping downloads and see the line; if an order with a
  changed shipping comes up, pick its copy there. Write anything wrong in chat.
- **Handoff of 2026-12-14 — v0.10.0-alpha.5: the Plan screen names the shops read.** The owner's
  words of 2026-12-14: the sort rule page when adding a batch should show the number of shops, maybe their
  names, "for easier verification that i have selected the files correctly, no missing files", "just
  enough"; and the Stats page's PDF named Stats too ([D-UI-34](../../software-design/decisions/ui-screens.md)).
  Under the Plan screen's header: "3 shops: Toko Alfa 150 · Toko Beta 56 · Toko Gamma 50", each shop with
  the orders it saves, the most first; **Inputs ▸**, closed at first, lists each input PDF with its shops,
  pages and orders. The Stats PDF's header and file name say Stats. What to do: read a day's downloads of
  every shop and check the line; leave one shop's download out and see that shop missing; open **Inputs**.
  Save a PDF from Stats. Write anything wrong in chat.
- **Handoff of 2026-12-14 — v0.10.0-alpha.4: a file taken off takes only its own problems.**
  The owner's words of 2026-12-14: removing one file after a read with several problems made every other
  message disappear; "every problem that are still valid after removing a PDF from the list must still
  remain visible"; then "problems that depend on other pdfs (duplicate pdfs within a batch). in any case
  error must be correctly reported and dismissed"; and rename the title bar's **Summary** to stats
  ([D-UI-33](../../software-design/decisions/ui-screens.md)). On New batch, **×** now takes off only that
  file's problems; the others stay and are counted again, and adding a file keeps them too. A problem about
  the whole selection (*All 3 orders were already saved*) goes with any change: the next read says it
  again. The repeat marks (▌G1) follow their files and are worked out again for the list as it stands;
  **Review the repeats** shows only for the files that were read. *The same file as* goes with the file it
  names. The title bar says **Stats**, and so does the page it opens. What to do: start a new batch with
  three files where two have problems (one without packing slips), **Read labels**, take one bad file off
  and see the other's problem stay; read two downloads that share orders, **Back** from the Plan screen,
  take one off and read the marks; add a file twice from two folders, then take the listed one off. Write
  anything wrong in chat.
- **Handoff of 2026-12-11 — v0.10.0-alpha.3: a change that did not finish.** The owner's words
  of 2026-12-11: a folder for each change, `{data_dir}/working/{date}_{batch}/`; `operation.toml` "write
  once, never edited, source of truth", whole enough that "only op.toml surviving itself can do the whole
  op", with a line in `progress.txt` proving it written; `progress.txt` in "machine friendly codes"; "make
  sure resume op can detect half finished or overwrite corrupt stuffs. never let data inconsistency
  happen"; "always ask if there is any op that didnt finish, regardless of case"
  ([D-APP-56](../../software-design/decisions/date-files.md)). A **Revert** now takes the batch's input
  PDFs out of the date so their numbers are free again, and an amend numbers its inputs as if the batch
  were reverted first. Built as the stated default: a batch whose orders a reprint holds cannot be
  reverted, nor amended to leave those orders out. What to do: on a copy of the data folder, save a batch
  and close Packing from the Task Manager while it saves; start again, read the card, press **Resume**; do
  it again and press **Discard**. Revert a batch and save the next one: its input PDFs carry on the
  numbers. Make a reprint and try to revert its batch. Write anything wrong in chat.
- **Handoff of 2026-12-11 — Cleanup.** The owner's words of 2026-12-11: the Archive page is
  **Cleanup**; "using slider for this job is totally unnecessary"; "just delete known PDF files, and the app
  shows input/output for only known files. the rest goes to others"; "stop writing summary PDFs"
  ([D-APP-55](../../software-design/decisions/date-files.md)). The page has the columns Date, Orders, Inputs,
  Outputs, Data, Other, Total and a state, and two buttons, **Delete Output PDFs** and **Delete All PDFs**,
  each asking first what goes, what stays and what no longer works. Dates apart show as spans. A saved batch
  writes no summary PDF. The Day screen shows each output PDF by what the folder holds: **Print** and
  **Open**; greyed (pressing makes it again); *⚠ missing*; or *PDF deleted*. What to do: on a copy of the
  data folder, open Cleanup, tick some dates (some apart), press both buttons and read both questions; on a
  date with Output PDFs deleted, open the Day screen, **Open** a group PDF and a reprint; delete one input
  PDF and look at ⚠ missing; save a batch and see that no summary PDF is written; run
  `python tools/delete-summary-pdfs.py <copy of the data folder>` (a dry run) and read what it lists. Write
  anything wrong in chat.
- **Question for the owner (open).** Drop `summary_pdf_path` from `day.toml` in the same migration as the
  planned `orders.csv` column change? It is empty for new batches and ignored on older ones. Default: yes,
  once the owner confirms the `orders.csv` columns.
- **Handoff of 2026-12-10 — Check data never gives up.** The owner's words of 2026-12-10: "why
  stop at unknown courier? it doent make sense to simply give up. i clearly want every data to be
  consistent"; the check against the latest format on this page; "when asking about a logo, can the pdf
  page also be shown?" ([D-APP-53](../../software-design/decisions/date-files.md)). **Fix** now corrects each
  order field by field and keeps it in its group, on its pages, in its printing order. An unknown logo or
  tag shows **Name**, the logo question with its label page; its orders keep their courier until named. The
  page lists saved values that look wrong, by order, and **Fix** writes an older-format date as this version
  does. The logo question when reading labels shows the label page too. What to do: on a copy of the data
  folder, Settings › Check data › **View**, **Check**, **Name** each logo, then **Fix all**. Write anything
  wrong in chat.
- **Handoff of 2026-12-10 — v0.10.0-alpha.1: the Check data page.** The owner's words of
  2026-12-10: old dates may hold variants with random spaces; check every field, and make it possible to
  re-read: "just add a new page dedicated to check data integrity so the uis are clean. check data, see
  whats different, then add option to reconstruct/reread data. per date or all at once any is fine."
  Settings › Data › *Check data* › **View** opens the page ([check-data](../../software-design/ui/check-data.md),
  [D-APP-52](../../software-design/decisions/date-files.md)): **Check** reads every date's labels again and
  lists each field that differs; **Fix** and **Fix all** write those dates again from their labels. The Day
  screen's Check data button is gone. The reader joins a word cut at a cell's edge without a space
  ([D-LABEL-33](../../software-design/decisions/label.md)). The same build brings the **Read order**
  ([D-RULES-10](../../software-design/decisions/rules.md)), the owner's answers of 2026-12-10: no label
  order, "basically no label ordering", is *Read order*, the labels print as read, and a new rule starts
  with it; **Use legacy order** is gone; Check data lists the sort rules and batches saved before v0.10
  with no label order, and **Fix** writes the legacy order in ("so all data is consistent"). v0.9 cannot
  open a Read order, so every PC updates together. What to do: start the build on a copy of the data
  folder, open Settings › Check data › **View**, **Check**, look at what differs, then **Fix all**; make a
  rule with Read order on Sort rules. Write anything wrong in chat.
- **Handoff of 2026-12-10 — v0.9.0 released.** The owner's words of 2026-12-10: everything
  looks good; clean up the code, release as v0.9; next is v0.10. Then: the migration from `day.toml` 3.0
  does not show what version it is on, like the Version column; find out and fill it. rc.1 is released as
  `0.9.0`, tagged `v0.9.0`. Its changelog entry is the draft the owner approved, the 23 alpha, beta and
  rc entries gone; it opens with `[New, To do] Migrate your dates when asked`, as the owner's data is on
  0.8.0's `day.toml` 3.0. Settings › Version support now says `3.0 (v0.8.0)` under *Migration*: the
  changelog's record names the version that raised each Y of `day.toml` (`3.1 since 0.9.0`), and an older
  Y runs from its raise to the release before the next ([D-UI-32](../../software-design/decisions/ui-screens.md)).
  The code was tidied, nothing the owner sees changing: two calls to commands that no longer exist,
  four unused texts and three unused engine functions removed, and the PDF crate's tests made one test
  program, so its last lint suppression (and an unused helper it hid) went. What to do: start v0.9.0 on
  the shop's data folder, **Migrate**, and work as usual; Settings › About says *v0.9.0*. The handoffs
  since v0.8.0 moved to the archive.

## Where to work

A **local** session on the owner's PC (Windows, Git Bash): it builds, runs `tools/make-portable.sh` and
commits. A cloud session cannot run commands on the PC; it can only read and write files there.

Outside Windows the summary PDF tests fail, because the summary writer loads its fonts from
`C:\Windows\Fonts` (ten tests of `packing-app`); that is not a regression.

## Reading for a new session

In this order.

1. [../../../AGENTS.md](../../../AGENTS.md) and [../README.md](../README.md): rules, commit and push, layout.
2. The task's own file in this folder, when it has one.
3. [../../software-design/workflow/README.md](../../software-design/workflow/README.md) (the steps, the
   invariants I1–I12 and the verification matrix), then [data/](../../software-design/data/README.md) and the
   design files the task names.
4. [../code-rules.md](../code-rules.md) and [../testing.md](../testing.md); [../ui-rules.md](../ui-rules.md)
   before a change the owner sees.
5. [../../business-process/02-data-sources.md](../../business-process/02-data-sources.md) before touching
   any PDF code.
6. Code, after the documents: `crates/` and `app/`; then `git status` and `git log --oneline -5`.

`samples/` and `work/` are confidential: never commit them or copy real data from them.
