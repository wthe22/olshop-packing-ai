// One account of the Shops page's *Accounts* tab as its form holds it while it is edited: its name and its
// shops, what is wrong with a box, and what **Save** sends. The back end refuses the same; spaces and upper
// and lower case do not make two shops different.

import type { Account, AccountEdit } from "./api/accounts";
import { texts } from "../texts";

// An account name is at most this many characters.
export const ACCOUNT_LIMIT = 40;

export interface AccountDraft {
  // Its name as written; `null` for a new account.
  was: string | null;
  name: string;
  // One box at least, empty for an account with no shop.
  shops: string[];
}

// What stands under the name and under each shop; `null` for nothing.
export interface DraftProblems {
  name: string | null;
  shops: (string | null)[];
}

// The form of `account`, or of a new one (`null`).
export const draftOf = (account: Account | null): AccountDraft => ({
  was: account?.name ?? null,
  name: account?.name ?? "",
  shops: account && account.shops.length > 0 ? [...account.shops] : [""],
});

const shopKey = (name: string) => name.replace(/\s+/g, "").toLowerCase();
const shopsOf = (draft: AccountDraft) => draft.shops.map((shop) => shop.trim()).filter((shop) => shop !== "");

// What is wrong with the form against `others`, every other account as written.
export function problemsOf(draft: AccountDraft, others: Account[]): DraftProblems {
  const words = texts.shopsPage;
  const name = draft.name.trim().toLowerCase();
  const typed = new Set<string>();
  return {
    name: name === "" ? words.noName : others.some((other) => other.name.toLowerCase() === name) ? words.nameTaken : null,
    shops: draft.shops.map((shop) => {
      const key = shopKey(shop);
      if (key === "") return null;
      if (typed.has(key)) return words.twice;
      typed.add(key);
      const by = others.find((other) => other.shops.some((listed) => shopKey(listed) === key));
      return by ? words.other(by.name) : null;
    }),
  };
}

// The first problem, for the foot: its box may be out of sight.
export const firstProblem = (problems: DraftProblems): string | null =>
  problems.name ?? problems.shops.find((shop) => shop !== null) ?? null;

// What **Save** sends; `null` while the form is as `account` is written (a new one: nothing typed). An
// empty box is left out.
export function editOf(account: Account | null, draft: AccountDraft): AccountEdit | null {
  const edit = { was: draft.was, name: draft.name.trim(), shops: shopsOf(draft) };
  if (account === null) return edit.name === "" && edit.shops.length === 0 ? null : edit;
  const same = account.name === edit.name && JSON.stringify(account.shops) === JSON.stringify(edit.shops);
  return same ? null : edit;
}
