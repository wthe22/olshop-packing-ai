// Typed wrappers around the Tauri commands for the start, the shell's file
// opens and *About*. The Rust side sends snake_case fields; the interfaces here match it.

import { invoke } from "@tauri-apps/api/core";
import type { Theme } from "../theme";

// The data folder chosen, and its dates that still keep a journal (start.md, *Dates with a
// journal*): while there is one, the folder is not opened until the owner answers.
export interface FolderChoice {
  data_folder: string;
  journal_dates: string[];
  // The folder in use was chosen again and stays read-only.
  read_only: boolean;
}

export interface StartInfo {
  exe_dir: string;
  // The data folder `packing-app.toml` names; null until one is chosen.
  data_folder: string | null;
  // Its dates that still keep a journal; no date opens until the owner answers.
  journal_dates: string[];
  // The owner chose to look at the data folder without changing it.
  read_only: boolean;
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
  schema: string;
}

export const startInfo = (): Promise<StartInfo> => invoke("start_info");

export const useProgramFolder = (): Promise<FolderChoice> => invoke("use_program_folder");

export const chooseDataFolder = (path: string): Promise<FolderChoice> =>
  invoke("choose_data_folder", { path });

// **Open read-only**.
export const openReadOnly = (): Promise<void> => invoke("read_only");

// **Open**: the folder opens; each date that keeps a journal stays read-only.
export const openWithJournals = (): Promise<void> => invoke("open_with_journals");

export const openPath = (path: string): Promise<void> =>
  invoke("open_path", { path });

export const showInFolder = (path: string): Promise<void> =>
  invoke("show_in_folder", { path });

// The theme menu: stored in `packing-app.toml`; the OS title bar follows it.
export const setTheme = (theme: Theme): Promise<void> => invoke("set_theme", { theme });

export const about = (): Promise<About> => invoke("about");

// Settings › *Data*: the keys of the program's files this version does not know, kept and not used.
export const unknownKeys = (): Promise<string[]> => invoke("unknown_keys");
