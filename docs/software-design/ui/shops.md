# Shops

How the owner's shops are set up, a tab for each part as [Parse rules](parse-rules.md)
([D-UI-55](../decisions/ui-screens.md)): the
[accounts](../app/accounts.md) with their shops, and where item names are cut. **Shops** under **More** in the
title bar opens it over the current screen; **×**, a click beside it or `Esc` returns. An account's orders are on the
[Stats](range-summary.md) page, its account chosen ([D-UI-29](../decisions/ui-screens.md)).

```
┌ Shops ─────────────────────────────────────────────────────────────── [×] ┐
│ [Accounts] [Item names]                                     [View] [Edit] │
│ A shop is the sender's name on the label, or the sender's phone number    │
│ when there is no name.                                                    │
│ ┌───────────────────────────────────────────────────────────────────────┐ │
│ │ ACCOUNT      SHOPS                                                    │ │
│ │ Toko Alfa    [Toko Alfa] [Toko Alfa Official] [6280000000001]         │ │
│ │ Toko Beta    [Toko Beta]                                              │ │
│ └───────────────────────────────────────────────────────────────────────┘ │
└───────────────────────────────────────────────────────────────────────────┘
```

Both tabs write `config.toml` under the data folder's lock at **Save**, and the names on the screen under the
page follow at once. A tab left with unsaved changes asks *Save the changes?* first. A change the file
would refuse is said over the foot and nothing is written: *Not saved:* and the reason, the form's words where its
boxes say it too (*Not saved: another account has this name.*). Read-only: the tabs and **View** work; **Edit** and
every box and button of *Item names* are off, and **Edit**, **×**, **+ Add** and **Save** say *Read-only: the data can be
viewed but not changed.* on hover.

## Accounts

What the owner comes to do: see which shops each account has, and now and then add a shop, rename an account or
make one. It is viewed or edited as Parse rules' couriers are ([D-UI-44](../decisions/ui-screens.md)): **View** /
**Edit** at the right of the tabs.

- **View**: one table, a row for each account of `config.toml` in the order they were made: its name, and its
  shops as chips (*None* for an account with none). No button: the text is free to select and copy. With no
  account: *No accounts yet. When you first read labels, you are asked which account each shop belongs to.*
- **Edit** opens the first account's form in the table's place (a new one when there is none), its name over it,
  the list of every account beside it, and **+ New account** under the list. A press on another opens it.

```
│ Toko Alfa                                                                 │
│ ┌──────────────┐ ┌──────────────────────────────────────────────────────┐ │
│ │ Toko Alfa    │ │ Name    [Toko Alfa                    ]              │ │
│ │ Toko Beta    │ │                                                      │ │
│ │──────────────│ │ Shops                                                │ │
│ │+ New account │ │ A shop is the sender's name on the label, or the     │ │
│ └──────────────┘ │ sender's phone number when there is no name.         │ │
│                  │ [Toko Alfa                      ] ×                  │ │
│                  │ [Toko Alfa Official             ] ×                  │ │
│                  │ + Add shop                                           │ │
│                  │──────────────────────────────────────────────────────│ │
│                  │ [Delete]                          [Reset]   [Save]   │ │
│                  └──────────────────────────────────────────────────────┘ │
```

- **A name** changed says *Saved orders will move to the new name.* under it. An empty name or another account's says so
  under its box and keeps **Save** off. A name the program cannot use is refused on **Save** (*Not saved: "No account" is
  used for shops without an account. Use another name.*).
- **Shops**: **×** takes one off (grey on the only box while it is empty, *Nothing to remove*), **+ Add shop** adds a box;
  an empty box is left out. A shop listed twice, or by another account (spaces and case ignored), is told under its box
  (*Toko Beta already has this shop. Remove it there first.*) and keeps **Save** off
  ([accounts › Names](../app/accounts.md#names)). A shop goes to another account by taking it off one and typing
  it in the other, one **Save** each.
- **The foot**, Parse rules' ([its forms' foot](parse-rules.md)): **Delete** at the left for an account that is
  written, *Unsaved changes* (or the first wrong box, which may be out of sight), **Reset** (the boxes back as
  the file has them) and **Save**, which writes this account alone and keeps its form open. **View** or Esc
  brings the table back.
- **Delete** asks first: "Delete account Toko Beta?" — "All shops in this account will be marked as No account in Search, Stats and summaries. Order data is not affected." [Delete] [Cancel]; Cancel writes nothing. Then the first account opens.
- An account another copy of the app changed meanwhile, and this page did not, keeps that change. One it renamed or
  deleted while its form is open here is not written: *Not saved: Toko Alfa was renamed or deleted after Shops was
  opened. Close Shops and open it again.* So is a shop it gave to another account meanwhile: *Not saved: Toko Beta
  Official was added to another account after Shops was opened. Close Shops and open it again.*

## Item names

*Every shop's item names are cut at a separator: "Spion Beat | Kaca Spion" is shown as "Spion Beat".* The first
separator in the name cuts it. Under it a card, *Separators*, *Spaces are part of the separator: " / " does not cut 1/2.*: a box
each, its text tinted and between quote marks so its spaces are seen, **×** and **+ Add**. An empty box is left out; one of only spaces is refused on **Save**. With
none, *None: names are shown whole.* ([D-RULES-11](../decisions/rules.md),
[config](../rules-file/config.md#item-names)). Its foot is the account form's: *Unsaved changes*, **Reset** and
**Save**, off while nothing is changed.
