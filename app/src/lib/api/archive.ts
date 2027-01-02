// Typed wrappers around the Tauri commands of the Archive page (ui/archive.md) and of archiving at
// start. The Rust side sends snake_case fields; the interfaces here match it.

import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";

// What a cleanup deletes: every known PDF, or the output PDFs only.
export type ArchiveWhat = "all" | "outputs";

// The dates an archive is asked for: the ticked dates (every PDF, or the output PDFs only), or the
// dates more than `days` days before today (their output PDFs).
export type ArchiveScope =
  | { kind: "dates"; dates: string[]; what: ArchiveWhat }
  | { kind: "older_than"; days: number };

// What archiving the asked dates would delete; today, a date with no batch and an archived date
// are passed over.
export interface ArchivePreview {
  // Oldest first.
  dates: string[];
  pdfs: number;
  bytes: number;
}

// What archiving one date would delete.
export interface Pdfs {
  pdfs: number;
  bytes: number;
}

// One date of the Archive page.
export interface ArchiveRow {
  date: string;
  today: boolean;
  // Its saved orders.
  orders: number;
  // Every file of its folder together, in bytes.
  size_bytes: number;
  archived: boolean;
  // Its output PDFs were removed, its input PDFs kept.
  outputs_removed: boolean;
  // The input PDFs and the output PDFs in its folder, and their sizes; the size of its date files
  // (`day.toml`, `label-pages.csv` and the others files.md lists) and of every other file.
  input_pdfs: number;
  output_pdfs: number;
  input_bytes: number;
  output_bytes: number;
  data_bytes: number;
  other_bytes: number;
  // What archiving it would delete; `null`: it cannot be archived, and has no tick.
  archive: Pdfs | null;
  // What *Output PDFs only* would delete; `null`: it cannot, or it holds no output PDF.
  outputs: Pdfs | null;
}

export interface ArchivePage {
  // The data folder's size.
  total_bytes: number;
  // Newest first.
  dates: ArchiveRow[];
}

// The date being archived (the `archive-step` event).
export interface ArchiveStep {
  date: string;
  number: number;
  of: number;
}

// A PDF Windows refused to delete, most often open in a viewer.
export interface LeftPdf {
  date: string;
  file: string;
}

export interface ArchiveOutcome {
  // The dates any PDF was deleted of now.
  cleaned: string[];
  left: LeftPdf[];
}

export const archivePage = (): Promise<ArchivePage> => invoke("archive_page");

export const archivePreview = (scope: ArchiveScope): Promise<ArchivePreview> =>
  invoke("archive_preview", { scope });

export const archiveScope = (scope: ArchiveScope): Promise<ArchiveOutcome> =>
  invoke("archive_scope", { scope });

export const onArchiveStep = (handler: (step: ArchiveStep) => void): Promise<UnlistenFn> =>
  listen<ArchiveStep>("archive-step", (event) => handler(event.payload));

// Settings' *Delete output PDFs of dates older than*, kept in the data folder's `config.toml`: its
// number of days; `null`: off.
export const deleteOutputPdfsAfterDays = (): Promise<number | null> => invoke("delete_output_pdfs_after_days");

export const setDeleteOutputPdfsAfterDays = (days: number | null): Promise<void> =>
  invoke("set_delete_output_pdfs_after_days", { days });
