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

// `parser.toml` or `config.toml` of an older format (start.md, *Older dates*): the schema it names, the
// one it becomes, the name the old file is kept under beside it, and, after an attempt that left it,
// why.
export interface RulesMigration {
  schema: string;
  to: string;
  backup: string;
  reason: string | null;
}

// The dates saved by an older schema and the rules files of an older format (start.md, *Older
// dates*): the window asks before they are written again, and names each in its details.
export interface Migration {
  to: string;
  files: MigrationFile[];
  parser?: RulesMigration | null;
  config?: RulesMigration | null;
}

// How a change that did not finish was left: nothing was changed yet; interrupted, to be tried again or
// cancelled; saved, its files only to be moved in; or not as Packing left it, which is tampering: its own
// data damaged, or the date's files changed after it stopped.
export type LeftState = "nothing_changed" | "interrupted" | "saved" | "operation_damaged" | "date_changed";

export const isTampered = (change: UnfinishedChange) =>
  change.state === "operation_damaged" || change.state === "date_changed";

// A change that did not finish (start.md, *A change that did not finish*): its folder in `working/`,
// the date, what it was doing, the PDF a *make again* writes, how it was left, and whether it can be
// taken away.
export interface UnfinishedChange {
  name: string;
  date: string;
  batch: number | null;
  operation: string | null;
  file: string | null;
  state: LeftState;
  can_discard: boolean;
}

// What carrying a change out again came to: the check's findings (the change was cancelled), the PDFs left
// out, what failed after the save, and the changes still unfinished.
export interface ResumeResult {
  errors: string[];
  warnings: string[];
  left_out: string[];
  after_save: string[];
  unfinished: UnfinishedChange[];
}

// The data folder chosen, and why it could not be opened as usual (start.md, *Read-only*): then
// the window offers **Open in Read-only**, or **Choose another folder** when it is not there.
export interface FolderChoice {
  data_folder: string;
  problem: string | null;
  folder_missing: boolean;
  // The folder in use was chosen again and stays read-only.
  read_only: boolean;
  // The changes that did not finish: asked about before anything else.
  unfinished?: UnfinishedChange[];
  // The dates saved by an older schema; none when every date is current.
  migration?: Migration | null;
}

export interface StartInfo {
  exe_dir: string;
  // The data folder `packing-app.toml` names; null until one is chosen.
  data_folder: string | null;
  // Why the data folder could not be opened as usual; no date opens until the owner answers.
  problem: string | null;
  // It is not there, so there is no data to view: the window offers **Choose another folder**.
  folder_missing: boolean;
  // The owner chose to look at the data folder without changing it.
  read_only: boolean;
  // The changes that did not finish: asked about before anything else.
  unfinished?: UnfinishedChange[];
  // The dates saved by an older schema: the window asks before it writes them again.
  migration?: Migration | null;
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

// **Open in Read-only**.
export const openReadOnly = (): Promise<void> => invoke("read_only");

// Read-only ended: the folder opened again as at start.
export const leaveReadOnly = (): Promise<FolderChoice> => invoke("leave_read_only");

// The changes left unfinished now, looked at after an error.
export const unfinishedChanges = (): Promise<UnfinishedChange[]> => invoke("unfinished_changes");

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

// The change in `name` carried out again, or finished when it is saved already.
export const resumeUnfinished = (name: string): Promise<ResumeResult> => invoke("resume_unfinished", { name });

// The change in `name` cancelled: the changes still unfinished.
export const discardUnfinished = (name: string): Promise<UnfinishedChange[]> =>
  invoke("discard_unfinished", { name });

export const showInFolder = (path: string): Promise<void> =>
  invoke("show_in_folder", { path });

// The theme menu: stored in `packing-app.toml`; the OS title bar follows it.
export const setTheme = (theme: Theme): Promise<void> => invoke("set_theme", { theme });

export const about = (): Promise<About> => invoke("about");

// Settings › *Data*: the keys of the program's files this version does not know, kept and not used.
export const unknownKeys = (): Promise<string[]> => invoke("unknown_keys");
