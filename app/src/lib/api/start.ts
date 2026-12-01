// Typed wrappers around the Tauri commands for the start, the shell's file
// opens and *About*. The Rust side sends snake_case fields; the interfaces here match it.

import { invoke } from "@tauri-apps/api/core";
import type { Theme } from "../theme";

// The data folder chosen, and why it could not be opened as usual (start.md, *Read-only*): then
// the window offers **Open read-only**.
export interface FolderChoice {
  data_folder: string;
  problem: string | null;
  // The folder in use was chosen again and stays read-only.
  read_only: boolean;
}

export interface StartInfo {
  exe_dir: string;
  // The data folder `packing-app.toml` names; null until one is chosen.
  data_folder: string | null;
  // Why the data folder could not be opened as usual; no date opens until the owner answers.
  problem: string | null;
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
  // The schema this copy writes, of each stored file.
  schemas: { file: string; schema: string }[];
}

export const startInfo = (): Promise<StartInfo> => invoke("start_info");

export const useProgramFolder = (): Promise<FolderChoice> => invoke("use_program_folder");

export const chooseDataFolder = (path: string): Promise<FolderChoice> =>
  invoke("choose_data_folder", { path });

// **Open read-only**.
export const openReadOnly = (): Promise<void> => invoke("read_only");

export const openPath = (path: string): Promise<void> =>
  invoke("open_path", { path });

export const showInFolder = (path: string): Promise<void> =>
  invoke("show_in_folder", { path });

// The theme menu: stored in `packing-app.toml`; the OS title bar follows it.
export const setTheme = (theme: Theme): Promise<void> => invoke("set_theme", { theme });

export const about = (): Promise<About> => invoke("about");

// Settings › *Data*: the keys of the program's files this version does not know, kept and not used.
export const unknownKeys = (): Promise<string[]> => invoke("unknown_keys");
