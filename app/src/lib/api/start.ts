// Typed wrappers around the Tauri commands for the start, the shell's file
// opens and *About*. The Rust side sends snake_case fields; the interfaces here match it.

import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { Theme } from "../theme";

// A date the migration writes again (`2026-10-07`: its `day.toml`), the schema its `day.toml` names
// now, and, after an attempt that left it, why.
export interface MigrationFile {
  date: string;
  schema: string;
  reason: string | null;
}

// The dates saved by an older schema (start.md, *Older dates*): the window asks before they are
// written again, and names each date in its details.
export interface Migration {
  to: string;
  files: MigrationFile[];
}

// The data folder chosen, and why it could not be opened as usual (start.md, *Read-only*): then
// the window offers **Open read-only**.
export interface FolderChoice {
  data_folder: string;
  problem: string | null;
  // The folder in use was chosen again and stays read-only.
  read_only: boolean;
  // The dates saved by an older schema; none when every date is current.
  migration?: Migration | null;
}

export interface StartInfo {
  exe_dir: string;
  // The data folder `packing-app.toml` names; null until one is chosen.
  data_folder: string | null;
  // Why the data folder could not be opened as usual; no date opens until the owner answers.
  problem: string | null;
  // The owner chose to look at the data folder without changing it.
  read_only: boolean;
  // The dates saved by an older schema: the window asks before it writes them again.
  migration?: Migration | null;
  pdfium_ready: boolean;
  today: string;
  // The program's shown version (`v` + the version); the title bar's brand text is the program's
  // name and this.
  version: string;
  // The theme `packing-app.toml` names.
  theme: Theme;
}

// Settings › *About*.
export interface About {
  version: string;
  built: string;
  pdfium: string;
  // The schema this copy writes, of each stored file, and its older schemas this copy migrates (none: it
  // migrates none).
  schemas: { file: string; schema: string; migrates: string[] }[];
}

export const startInfo = (): Promise<StartInfo> => invoke("start_info");

export const useProgramFolder = (): Promise<FolderChoice> => invoke("use_program_folder");

export const chooseDataFolder = (path: string): Promise<FolderChoice> =>
  invoke("choose_data_folder", { path });

// **Open read-only**.
export const openReadOnly = (): Promise<void> => invoke("read_only");

// **Migrate**: each date is written again; what comes back is the files that could not be, with their
// reasons (none: all done). `progress` is told the date being written and how many there are.
export async function migrateData(
  progress: (done: number, all: number) => void,
): Promise<Migration> {
  const unlisten = await listen<{ done: number; all: number }>("migrate-progress", (event) =>
    progress(event.payload.done, event.payload.all),
  );
  try {
    return await invoke("migrate_data");
  } finally {
    unlisten();
  }
}

export const showInFolder = (path: string): Promise<void> =>
  invoke("show_in_folder", { path });

// The theme menu: stored in `packing-app.toml`; the OS title bar follows it.
export const setTheme = (theme: Theme): Promise<void> => invoke("set_theme", { theme });

export const about = (): Promise<About> => invoke("about");

// Settings › *Data*: the keys of the program's files this version does not know, kept and not used.
export const unknownKeys = (): Promise<string[]> => invoke("unknown_keys");
