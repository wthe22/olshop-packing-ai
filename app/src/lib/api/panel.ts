// Typed wrappers around the Tauri commands for the side panel. The Rust side sends snake_case
// fields; the interfaces here match it.

import { invoke } from "@tauri-apps/api/core";

// One date of the data folder.
export interface DateRow {
  date: string;
  today: boolean;
  // Its saved orders of every account, from its summary; `null` while the dates' summaries are
  // being read.
  orders: number | null;
  // Its files are damaged: it opens for viewing only.
  damaged: boolean;
  // The date's folder, for *Open folder*; `null` before its first commit.
  folder: string | null;
  // Its PDFs were removed (archive.md).
  archived: boolean;
}

export interface PanelView {
  // Newest first; today is always listed.
  dates: DateRow[];
  // The dates' summaries are still being read: no counts yet.
  loading: boolean;
}

export const panelDates = (): Promise<PanelView> => invoke("panel_dates");
