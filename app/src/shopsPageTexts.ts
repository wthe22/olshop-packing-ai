// The Shops page's texts, part of `texts` (`texts.shopsPage`).

import type { Question } from "./lib/confirm.svelte";

export const shopsPageTexts = {
  title: "Shops",

  // The tabs, then the line under them.
  accounts: "Accounts",
  accountsHint: "A shop is the sender's name as the label prints it, or the phone when it prints no name. Its orders go to its account.",
  itemNames: "Item names",
  itemNamesHint: 'Every shop\'s item names are cut at a separator: "Spion Beat | Kaca Spion" is shown as "Spion Beat".',

  accountHead: "Account",
  shopsHead: "Shops",
  none: "No accounts yet. The first read of labels asks which account each shop belongs to.",
  // **+ New account** under the list beside the form, and what the form is titled while it is open.
  newOne: "New account",
  // An account's form: its name, then its shops, a box each.
  name: "Name",
  shopsHint: "The sender's name as its labels print it, or the phone when they print no name.",
  // Each box, read by a screen reader.
  accountName: "Account name",
  shopName: "Shop",
  removeShop: "Remove",
  addShop: "+ Add shop",
  delete: "Delete",
  renamed: "Its saved orders move with it.",
  // Under a box, **Save** off meanwhile.
  noName: "An account needs a name.",
  nameTaken: "Another account has this name.",
  twice: "This shop is listed twice.",
  other: (account: string) => `${account} lists this shop: take it off there first.`,
  // **Delete**, before anything is written.
  askDelete: (name: string): Question => ({
    title: `Delete account ${name}?`,
    body: "Its shops are asked about again at the next read. Its saved orders go under No account.",
    warning: true,
    ok: "Delete",
  }),

  // Over the boxes, and in their place when there is none.
  separators: "Separators",
  spaces: 'The spaces count: " / " does not cut 1/2.',
  separator: "Separator",
  noSeparators: "None: names are shown whole.",
} as const;
