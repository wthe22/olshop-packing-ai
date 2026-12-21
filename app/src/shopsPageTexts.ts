// The Shops page's texts, part of `texts` (`texts.shopsPage`).

import type { Question } from "./lib/confirm.svelte";

export const shopsPageTexts = {
  title: "Shops",

  // The tabs, then the line under them.
  accounts: "Accounts",
  accountsHint: "A shop is the sender's name on the label. Its orders go to its account.",
  itemNames: "Item names",
  itemNamesHint: 'Every shop\'s item names are cut at a separator: "Spion Beat | Kaca Spion" is shown as "Spion Beat".',

  accountHead: "Account",
  shopsHead: "Shops",
  none: "No accounts yet. The first read of labels asks which account each shop belongs to.",
  // Each box, read by a screen reader, and what an empty one says.
  accountName: "Account name",
  shopName: "Shop name",
  removeShop: "Remove",
  addShop: "+ Add shop",
  delete: "Delete",
  // The same button, read by a screen reader.
  deleteOne: (name: string) => `Delete ${name}`,
  newAccount: "+ New account",
  renamed: "Its saved orders move with it.",
  // Under a box, **Save** off meanwhile.
  noName: "An account needs a name.",
  nameTaken: "Another account has this name.",
  twice: "This shop is listed twice.",
  other: (account: string) => `${account} already lists this shop.`,
  // At **Save**, before anything is written.
  askDelete: (names: string[]): Question => ({
    title: names.length === 1 ? `Delete account ${names[0]}?` : `Delete ${names.length} accounts?`,
    body:
      names.length === 1
        ? "Its shops are asked about again at the next read. Its saved orders go under No account."
        : `${names.join(", ")}. Their shops are asked about again at the next read. Their saved orders go under No account.`,
    ok: "Delete",
  }),

  // Over the boxes, and in their place when there is none.
  separators: "Separators",
  spaces: 'The spaces count: " / " does not cut 1/2.',
  separator: "Separator",
  noSeparators: "None: names are shown whole.",
} as const;
