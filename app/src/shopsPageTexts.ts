// The Shops page's texts, part of `texts` (`texts.shopsPage`).

import type { Question } from "./lib/confirm.svelte";

export const shopsPageTexts = {
  title: "Shops",

  // The tabs, then the line under them.
  accounts: "Accounts",
  // Under *Accounts*, and over the shops of an account's form.
  shopHint: "A shop is the sender's name on the label, or the sender's phone number when there is no name.",
  itemNames: "Item names",
  itemNamesHint: 'Every shop\'s item names are cut at a separator: "Spion Beat | Kaca Spion" is shown as "Spion Beat".',

  accountHead: "Account",
  shopsHead: "Shops",
  none: "No accounts yet. When you first read labels, you are asked which account each shop belongs to.",
  // **+ New account** under the list beside the form, and what the form is titled while it is open.
  newOne: "New account",
  // An account's form: its name, then its shops, a box each.
  name: "Name",
  // Each box, read by a screen reader.
  accountName: "Account name",
  shopName: "Shop",
  removeShop: "Remove",
  // The same, grey beside the only box while it is empty.
  nothingToRemove: "Nothing to remove",
  addShop: "+ Add shop",
  delete: "Delete",
  renamed: "Saved orders will move to the new name.",
  // Under a box, **Save** off meanwhile.
  noName: "An account needs a name.",
  nameTaken: "Another account has this name.",
  twice: "This shop is listed twice.",
  other: (account: string) => `${account} already has this shop. Remove it there first.`,
  // **Delete**, before anything is written.
  askDelete: (name: string): Question => ({
    title: `Delete account ${name}?`,
    body: "All shops in this account will be marked as No account in Search, Stats and summaries. Order data is not affected.",
    warning: true,
    ok: "Delete",
  }),

  // Over the boxes, and in their place when there is none.
  separators: "Separators",
  spaces: 'Spaces are part of the separator: " / " does not cut 1/2.',
  separator: "Separator",
  noSeparators: "None: names are shown whole.",
} as const;
