# Decisions: app — accounts

D-APP-27, D-APP-29, D-APP-37, D-APP-58, D-APP-75: accounts, an order's account, a shop typed as its labels
print it and the phone of a label with no name, the summaries of one account. The other APP records are
in [app.md](app.md) and [app-features.md](app-features.md). Where a record names a former question (`Q-…`),
the owner chose that option.

## D-APP-27 — Accounts replace workspaces; one folder per date

**Decision.** A shop owner's shops are an **account** (Q-APP-12): its name and shop names, under `accounts`
in `config.toml`. The data folder holds one folder per date for every account, with three files;
batch numbers restart at 1 each date (Q-APP-14) and the already-saved guard holds across accounts. A batch may
hold several accounts' orders; each order names its account and shop. Rename and Delete act on the saved
orders of its shops too (D-APP-37). v0.4's
workspace folders and v0.1 data are not read, changed or deleted, and the app says what it found (Q-APP-13). It replaces D-APP-5, D-APP-17 and D-APP-24.

**Why.** The owner's words (2026-11-11): one read takes every shop's PDFs, so New batch asks nothing first,
and one count per date is what is printed. *Owner* on screen was confused with the owner of the app. The account list belongs to
the program, as the owner chose.

**Applies to.** [accounts](../app/accounts.md), [data](../data/README.md),
[files](../data/files.md).

## D-APP-37 — An order's account is its shop's account now; an order of no listed shop is under *No account*

**Decision.** The longest listed shop name found in a copy's sender names its shop. An order's account is not
stored: it is the account that lists its shop in `config.toml` now, wherever it is shown, counted, filtered or
summarised. A sender no account lists is asked about once per name before the plan: an account, or **New
account** named after the shop, written into `config.toml` at once. A shop belongs to one account only
(Q-APP-16). An order whose shop no account lists (a shop taken off its account, an order saved before shops
were kept, a label with no sender) is under **No account**: not in `config.toml`, never made, renamed or
deleted, and shown, searched and summarised like any account. A label with no sender is not asked about.
Rename and Delete change the account of the saved orders of its shops too. It replaces D-APP-28 and the
rename and delete of D-APP-27.

**Why.** The owner's words (2026-11-27): shops belong to the account that lists them now; a history of
accounts is noise. Every shipping label of the samples has a sender; the one page without one is a packing
list, which stops the batch (D-LABEL-28). An order no account claims must still be found.

**Applies to.** [accounts](../app/accounts.md#the-account-of-an-order), [reading](../labels/reading.md#the-sender),
[02 Read](../workflow/02-read.md), [New batch](../ui/new-batch.md#the-shop-prompt), [files](../data/files.md).

## D-APP-58 — An order whose shop no account lists is saved under *No account*, its shop as read

**Decision.** The shop prompt has **Skip**: it goes on to the plan and writes nothing. A batch saves the
orders whose shop no account lists: they are under **No account**, and `orders.csv` keeps the sender's name
as read as their shop. Listing that name in an account later (spaces and upper and lower case ignored) moves
them to it; the shop is asked about again at the next read. Saving no longer waits for the shop prompt's
answers (D-APP-37).

**Why.** The owner's words (2026-12-15): an order should be savable even when no account matches, since
`orders.csv`, `day.toml` and `order-contents.toml` do not need one. The owner chose to keep the shop as the
label prints it.

**Applies to.** [accounts](../app/accounts.md#the-account-of-an-order), [New batch](../ui/new-batch.md#the-shop-prompt),
[02 Read](../workflow/02-read.md), [files](../data/files.md), [conditions](../rules-file/conditions.md).

## D-APP-75 — A shop is typed only as its labels print it; a label with no name is its phone's

**Decision.** The shop prompt's shop is a box that starts on the name read. A name read wrong is typed over;
**Save** refuses a text its labels do not print and writes nothing. A label that prints no name after
`Pengirim` is read by the shop's phone printed whole under the caption, and an account lists that phone as a
shop in `config.toml`, a text like any shop: no file changes its shape. A listed phone finds only labels that
print no name. A shop typed freely and kept on its orders by hand is not done.

**Why.** The owner's words (2026-12-22), on a label with no shop name read as *"an Kilat"*: *"we need a way to
manually enter this"* and *"or maybe shop detection from phone number might be possible, since shop's phone
number is fully exposed"*. Of the two answers asked, A (a box that takes what the labels print, and the
phone) and B (any typed name, a shop given by hand kept per order: a change of `label-pages.csv`, not in a beta),
the owner saw A drawn and said *"sure"*. A phone found on labels that print a name would send one shop's
labels to another account where two shops print one phone.

**Applies to.** [accounts](../app/accounts.md#the-account-of-an-order), [reading](../labels/reading.md#the-sender),
[New batch](../ui/new-batch.md#the-shop-prompt), [Shops](../ui/shops.md).

## D-APP-29 — One account's summary is made on request; a summary is opened, not printed in the app

**Decision.** *(Its reprint parts are gone: [D-APP-69](app-features.md#d-app-69--no-reprints).)* The batch's summary PDF of all accounts is saved and verified as before. An account's
summary of a batch, and the day summary of all accounts or of one, are made on request from the files,
checked, and not recorded (Q-APP-15). Summary PDFs have **Open** and no **Print**; group PDFs and reprints
keep **Print** (D-APP-26).

**Why.** The owner's words: *data only, final summary generated on demand, derived from data*, and no
**Print** on summaries. One summary per account at every save would double the files for a
paper that is seldom needed.

**Applies to.** [summary PDF](../labels/summary-pdf.md#one-account), [day summary](../labels/day-summary.md),
[Day](../ui/day.md).
