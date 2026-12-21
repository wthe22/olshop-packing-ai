// Settings' *Item name separators*, kept in the data folder's `config.toml`, in the words of the file:
// `" | ", " / "`; empty: names are shown whole.

import { invoke } from "@tauri-apps/api/core";

export const itemNameSeparators = (): Promise<string> => invoke("item_name_separators");

// Resolves to the text as written, or rejects with the message to show under the setting.
export const setItemNameSeparators = (typed: string): Promise<string> =>
  invoke("set_item_name_separators", { typed });
