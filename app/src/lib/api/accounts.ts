// Typed wrappers around the Tauri commands for the Shops page's *Accounts* tab. The Rust side sends
// snake_case fields; the interfaces here match it.

import { invoke } from "@tauri-apps/api/core";

export interface Account {
  name: string;
  shops: string[];
}

// The account the Rust side gives an order whose shop no account lists (`NO_ACCOUNT`).
export const NO_ACCOUNT = "No account";

// The accounts, in the order they were made.
export const accountsList = (): Promise<Account[]> => invoke("accounts_list");

// An account as the page leaves it: `was` is its name before, `null` for a new one.
export interface AccountEdit extends Account {
  was: string | null;
}

// Every change of the page at once: the accounts changed or new, and the names of those deleted.
// Resolves to the accounts as written, or rejects with the message to show in the form.
export const accountsSave = (edits: AccountEdit[], deleted: string[]): Promise<Account[]> =>
  invoke("accounts_save", { edits, deleted });
