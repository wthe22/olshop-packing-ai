// The Cleanup page's state (ui/archive.md): every date with its size, the ticked dates and what
// **Delete Output PDFs** and **Delete All PDFs** would delete of them; each asks first. Read-only,
// nothing is ticked or written. The markup is `ArchiveScreen.svelte`.

import { listen } from "@tauri-apps/api/event";
import * as api from "./api/archive";
import type { Progress } from "./api/progress";
import type { Archiving } from "./archiving.svelte";
import { access } from "./readOnly.svelte";
import { formatDateRuns } from "../dates";

export class ArchivePage {
  view = $state.raw<api.ArchivePage | null>(null);
  // The dates read before the page first shows; `null` until the first is told.
  progress = $state<Progress | null>(null);
  ticked = $state<string[]>([]);
  error = $state<string | null>(null);
  // The date last ticked or cleared by a click without Shift: where a Shift+click's range starts.
  private anchor: string | null = null;

  private readonly archiving: Archiving;

  constructor(archiving: Archiving) {
    this.archiving = archiving;
  }

  load = async () => {
    await this.attempt(this.reread);
  };

  // The dates as the data folder is now; a ticked date that no longer holds a PDF is cleared.
  private reread = async () => {
    const unlisten = await listen<Progress>("archive-page-progress", (event) => {
      if (this.view === null) this.progress = event.payload;
    });
    let view: api.ArchivePage;
    try {
      view = await api.archivePage();
    } finally {
      unlisten();
    }
    this.view = view;
    this.progress = null;
    this.ticked = this.ticked.filter(this.tickableDate);
  };

  private rows = () => this.view?.dates ?? [];
  // What deleting `what` would delete of `row`; `null`: nothing.
  private pdfsOf = (row: api.ArchiveRow, what: api.ArchiveWhat) => (what === "all" ? row.archive : row.outputs);
  // A date that holds a PDF it can delete has a tick.
  canTick = (row: api.ArchiveRow) => row.archive !== null;
  private tickableDate = (date: string) => this.rows().some((row) => row.date === date && this.canTick(row));
  isTicked = (date: string) => this.ticked.includes(date);

  // A click on a date's tick; with Shift, every date between the last click and this one is ticked.
  tick = (date: string, shift: boolean) => {
    if (access.readOnly || !this.tickableDate(date)) return;
    const dates = this.rows().map((row) => row.date);
    const from = this.anchor === null ? -1 : dates.indexOf(this.anchor);
    if (shift && from >= 0) {
      const to = dates.indexOf(date);
      const between = dates.slice(Math.min(from, to), Math.max(from, to) + 1);
      this.ticked = [...new Set([...this.ticked, ...between.filter(this.tickableDate)])];
      return;
    }
    this.ticked = this.isTicked(date) ? this.ticked.filter((one) => one !== date) : [...this.ticked, date];
    this.anchor = date;
  };

  // The numbers of `rows` added up: a folded month's row.
  sums = (rows: api.ArchiveRow[]) => {
    const sum = (field: (row: api.ArchiveRow) => number) => rows.reduce((total, row) => total + field(row), 0);
    return {
      orders: sum((row) => row.orders),
      input_pdfs: sum((row) => row.input_pdfs),
      output_pdfs: sum((row) => row.output_pdfs),
      input_bytes: sum((row) => row.input_bytes),
      output_bytes: sum((row) => row.output_bytes),
      data_bytes: sum((row) => row.data_bytes),
      other_bytes: sum((row) => row.other_bytes),
      size_bytes: sum((row) => row.size_bytes),
    };
  };

  // The dates of `rows` that hold a PDF.
  tickable = (rows: api.ArchiveRow[]) => rows.filter(this.canTick).map((row) => row.date);

  // A month's tick is on when every date of it that holds a PDF is ticked.
  monthTicked = (rows: api.ArchiveRow[]) => {
    const dates = this.tickable(rows);
    return dates.length > 0 && dates.every(this.isTicked);
  };

  // A click on a month's tick ticks its dates that hold a PDF, or clears them when all are.
  tickMonth = (rows: api.ArchiveRow[]) => {
    if (access.readOnly) return;
    const dates = this.tickable(rows);
    this.ticked = this.monthTicked(rows)
      ? this.ticked.filter((date) => !dates.includes(date))
      : [...new Set([...this.ticked, ...dates])];
  };

  // The ticked dates that hold what deleting `what` deletes, those PDFs and their bytes.
  chosen = (what: api.ArchiveWhat) => {
    const rows = this.rows().filter((row) => this.isTicked(row.date) && this.pdfsOf(row, what) !== null);
    return {
      dates: rows.map((row) => row.date),
      pdfs: rows.reduce((sum, row) => sum + (this.pdfsOf(row, what)?.pdfs ?? 0), 0),
      bytes: rows.reduce((sum, row) => sum + (this.pdfsOf(row, what)?.bytes ?? 0), 0),
    };
  };

  // Every date that holds what deleting `what` deletes: the spans of the chosen dates are counted
  // among them, so a date that holds none of it breaks no span.
  private among = (what: api.ArchiveWhat) =>
    this.rows()
      .filter((row) => this.pdfsOf(row, what) !== null)
      .map((row) => row.date);

  // The foot: the ticked dates, as spans, and the size of their PDFs.
  foot = () => {
    const { dates, bytes } = this.chosen("all");
    return { dates: dates.length, range: formatDateRuns(dates, this.among("all")), bytes };
  };

  // **Delete Output PDFs** or **Delete All PDFs** of the ticked dates, asked first.
  remove = async (what: api.ArchiveWhat) => {
    const { dates, pdfs, bytes } = this.chosen(what);
    if (dates.length === 0 || !(await this.archiving.ask(what, dates, this.among(what), pdfs, bytes))) return;
    await this.archiving.run({ kind: "dates", dates, what });
    this.ticked = [];
    this.anchor = null;
    await this.attempt(this.reread);
  };

  private attempt = async (job: () => Promise<void>) => {
    this.error = null;
    try {
      await job();
    } catch (e) {
      this.error = String(e);
    }
  };
}
