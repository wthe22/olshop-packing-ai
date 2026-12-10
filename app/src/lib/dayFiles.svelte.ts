// What the Day screen does with a date's files: the answer to a file changed
// outside the program or missing, and **Read labels again**, asked first and shown in the shell's
// dialog with its progress.

import * as dayData from "./api/day";
import type { Shell } from "./shell.svelte";
import { confirmBox } from "./confirm.svelte";
import { texts } from "../texts";

export class DayFiles {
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

  readAgain = async () => {
    const day = this.shell.day;
    if (!(await confirmBox.ask(texts.day.askReadAgain))) return;
    const result = await this.withSteps(texts.day.readingAgain, () => dayData.readLabelsAgain(day));
    if (result && !result.written) this.shell.error = texts.day.readAgainFailed(result.errors);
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
