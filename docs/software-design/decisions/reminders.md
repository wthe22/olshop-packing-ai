# Decisions: reminders and `app.toml`

## D-APP-74 — `app.toml` in the data folder holds the app's settings on the data, and the reminders

**Decision.**
1. A new file `app.toml` in the data folder, beside `config.toml` and `parser.toml`, holds
   `delete_output_pdfs_after_days` and the reminders ([D-APP-73](#d-app-73--reminders-found-or-not-found-until-the-owner-deletes-them)).
   `config.toml` keeps the accounts and the sort rules.
2. A setting that touches the data goes into `app.toml`; one that only touches the program (where its data
   folder is, the theme) stays in `packing-app.toml` beside the program.
3. **Migrate** of a `config.toml` of 1.x moves the number. Built in the alphas of v0.11, so `config.toml`
   keeps 2.0 ([D-APP-67](versions.md)).

**Why.** The owner's words (2026-12-21): "im thinking of putting it under data-dir/app.toml for now", of the
reminders; then "move delete_output_pdfs_after_days to app.toml too". The rules files are the owner's to
edit; what the app writes by itself stands apart from them.

**Changes.** [D-APP-57](date-files.md)'s points 3 and 4: the number's file, and where a setting goes;
[D-APP-30](app-features.md)'s list of files.

**Applies to.** [data](../data/README.md), [config](../rules-file/config.md), [Settings](../ui/settings.md),
[cleanup](../app/archive.md#cleaning-up).

## D-APP-73 — Reminders: Found or Not found, until the owner deletes them

**Decision.**
1. A reminder is an Order ID and its notes, for an order whose label is not printed or not made yet. The
   **Reminders** page in the title bar adds and deletes them, and their notes are typed in its list. Each says
   under *Found* when its label was saved, or **Not found**, and under *Label* where it is (the batch and
   group, *3-A*, and the page). A wrong Order ID is deleted and added again. A reminder leaves the list only
   when the owner deletes it.
2. After a read, the reminders of the batch's orders stand on top of the Sort screen with their group. They
   do not hold the read.
3. After the save, each stands on the Day screen under the group PDF its label is in, with its page.
4. Found means printed in a live batch. A reminder keeps `found_date` only; the batch, the group and the page
   are read from that date's `label-pages.csv` when they are shown. An order not on that date any more (a revert,
   an amend) is looked for again on the other dates, newest first, and is **Not found** when none has it.
5. A reminder keeps `create_time`, shown as *Created*. It is for the date it was added on and the 7 after it:
   an order saved before or later is **Not found** and is not shown on the Sort and Day screens. The page says
   so under its boxes. One made by 0.11.0-alpha.10, which kept no time, is for every date.

*(Since 0.12.0-alpha.7 the page shows the order's details and its Printed tick, puts the found and not
printed first, and deletes several at once: [Reminders](../ui/reminders.md). Nothing more is stored.)*

**Why.** The owner's words (2026-12-17): "use case: an existing order but with label not printed or not
created yet. these labels needs attention. so after reading, these reminders should be shown"; "after save,
reminder should be shown there too, order id, output group and page, then the notes". (2026-12-21): "if the
order is found, then it shows the reminder for that day. but reminders dont get removed automatically after
its found. i prefer manual removal for now. but just marked that the order is found. i need to know whether
the order is found or not. if its found, i need to see where its saved at"; "use found_date"; and "sure
then" to the drawn proposal. Only the date is stored because a batch number is given again after a revert,
so a stored one could name a batch without the order; on the 31 migrated dates (21,710 orders) no order is
printed in two places on one date. The date is stored so the list never reads every date.
Point 5, after the first built page (2026-12-21): "i also need create_time so i know when i made it. if its
already stale then i can just delete it"; "add 7 day limit from creation date"; "also add note that it search
within 7 days, so users dont get confused". *From creation date* is read as the days after it: a reminder is
for a label not printed yet.
The list, two lines for each reminder with the notes typed in place, was accepted from its drawing (2026-12-21):
"i prefer using list view instead of cards"; "normal font is better. i think the reminder layout is okay for
now".

**Replaces.** D-APP-66 (a reminder marked done with its date and batch), and answers Q-APP-30, the file.

**Applies to.** [Reminders](../ui/reminders.md), [Sort](../ui/sort.md), [Day](../ui/day.md),
[04 Save](../workflow/04-save.md#15-move-the-rest-in).
