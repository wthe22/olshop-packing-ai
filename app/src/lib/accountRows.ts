// The rows of the Shops page's *Accounts* tab: each account with its boxes, what is wrong with a name,
// and what **Save** sends. The back end refuses the same; spaces and upper and lower case do not make two
// shops different.

import type { Account, AccountEdit } from "./api/accounts";
import { texts } from "../texts";

// An account name is at most this many characters.
export const ACCOUNT_LIMIT = 40;

export interface AccountRow {
  // The row's own, for the list drawn; an account's name changes as it is typed.
  key: number;
  // Its name as written; `null` for a new account.
  was: string | null;
  name: string;
  // One box at least, empty for an account with no shop.
  shops: string[];
}

// What stands under a row's name and under each of its shops; `null` for nothing.
export interface RowProblems {
  name: string | null;
  shops: (string | null)[];
}

let made = 0;
export const newRow = (account?: Account): AccountRow => ({
  key: ++made,
  was: account?.name ?? null,
  name: account?.name ?? "",
  shops: account && account.shops.length > 0 ? [...account.shops] : [""],
});

const shopKey = (name: string) => name.replace(/\s+/g, "").toLowerCase();
const shopsOf = (row: AccountRow) => row.shops.map((shop) => shop.trim()).filter((shop) => shop !== "");
// A new account with nothing typed is left out.
const isBlank = (row: AccountRow) => row.was === null && row.name.trim() === "" && shopsOf(row).length === 0;

export function problemsOf(rows: AccountRow[]): RowProblems[] {
  const words = texts.shopsPage;
  // The row that lists each shop, and the names taken, from the top.
  const listed = new Map<string, number>();
  const names = new Set<string>();
  return rows.map((row, at) => {
    const name = row.name.trim().toLowerCase();
    const taken = name !== "" && names.has(name);
    names.add(name);
    return {
      name: isBlank(row) ? null : name === "" ? words.noName : taken ? words.nameTaken : null,
      shops: row.shops.map((shop) => {
        const key = shopKey(shop);
        if (key === "") return null;
        const by = listed.get(key);
        if (by === undefined) listed.set(key, at);
        return by === undefined ? null : by === at ? words.twice : words.other(rows[by].name.trim());
      }),
    };
  });
}

// The accounts changed or new, and those of `accounts` no row is left of.
export function editsOf(accounts: Account[], rows: AccountRow[]): { edits: AccountEdit[]; deleted: string[] } {
  const edits = rows
    .filter((row) => !isBlank(row))
    .map((row) => ({ was: row.was, name: row.name.trim(), shops: shopsOf(row) }))
    .filter((edit) => {
      const before = accounts.find((account) => account.name === edit.was);
      return !before || before.name !== edit.name || JSON.stringify(before.shops) !== JSON.stringify(edit.shops);
    });
  const kept = new Set(rows.map((row) => row.was));
  return { edits, deleted: accounts.map((account) => account.name).filter((name) => !kept.has(name)) };
}
