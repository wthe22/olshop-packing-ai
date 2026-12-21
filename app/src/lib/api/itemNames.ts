// The *Item names* tab of the Shops page: the separators item names are shown up to, kept in the data folder's
// `config.toml`; none: names are shown whole.

import { invoke } from "@tauri-apps/api/core";

export const itemNameSeparators = (): Promise<string[]> => invoke("item_name_separators");

// Resolves to the list as written, or rejects with the message to show in the form.
export const setItemNameSeparators = (separators: string[]): Promise<string[]> =>
  invoke("set_item_name_separators", { separators });
