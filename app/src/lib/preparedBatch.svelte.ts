// The batch being prepared, from **New batch** or **Amend** until it is saved or let go: its files, its read,
// and whether the back end has its draft open. One thing holds all of it, so leaving the batch leaves nothing
// of it behind: not a read still running, not a draft.
//
// The flow is Day → New batch → Sort → Day; an amend is Day → Sort (the batch's own files read again) →
// *Back* → the amend's selection page → Sort → Day. The Sort screen's *Back* returns to the PDF selection
// page with the files still listed, for a new batch and an amend alike.

import { listen } from "@tauri-apps/api/event";
import * as api from "./api/batch";
import type { BatchView } from "./api/day";
import { confirmBox } from "./confirm.svelte";
import type { Shell } from "./shell.svelte";
import { texts } from "../texts";
import { formatDay } from "../dates";

export class PreparedBatch {
  // The chosen files, kept here so *Back* on the Sort screen shows the list again with them.
  files = $state<api.FileCheck[]>([]);
  // The tick *Check the 7 dates before* of the file list; off for each new batch.
  checkBefore = $state(false);
  // The batch being redone, from **Amend** until the flow ends; `null` for a new batch.
  redo = $state<number | null>(null);
  // The last read that went through; `open`: the back end holds its draft.
  read = $state.raw<api.ReadResult | null>(null);
  open = $state(false);
  // Counts the plans the back end rebuilt under an open Sort screen, which then opens again.
  planVersion = $state(0);
  // **Read labels** runs on the New batch screen.
  reading = $state(false);
  // *Amend* reads the batch's own files, on the Day screen; and its progress, once there is one.
  amending = $state(false);
  amendReading = $state<api.ReadProgress | null>(null);

  // The labels of an interrupted save being read again, under a dialog.
  reopening = $state<api.ReadProgress | null>(null);
  // The Sort screen saves as it opens.
  saveAtOnce = false;

  private readonly shell: Shell;
  // Counts the batches let go: an amend's answer for one of them is dropped.
  private gone = 0;

  constructor(shell: Shell) {
    this.shell = shell;
  }

  // Its files are listed, being read or read.
  get preparing(): boolean {
    return (this.shell.screen === "new-batch" || this.shell.screen === "plan") && this.files.length > 0;
  }

  // Labels are being read: nothing else that needs the PDFs can start before the read ends.
  get readsLabels(): boolean {
    return this.reading || this.amending;
  }

  // Ask to discard the batch before leaving it; an amend still reading is let go without a question.
  leave = async (): Promise<boolean> => {
    if ((this.preparing || this.open) && !(await confirmBox.ask(texts.day.askDiscardDraft))) return false;
    await this.letGo();
    return true;
  };

  // Nothing is written. The back end ends a read still running with it, so none opens a draft later.
  private letGo = async () => {
    const something = this.preparing || this.open || this.amending;
    this.gone += 1;
    this.forget();
    if (something) await api.discardDraft();
  };

  private forget() {
    this.files = [];
    this.redo = null;
    this.read = null;
    this.open = false;
    this.reading = false;
    this.amending = false;
    this.amendReading = null;
  }

  // *New batch*; on a date ahead of today, only when the owner says so. A past date offers it only
  // with **Read only** off, which is the owner's say.
  start = async () => {
    const { shell } = this;
    if (shell.day > shell.today) {
      const [day, today] = [formatDay(shell.day), formatDay(shell.today)];
      if (!(await confirmBox.ask(texts.day.askNotToday(day, today)))) return;
    }
    shell.error = null;
    shell.savedMessage = null;
    shell.overlay = null;
    this.forget();
    this.checkBefore = false;
    shell.screen = "new-batch";
  };

