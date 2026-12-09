// Typed wrappers around the Tauri commands for the side panel. The Rust side sends snake_case
// fields; the interfaces here match it.

import { invoke } from "@tauri-apps/api/core";

// One date of the data folder.
export interface DateRow {
  date: string;
  today: boolean;
  // Its saved orders of every account, from its summary; `null` outside the months asked for.
  orders: number | null;
  // Its files are damaged: it opens for viewing only. Known in the months asked for.
  damaged: boolean;
  // The date's folder, for *Open folder*; `null` before its first commit.
  folder: string | null;
  // Its PDFs were removed (archive.md). Known in the months asked for.
  archived: boolean;
}

export interface PanelView {
  // Newest first; today is always listed.
  dates: DateRow[];
}

// The dates, with the facts of those in `months` (`2026-12`): the first ask of a month reads its
// dates' summaries.
export const panelDates = (months: string[]): Promise<PanelView> => invoke("panel_dates", { months });
