# Decisions: screens

Where a record names a former question (`Q-…`), the owner accepted its default.

## D-UI-1 — Unticking the rest sends its orders to `? Uncategorised`

**Decision.** Unticking **Use** on the rest row adds a last row `? Uncategorised` that takes its orders (Q-UI-1).

**Why.** Every order of the batch is still saved; to leave orders out, the owner changes the filters.

**Applies to.** [Sort](../ui/sort.md), [03 Plan](../workflow/03-plan.md#9-the-plan).

## D-UI-2 — No log file

**Decision.** There is no log file (Q-UI-2). *About* shows the versions; errors are shown on screen.

**Why.** The date's files already hold what is saved.

**Applies to.** [Settings](../ui/settings.md).

## D-UI-3 — Search: the viewed day by default, a range of dates, or all dates

**Decision.** Search covers *Viewed day* (the date the Day screen shows, the default), *Today*, *Yesterday*,
*Last 7 days*, *Last 30 days*, a *Custom range* or *All dates* (Q-UI-3), of every account; the ranges other
than *Viewed day* end today. *Viewed day* is left out while the viewed date is today. Never *This day*: the
owner found it could mean many things (R-UI-37). Every saved order is found by every field, since the
date files keep them all.

**Why.** The open date covers daily use; a reprint of an older label needs the other dates, and a short range
keeps a search of months of data small.

**Applies to.** [Search](../ui/search.md), [search](../app/search.md#search).

## D-UI-4 — "No groups yet" on the Sort rules and Sort screens

**Decision.** When a sort rule is one group with no filter, the Sort rules screen and the Sort screen say **No
groups yet: all orders go into one PDF**; the Day screen does not (Q-UI-4).

**Why.** The line belongs where the groups are set and where the batch is saved.

**Applies to.** [Sort rules](../ui/sort-rules.md), [Sort](../ui/sort.md).

## D-UI-6 — Repeats are looked for in the batch's label files only

**Decision.** The Repeated orders screen and the file marks cover the label files of the batch being prepared;
there is no check of saved files for repeats (Q-UI-8).

**Why.** The verifier proves that a saved batch holds no order twice.

**Applies to.** [Repeated orders](../ui/duplicates.md).

## D-UI-8 — The theme is the owner's choice, in Settings

**Decision.** Settings › **Theme** offers **Light**, **Dark** and **System** (Windows' own, the default); the
title bar has no theme menu (R-UI-31). The choice is `theme` in `packing-app.toml`; every screen and every
control (text boxes, lists, ticks, radio buttons) follows it, and so does the OS title bar. It replaces D-UI-7,
which put the menu in the title bar.

**Why.** The owner asked for a theme (R-UI-12) and found the controls left light in dark mode (R-UI-11); a
theme is chosen once, not every few minutes, so it belongs with the settings.

**Applies to.** [Settings](../ui/settings.md), [data](../data/README.md).

## D-UI-11 — The look: warm neutrals, a clay accent, cards with depth

**Decision.** The colours follow Claude Code's own window: warm charcoal surfaces in layers with cream text in
the dark theme, ivory and white in the light one, a clay-orange accent for the main button, the open date and
the ticks, and the logo's blue for the group codes (`2-A`). Cards have rounded corners and a soft shadow; a
card's head is shaded; the Day screen's counts are pills beside its title; the **Printed** tick is green.
Every colour is a token of `app.css` (R-UI-34).

**Why.** The owner found the app "too dull even with decent layout, especially in dark mode" (2026-10-29):
the flat grey sets gave every surface the same weight, so nothing led the eye. A navy dark theme was tried
and turned down the same day; the owner named Zed and Claude Code as the look to follow.

**Applies to.** [Screens](../ui/README.md#the-look), every screen.

## D-UI-13 — The Accounts screen shows one account at a time

Replaced by [D-UI-55](ui-screens.md) since 0.11.0-alpha.14: the page is **Shops**, its accounts a table
and, under **Edit**, one account's form.

**Decision.** **Accounts** in the title bar, beside Search, Sort rules and Settings, opens a page in the look of
Sort rules: a tab per account and **+ New account**; the account's card with **Rename** and **Delete
account** in its head, its shops and its dates with its orders per date (Q-UI-9); the dates were taken
off by [D-UI-29](ui-screens.md). Settings keeps the theme,
the data folder and *About*.

**Why.** The owner's words (2026-11-11): the daily order count and the facts of one account on a page of their
own, with the account's shops, rename and delete moved from Settings.

**Applies to.** [Shops](../ui/shops.md), [Settings](../ui/settings.md), [window frame](../ui/README.md#window-frame).

## D-UI-14 — A side panel of the data folder's dates

**Decision.** A panel that can be hidden lists the dates of the data folder, newest first, months folded except
the open and the current one; each date counts the orders of every account (Q-UI-10). A row's menu offers
**Open folder** only: a date has no name. It replaces D-UI-9, the panel of a workspace's dates.

**Why.** A date holds every account's batches, and the Day screen shows them all; one account's counts are on
the Accounts screen, so the panel needs no chooser. Since 0.12.0-alpha.5 today stands on its own over the *Past days*,
and the open date is orange when it is today, grey when not (the owner, 2026-12-24: "its visually not really obvious if
a day is a past day").

**Applies to.** [Panel](../ui/panel.md).

## D-UI-15 — A batch on a date that is not today is asked for, and its screens show the date

**Decision.** On a date that is not today, the Day screen's **+ New batch** is muted and asks, under a
warning icon, *Are you sure? Wed, 7 Oct 2026 is not today.* — *Today is Mon, 23 Nov 2026. This adds the new batch
to a **past day**.* [Add] [Cancel], Enter answering **Cancel** (R-UI-48, R-UI-51). *(Until 0.12.0-alpha.4: "Add a
new batch to Wed, 7 Oct 2026?", with **Add** standing out and answered by Enter.)* Since 0.12.0-alpha.6 a past
date opens read only ([Day](../ui/day.md)), so only a date ahead of today is asked about
([UI log](../../development/ui-log.md#a-past-date-read-only)).
New batch, Repeated orders and Sort show the open date over their bar, as large as the Day screen's title,
with *today*, or how long ago it is as a warning, *⚠ 2 days ago* in amber (R-UI-49; until 0.12.0-alpha.4 *not
today*).

**Why.** A batch is saved into the open date, and a date opened from the panel to look something up stays
open: the owner wants a batch there to be a choice, never a slip, and the date in view while it is made. The
wording and the icon are the owner's (2026-12-24): "add warning icons for warnings so we know there is something
wrong. few days ago i accidentally ignore this warning without realizing it", "check other warnings too", and "dont
make it too dramatic okay. simple obvious not skimable warning is enough". That Enter answers **Cancel** in every
warning is the agent's, for the same slip. The chip's words: "i think just say N days ago with warning".

**Applies to.** [Day](../ui/day.md), [New batch](../ui/new-batch.md), [Sort](../ui/sort.md),
[Repeated orders](../ui/duplicates.md).


## D-UI-16 — Search shows each order as a card under heads; its first box is *Order ID contains*

**Decision.** *(Its reprint parts are gone: [D-APP-69](app-features.md#d-app-69--no-reprints).)* Search's results are the heads *Order*, *Tracking*, *Saved* and *Label*, with **Select all** as
their tick, then one card per order (R-UI-57, R-UI-58). The card's head is one row on the heads' columns: the
shop and the Order ID, the courier and the tracking ID, the date and time its batch was saved, the batch and
the group's code, then the group's name and the order's page in its PDF where the row has room (else in the
details); the *Reprinted* mark and **Open**. Under it the items as a table without heads: the quantity, the
name, then the variation and the Seller SKU at fixed widths, so they line up from card to card; the Qty
Total at their foot when there are several lines. A click on the card opens its details, which hold what the
head does not: the receiver's address, the ship-by date, the weight, the input PDF with its pages and its
hash named *SHA256*; the pickup code and the account only when the head does not show them already; not the
clue that named the courier. Only the tick ticks a card. The filter and the dates share one box side by
side. The first box is *Order ID contains* (R-UI-50), not *starts with* (R-UI-33); [D-UI-36](ui-screens.md)
adds *Tracking ID contains* under it. It replaces D-UI-12, one
row per order with its items between the IDs and the label.

**Why.** The owner drew the card (2026-11-26) and then put its head back in one row under heads (R-UI-58):
the row repeated facts in its details, and the ship-by date and the weight belong in the details. The owner
wants only the tick to tick and a click on the card to open it. The cards the owner found hard to search
through (2026-10-29) scattered the fields over a grid; these keep each field in one column down the list,
and fit the owner's 15-inch screen at 125 %. *Starts with* surprised the owner: a part of an ID typed or pasted from the middle found nothing.
The owner looks an order up by its Order ID first (2026-11-23).

**Applies to.** [Search](../ui/search.md).

## D-UI-45 — Screens checked on the big screen first; a panel as wide as its content

**Decision.** The owner's screens are now 1920 × 1080 at 100 % on a 24–27 inch monitor, both the dev and the
prod PC (about 1920 × 1000 CSS px in the window), mostly windowed, rarely maximized; 1920 × 1080 at 125 %
(1536 × 800) and the small 1366 × 768 at 125 % (1093 × 580) are still checked. A screen over the current one
is a centred panel as wide as its content needs, not the whole window: Accounts, Settings, Cleanup and Check
data 60 rem, the changelog 56 rem, Sort rules 67 rem, Search and Stats 80 rem, Parse rules 88 rem. The day's
screens (the day, a new batch, the plan, the day summary) stand in a centred column of 80 rem. So on a big
screen a button stays by what it acts on and nothing spreads across an empty card; a smaller window looks as
before.

**Why.** The owner's words (2026-12-16): "at sort rules, if the screen is big, the move up, down, delete
button becomes so far on the right", "bcs my prod pc used to use a small screen, everything is optimized for
that size. now many things just looks weird on large screen". Asked for the size: "1920x1080 with 125% i
think … but i still like to use the app in windowed mode, rarely maximized", then "turns out my dev pc is
1920x1080 100% 24in, so at prod pc it must be possible than im using 25-27in 1920x1080 100%". Asked whether
the small screen still counts: kept.

**Applies to.** [UI rules](../../development/ui-rules.md#sizes-and-looks), every screen.