  // *Amend* the newest batch: confirm, then read the batch's own inputs again and open its Sort screen at
  // once. Its files are kept, so *Back* shows the selection page. Another date opened meanwhile lets the
  // amend go: nothing of it is shown under that date.
  amend = async (row: BatchView) => {
    if (!(await confirmBox.ask(texts.day.askAmend(row.batch)))) return;
    const { shell } = this;
    const { gone } = this;
    this.amending = true;
    shell.error = null;
    const unlisten = await listen<api.ReadProgress>("read-progress", (event) => {
      if (gone === this.gone) this.amendReading = event.payload;
    });
    try {
      const begin = await api.startAmend(shell.day, row.batch);
      if (gone === this.gone) {
        this.read = begin.read;
        this.files = begin.files;
        this.checkBefore = false;
        this.redo = begin.batch;
        this.open = true;
        shell.savedMessage = null;
        shell.screen = "plan";
      }
    } catch (e) {
      if (gone === this.gone) shell.error = String(e);
    }
    unlisten();
    if (gone !== this.gone) return;
    this.amending = false;
    this.amendReading = null;
  };

  // **View** on a save or an amend that was interrupted: its labels read again into the Sort screen as it was
  // left. False when an input PDF is gone.
  reopen = async (name: string): Promise<boolean> => {
    this.reopening = { page: 0, pages: 0 };
    const unlisten = await listen<api.ReadProgress>("read-progress", (event) => (this.reopening = event.payload));
    try {
      const begin = await api.viewInterrupted(name);
      if (begin === null) return false;
      this.read = begin.read;
      this.files = begin.files;
      this.checkBefore = false;
      this.redo = begin.read.amend;
      this.open = true;
      this.shell.screen = "plan";
      return true;
    } finally {
      unlisten();
      this.reopening = null;
    }
  };

  // **Yes** on its question: the Sort screen opens again and saves, as if **Save batch** was pressed.
  saveAgain = () => {
    this.saveAtOnce = true;
    this.planVersion += 1;
  };

  // Asked once by the Sort screen as it opens.
  takeSaveAtOnce = (): boolean => {
    const at = this.saveAtOnce;
    this.saveAtOnce = false;
    return at;
  };

  // *Back* on the Sort screen: the PDF selection page again, the files still listed and the draft kept; a new
  // *Read labels* replaces it, so the plan changes are lost. Nothing is written and nothing is asked.
  back = () => {
    this.shell.screen = "new-batch";
  };

  // A read ended, or the batch goes on as it now is: the read the file list and the Sort screen
  // show, the draft open. A screen opened over it meanwhile stays, with what is typed in it.
  onPlan = (result: api.ReadResult) => {
    this.read = result;
    this.open = true;
    this.shell.screen = "new-batch";
  };

  // *Check* pressed on the file list: the read shown with what it found.
  onPicked = (result: api.ReadResult) => {
    this.read = result;
  };

  toPlan = () => {
    this.shell.screen = "plan";
  };

  onSaved = async (result: api.SaveResult) => {
    const { shell } = this;
    this.forget();
    shell.overlay = null;
    shell.showAfterSave(result.after_save);
    shell.screen = "day";
    shell.showSaved(texts.day.saved(result.batch, result.pdfs));
    await Promise.all([shell.refreshOverview(), shell.refreshPanel()]);
  };

  // *Cancel* on the PDF selection page: the Day screen, asked first as for another date when a file is listed.
  cancel = async () => {
    if (await this.leave()) this.shell.screen = "day";
  };

  // *Cancel amend*: the Day screen, with nothing asked.
  cancelAmend = async () => {
    await this.letGo();
    this.shell.screen = "day";
  };

  // A sort rule or a reminder was written: the plan follows the file, so the Sort screen opens again on
  // the rebuilt plan.
  refreshPlan = async () => {
    if (!this.open || !this.read) return;
    try {
      const plan = await api.plan([]);
      if (!this.read) return;
      this.read = { ...this.read, plan };
      this.planVersion += 1;
    } catch (e) {
      this.shell.error = String(e);
    }
  };
}
