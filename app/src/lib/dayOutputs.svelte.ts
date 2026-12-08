// What the Day and Search screens do with a date's outputs: **Print** (the preview over the app's
// window; a group PDF is marked *Sent* as it opens), the *Sent* mark's ✕, the **Printed** tick, *Open*
// in the app's viewer (Search's: an order's stored input), and the viewer's own *Open* in the PC's PDF
// viewer. An output that is not there any more is written again first and checked, with the shell's
// dialog.

import * as dayData from "./api/day";
import type { Shell } from "./shell.svelte";
import { printPdf } from "./printPdf";
import { PdfView } from "./pdfView.svelte";
import { togglePrinted } from "./printed";
import { texts } from "../texts";

// The label group a **Print** marks *Sent*; a summary PDF or a reprint marks nothing.
export interface SentMark {
  batch: number;
  group: string;
}

export class DayOutputs {
  // The preview itself; the tests put a fake in its place, as they have no window.
  preview: (bytes: ArrayBuffer) => Promise<void> = printPdf;

  // The output the app's viewer shows.
  readonly viewer = new PdfView();

  private readonly shell: Shell;

  constructor(shell: Shell) {
    this.shell = shell;
  }

  // **Print** output `file` of `day`. *Sent* is written once the preview is open.
  print = async (day: string, file: string, mark: SentMark | null) => {
    const ready = await this.shell.waitFor(texts.day.writingAgain(file), () =>
      dayData.printOutput(day, file),
    );
    if (!ready) return;
    if (ready.kind === "not_kept") {
      this.shell.error = texts.day.restoreFailed(file, ready.errors);
    } else {
      try {
        await this.preview(await dayData.outputPdf(day, file));
        if (mark) await dayData.setSent(day, mark.batch, mark.group, true);
      } catch (e) {
        this.shell.error = String(e);
      }
    }
    if ((mark || ready.kind !== "opened") && day === this.shell.day) {
      await this.shell.refreshOverview();
    }
  };

  // The *Sent* mark's ✕: the print was cancelled or failed.
  unsend = async (row: dayData.BatchView, pdf: dayData.GroupPdfView) => {
    try {
      await dayData.setSent(this.shell.day, row.batch, pdf.group, false);
      pdf.sent = null;
    } catch (e) {
      this.shell.error = String(e);
    }
  };

  // The **Printed** tick of one group PDF: write it and update the batch's rows in place, without
  // reloading the whole overview. The tick rule is the pure [`togglePrinted`].
  setPrinted = async (row: dayData.BatchView, pdf: dayData.GroupPdfView, printed: boolean) => {
    try {
      await dayData.setPrinted(this.shell.day, row.batch, pdf.group, printed);
      const ticked = row.pdfs.filter((item) => item.printed).map((item) => item.group);
      const groups = togglePrinted(ticked, pdf.group, printed);
      for (const item of row.pdfs) item.printed = groups.includes(item.group);
    } catch (e) {
      this.shell.error = String(e);
    }
  };

  // *Open* an output of `day` in the app's viewer, at `page` (Search opens an order's first page); a
  // summary PDF written again has today's layout.
  view = async (day: string, file: string, page = 1) => {
    const ready = await this.shell.waitFor(texts.day.writingAgain(file), () =>
      dayData.printOutput(day, file),
    );
    if (!ready) return;
    if (ready.kind === "not_kept") {
      this.shell.error = texts.day.restoreFailed(file, ready.errors);
    } else {
      try {
        this.viewer.show(day, file, await dayData.outputPdf(day, file), page);
      } catch (e) {
        this.shell.error = String(e);
      }
    }
    if (ready.kind !== "opened" && day === this.shell.day) await this.shell.refreshOverview();
  };

  // Search's *Open*: the stored input `file` of `day` an order was read from, in the app's viewer at
  // the order's first page, titled with the name it was read under. An input is never written again.
  viewInput = async (day: string, file: string, name: string, page: number) => {
    try {
      this.viewer.show(day, file, await dayData.outputPdf(day, file), page, name);
    } catch (e) {
      this.shell.error = String(e);
    }
  };

  // The viewer's **Open with default app**: the file it shows, in the PC's PDF viewer.
  openShown = async () => {
    const shown = this.viewer.shown;
    if (shown) await this.open(shown.day, shown.file);
  };

  // An output of `day` in the PC's PDF viewer; one that is not there any more is written again first.
  open = async (day: string, file: string) => {
    const opened = await this.shell.waitFor(texts.day.writingAgain(file), () =>
      dayData.openOutput(day, file),
    );
    if (!opened) return;
    if (opened.kind === "not_kept") this.shell.error = texts.day.restoreFailed(file, opened.errors);
    if (opened.kind !== "opened" && day === this.shell.day) await this.shell.refreshOverview();
  };
}
