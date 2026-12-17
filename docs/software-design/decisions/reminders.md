# Decisions: reminders

## D-APP-66 — Reminders in a file of their own, marked done when their order is saved

**Decision.** A reminder is an Order ID and its notes, for an order whose label is not printed or not made
yet. The reminders are kept in a new file of the data folder, beside `config.toml`; its name is open
([Q-APP-30](../questions/app.md)). A reminder whose order a batch holds is shown after the read, and after
the save with the group PDF and the page its order is on. The save that writes its order marks it done with
the date and batch; it stays listed as done until the owner deletes it.

**Why.** The owner's words (2026-12-17): "use case: an existing order but with label not printed or not
created yet. these labels needs attention. so after reading, these reminders should be shown"; "reminder {
order_id, notes }"; "after save, reminder should be shown there too, order id, output group and page, then
the notes". Asked where they are kept: "in a new file. name is to be decided". Asked when one is finished:
marked done at save, the date and batch written into it.

**Applies to.** The reminders file, the Sort screen, the file list after a read and the Day screen, once
they are written into the design.
