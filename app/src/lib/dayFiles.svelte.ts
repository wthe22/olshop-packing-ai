// What the Day screen does with a date's files: the answer to a file changed
// outside the program or missing, **Check data**, and **Read labels again**, asked first and shown
// in the shell's dialog with its progress.

import * as dayData from "./api/day";
import type { Shell } from "./shell.svelte";
import { confirmBox } from "./confirm.svelte";
import { texts } from "../texts";

export class DayFiles {
  // What the last **Check data** found on the open date; `null` until it ran there.
  checked = $state<{ day: string; data: dayData.CheckData } | null>(null);

  private readonly shell: Shell;

  constructor(shell: Shell) {
    this.shell = shell;
  }

  answer = async (choice: dayData.FilesChoice) => {
    try {
      await dayData.answerFiles(this.shell.day, choice);
    } catch (e) {
      this.shell.error = String(e);
    }
    await this.shell.refreshOverview();
  };

  check = async () => {
    const day = this.shell.day;
    const data = await this.withSteps(texts.day.checking, () => dayData.checkData(day));
    if (data) this.checked = { day, data };
  };

  readAgain = async () => {
    const day = this.shell.day;
    if (!(await confirmBox.ask(texts.day.askReadAgain))) return;
    const result = await this.withSteps(texts.day.readingAgain, () => dayData.readLabelsAgain(day));
    if (result && !result.written) this.shell.error = texts.day.readAgainFailed(result.errors);
    if (result?.written) this.checked = null;
    await Promise.all([this.shell.refreshOverview(), this.shell.refreshPanel()]);
  };

  // `job` in the shell's dialog, its line following the `read-again-step` event.
  private withSteps = async <T>(first: string, job: () => Promise<T>): Promise<T | null> => {
    let batch = "";
    const stop = await dayData.onReadAgainStep((step) => {
      if (step.kind === "batch") batch = texts.day.readBatch(step.batch, step.number, step.of);
      else this.shell.working = texts.day.readPage(batch, step.page, step.pages);
    });
    try {
      return await this.shell.waitFor(first, job);
    } finally {
      stop();
    }
  };
}
