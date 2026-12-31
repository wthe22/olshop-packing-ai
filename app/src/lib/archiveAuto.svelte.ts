// Settings › *Delete output PDFs of dates older than* (ui/settings.md): the number of days and
// **Disabled** / **Enabled**. Turning it on and a changed number ask first when they would delete any
// now; **Disabled** removes the number.

import * as api from "./api/archive";
import type { Archiving } from "./archiving.svelte";
import { texts } from "../texts";

// The number the box starts with.
export const FIRST_DAYS = 31;

export class ArchiveAuto {
  // The number box.
  days = $state(FIRST_DAYS);
  // On: `app.toml` holds the number.
  auto = $state(false);
  error = $state<string | null>(null);

  private readonly archiving: Archiving;
  // Counts the presses: what an older one still waits for changes nothing any more.
  private asked = 0;

  constructor(archiving: Archiving) {
    this.archiving = archiving;
  }

  load = async () => {
    await this.attempt(async () => {
      const days = await api.deleteOutputPdfsAfterDays();
      this.auto = days !== null;
      this.days = days ?? FIRST_DAYS;
    });
  };

  // **Disabled** / **Enabled**.
  turn = async (on: boolean) => {
    if (on) {
      await this.apply(this.days);
      return;
    }
    this.asked += 1;
    await this.attempt(async () => {
      await api.setDeleteOutputPdfsAfterDays(null);
      this.auto = false;
    }, texts.archive.notSaved);
  };

  // The number the box lost its focus with; written at once while on.
  changeDays = async (typed: number) => {
    const days = Number.isFinite(typed) ? Math.max(1, Math.round(typed)) : FIRST_DAYS;
    this.days = days;
    if (this.auto) await this.apply(days);
  };

  // Write `days`, asking first when it would delete any date's output PDFs now, and delete those at
  // once. Cancelled, the number written before stays.
  private apply = async (days: number) => {
    const mine = ++this.asked;
    await this.attempt(async () => {
      const scope: api.ArchiveScope = { kind: "older_than", days };
      const preview = await api.archivePreview(scope);
      if (mine !== this.asked) return;
      const archives = preview.dates.length > 0;
      const { dates, pdfs, bytes } = preview;
      if (archives && !(await this.archiving.ask("outputs", dates, dates, pdfs, bytes))) {
        await this.load();
        return;
      }
      await api.setDeleteOutputPdfsAfterDays(days);
      if (mine !== this.asked) return;
      this.auto = true;
      if (archives) await this.archiving.run(scope);
    }, texts.archive.notSaved);
  };

  // Do `job`; what stops it is told in `words` in place of the hint.
  private attempt = async (job: () => Promise<void>, words = (reason: string) => reason) => {
    this.error = null;
    try {
      await job();
    } catch (e) {
      this.error = words(String(e));
    }
  };
}
