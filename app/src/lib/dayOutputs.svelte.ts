// What the Day and Search screens do with a date's outputs: **Print** (the preview over the app's
// window; the group PDF is marked *Sent* as it opens), the *Sent* mark's ✕, the **Printed** tick, *Revert*, *Open*
// in the app's viewer (the shell's), and the viewer's own *Open* in the PC's PDF viewer. An output that is not there
// any more is written again first and checked, with the shell's dialog.

import * as dayData from "./api/day";
import type { Shell } from "./shell.svelte";
import { printPdf } from "./printPdf";
import { confirmBox } from "./confirm.svelte";
import { access } from "./readOnly.svelte";
import { texts } from "../texts";

// The label group a **Print** marks *Sent*.
export interface SentMark {
  batch: number;
  group: string;
}

export class DayOutputs {
  // The preview itself; the tests put a fake in its place, as they have no window.
  preview: (bytes: ArrayBuffer) => Promise<void> = printPdf;

  private readonly shell: Shell;

  constructor(shell: Shell) {
    this.shell = shell;
  }

  // **Print** output `file` of `day`. *Sent* is written once the preview is open, but not on a past date
  // that is read only: printing changes nothing of it.
  print = async (day: string, file: string, mark: SentMark) => {
    this.shell.error = null;
    const ready = await this.shell.waitFor(texts.day.writingAgain(file), () =>
      dayData.printOutput(day, file),
    );
    if (!ready) return;
    this.sayWritten(file, ready);
    if (ready.kind !== "not_kept") {
      try {
        await this.preview(await dayData.outputPdf(day, file));
        if (!access.pastLocked(day, this.shell.today)) {
          this.shell.showAfterSave(await dayData.setSent(day, mark.batch, mark.group, true));
        }
      } catch (e) {
        this.shell.error = String(e);
      }
    }
    if (day === this.shell.day) await this.shell.refreshOverview();
  };

  // What writing a missing output again met: why nothing was kept, or what failed after it was.
  private sayWritten(file: string, result: dayData.OpenResult) {
    if (result.kind === "not_kept") this.shell.error = texts.day.restoreFailed(file, result.errors);
    if (result.kind === "written_again") this.shell.showAfterSave(result.after_save);
  }

  // The *Sent* mark's ✕: the print was cancelled or failed.
  unsend = async (row: dayData.BatchView, pdf: dayData.GroupPdfView) => {
    this.shell.error = null;
    const { day } = this.shell;
    try {
      this.shell.showAfterSave(await dayData.setSent(day, row.batch, pdf.group, false));
      this.showMark(day, row.batch, pdf.group, { sent: null });
    } catch (e) {
      this.shell.error = String(e);
    }
  };

  // The **Printed** tick of one group PDF.
  setPrinted = async (row: dayData.BatchView, pdf: dayData.GroupPdfView, printed: boolean) => {
    this.shell.error = null;
    try {
      await this.markPrinted(row.batch, pdf.group, printed);
    } catch (e) {
      this.shell.error = String(e);
    }
  };

  // The tick written, for the Reprint screen too, which says itself why it could not be.
  markPrinted = async (batch: number, group: string, printed: boolean) => {
    const { day } = this.shell;
    this.shell.showAfterSave(await dayData.setPrinted(day, batch, group, printed));
    this.showMark(day, batch, group, { printed });
  };

  // A mark as it was written, shown without reading the date again: in a new overview, as the screens do not
  // see a change inside the one they have.
  private showMark(
    day: string,
    batch: number,
    group: string,
    mark: Partial<Pick<dayData.GroupPdfView, "sent" | "printed">>,
  ) {
    const { overview } = this.shell;
    if (overview?.day !== day) return;
    const marked = (pdf: dayData.GroupPdfView) => (pdf.group === group ? { ...pdf, ...mark } : pdf);
    const batches = overview.batches.map((row) =>
      row.batch === batch ? { ...row, pdfs: row.pdfs.map(marked) } : row,
    );
    this.shell.overview = { ...overview, batches };
  }

  // *Revert* the newest batch: confirm, then revert it, its PDFs saved into a folder the owner picks
  // (closing the picker reverts nothing) or discarded. Saved, the green line names their folder.
  revert = async (row: dayData.BatchView) => {
    const answer = await confirmBox.choose(texts.day.askRevert(row.batch));
    if (answer === "cancel") return;
    const saveTo = answer === "ok" ? await this.shell.pickFolder(texts.day.revertFolder(row.batch)) : null;
    if (answer === "ok" && saveTo === null) return;
    this.shell.error = null;
    try {
      const { folder, after_save } = await dayData.revertLast(this.shell.day, row, saveTo);
      await Promise.all([this.shell.refreshOverview(), this.shell.refreshPanel()]);
      if (folder) this.shell.showSaved(texts.day.revertSaved(row.batch, folder));
      this.shell.showAfterSave(after_save);
    } catch (e) {
      this.shell.error = String(e);
      // Another copy of the app may have changed the batch: it shows as it is now.
      await this.shell.refreshOverview();
    }
  };

  // *Open* an output of `day` in the app's viewer, at `page` (Search opens an order's first page); a
  // summary PDF written again has today's layout.
  view = async (day: string, file: string, page = 1) => {
    this.shell.error = null;
    const ready = await this.shell.waitFor(texts.day.writingAgain(file), () =>
      dayData.printOutput(day, file),
    );
    if (!ready) return;
    this.sayWritten(file, ready);
    if (ready.kind !== "not_kept") {
      try {
        const bytes = await dayData.outputPdf(day, file);
        await this.shell.viewer.show(texts.day.viewerTitle(day, file), bytes, page, () => this.open(day, file));
      } catch (e) {
        this.shell.error = String(e);
      }
    }
    if (ready.kind !== "opened" && day === this.shell.day) await this.shell.refreshOverview();
  };

  // An output of `day` in the PC's PDF viewer, the viewer's **Open with default app**; one that is not
  // there any more is written again first.
  open = async (day: string, file: string) => {
    this.shell.error = null;
    const opened = await this.shell.waitFor(texts.day.writingAgain(file), () =>
      dayData.openOutput(day, file),
    );
    if (!opened) return;
    this.sayWritten(file, opened);
    if (opened.kind !== "opened" && day === this.shell.day) await this.shell.refreshOverview();
  };
}
