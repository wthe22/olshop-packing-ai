// Cleanup (archive.md) as the shell runs it: the ticked dates of the Cleanup page, and the output
// PDFs of the dates older than Settings' number when it is turned on and at each start. Each asks
// first, naming the dates, the PDFs and their size, except the one at start, which the owner chose in
// Settings. More than one date shows its progress in the shell's dialog.

import * as archive from "./api/archive";
import type { Shell } from "./shell.svelte";
import { access } from "./readOnly.svelte";
import { confirmBox } from "./confirm.svelte";
import { formatSize } from "../size";
import { formatDateRuns } from "../dates";
import { texts } from "../texts";

export class Archiving {
  private readonly shell: Shell;

  constructor(shell: Shell) {
    this.shell = shell;
  }

  // The question for deleting `what` of `dates`, `pdfs` PDFs taking `bytes`; the dates' spans are
  // counted among `among`. `false` when the owner cancels.
  ask = (what: archive.ArchiveWhat, dates: string[], among: string[], pdfs: number, bytes: number): Promise<boolean> =>
    confirmBox.ask(texts.archive.ask(what, dates.length, formatDateRuns(dates, among), pdfs, formatSize(bytes)));

  // Delete what `scope` covers; when any PDF was deleted or left, the panel and the open date are
  // shown again. A PDF that was not deleted is named.
  run = async (scope: archive.ArchiveScope): Promise<archive.ArchiveOutcome | null> => {
    if (this.shell.writing) return null;
    this.shell.writing = true;
    const what = scope.kind === "dates" ? scope.what : "outputs";
    const stop = await archive.onArchiveStep((step) => {
      if (step.of > 1) this.shell.working = texts.archive.progress(what, step.date, step.number, step.of);
    });
    let outcome: archive.ArchiveOutcome | null = null;
    try {
      outcome = await archive.archiveScope(scope);
      if (outcome.left.length > 0) this.shell.error = texts.archive.left(what, outcome.left);
    } catch (e) {
      this.shell.error = String(e);
    }
    stop();
    this.shell.working = null;
    this.shell.writing = false;
    if (outcome === null || outcome.cleaned.length > 0 || outcome.left.length > 0) {
      await Promise.all([this.shell.refreshPanel(), this.shell.refreshOverview()]);
    }
    return outcome;
  };

  // At start, once the folder is open: the output PDFs of the dates older than Settings' number,
  // when it is on. Read-only, nothing.
  atStart = async () => {
    if (access.readOnly) return;
    try {
      const days = await archive.deleteOutputPdfsAfterDays();
      if (days !== null) await this.run({ kind: "older_than", days });
    } catch (e) {
      this.shell.error = String(e);
    }
  };
}
