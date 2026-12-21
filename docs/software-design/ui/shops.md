# Shops

How the owner's shops are set up, a tab for each part as [Parse rules](parse-rules.md)
([D-UI-55](../decisions/ui-screens.md)): the
[accounts](../app/accounts.md) with their shops, and where item names are cut. **Shops** in the title bar opens
it over the current screen; **×**, a click beside it or `Esc` returns. An account's orders are on the
[Stats](range-summary.md) page, its account chosen ([D-UI-29](../decisions/ui-screens.md)).

```
┌ Shops ─────────────────────────────────────────────────────────────── [×] ┐
│ [Accounts] [Item names]                                                   │
│ A shop is the sender's name on the label. Its orders go to its account.   │
│ ┌───────────────────────────────────────────────────────────────────────┐ │
│ │ ACCOUNT              SHOPS                                            │ │
│ │ [Toko Alfa        ]  [Toko Alfa           ] ×               [Delete]  │ │
│ │                      [Toko Alfa Official  ] ×  + Add shop             │ │
│ ├───────────────────────────────────────────────────────────────────────┤ │
│ │ [Toko Beta        ]  [Toko Beta           ] ×  + Add shop   [Delete]  │ │
│ ├───────────────────────────────────────────────────────────────────────┤ │
│ │ + New account                                                         │ │
│ ├───────────────────────────────────────────────────────────────────────┤ │
│ │                                   Unsaved changes  [Reset]  [Save]    │ │
│ └───────────────────────────────────────────────────────────────────────┘ │
└───────────────────────────────────────────────────────────────────────────┘
```

Both tabs write `config.toml` under the data folder's lock at **Save**, and the names on the screen under the
page follow at once. The foot is Parse rules' ([its forms' foot](parse-rules.md)): *Unsaved changes*, **Reset**
(the boxes back as the file has them) and **Save**, off while nothing is changed or a box is wrong; the first wrong
one is then told in place of *Unsaved changes*, as its row may be out of sight. A tab left
with unsaved changes asks *Discard the changes?* first. A change the file would refuse is said over the foot
and nothing is written. Read-only: the tabs work; every box and button is off.

## Accounts

A row for each account of `config.toml`, in the order they were made: its name, a box each shop, **Delete**.
Everything is typed in place and waits for **Save**, which writes all of it together.

- **A name** changed says *Its saved orders move with it.* under it. An empty name or another account's says so
  under its box and keeps **Save** off.
- **Shops**: **×** takes one off, **+ Add shop** adds a box; an empty box is left out. A shop listed twice, or by
  another account (spaces and case ignored), is told under its box and keeps **Save** off
  ([accounts › Names](../app/accounts.md#names)). A shop goes to another account by taking it off one row and
  typing it in the other, in one **Save**.
- **+ New account** adds a row, the cursor in its name; one with nothing typed is left out.
- **Delete** takes the row off; **Reset** brings it back. **Save** asks first, once for all of them: "Delete account
  Toko Beta?" — "Its shops are asked about again at the next read. Its saved orders go under No account." [Delete]
  [Cancel]; Cancel writes nothing and leaves the page as typed.
- With no account: *No accounts yet. The first read of labels asks which account each shop belongs to.*
- An account another copy of the app changed meanwhile, and this page did not, keeps that change.

## Item names

*Every shop's item names are cut at a separator: "Spion Beat | Kaca Spion" is shown as "Spion Beat".* The first
separator in the name cuts it. Under it a card, *Separators*, *The spaces count: " / " does not cut 1/2.*: a box
each, its text tinted and between quote marks so its spaces are seen, **×** and **+ Add**. An empty box is left out; one of only spaces is refused on **Save**. With
none, *None: names are shown whole.* ([D-RULES-11](../decisions/rules.md),
[config](../rules-file/config.md#item-names)).
