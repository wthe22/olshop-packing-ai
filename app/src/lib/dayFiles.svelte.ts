// What the Day screen does with a date's files: the answer to a file changed outside the program or
// missing.

import * as dayData from "./api/day";
import type { Shell } from "./shell.svelte";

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
}
