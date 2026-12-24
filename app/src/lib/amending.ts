// *Amend* the newest batch: confirm, then read the batch's own inputs again and open the *Redo batch `<b>`*
// Plan screen at once, the draft open. The batch's file list is kept, so *Back* shows the selection page; the
// read's `read-progress` events show on the Day screen until then. Another date opened meanwhile lets the
// amend go: nothing of it is shown under that date.

import { listen } from "@tauri-apps/api/event";
import * as batch from "./api/batch";
import type { BatchView } from "./api/day";
import { confirmBox } from "./confirm.svelte";
import { amendOpens } from "./planFlow";
import type { Shell } from "./shell.svelte";
import { texts } from "../texts";

export async function amendBatch(shell: Shell, row: BatchView): Promise<void> {
  if (!(await confirmBox.ask(texts.day.askAmend(row.batch, row.sort_rule)))) return;
  const { day } = shell;
  shell.busy = true;
  shell.error = null;
  shell.amendReading = null;
  const unlisten = await listen<batch.ReadProgress>("read-progress", (event) => {
    if (shell.day === day) shell.amendReading = event.payload;
  });
  try {
    const begin = await batch.startAmend(day, row.batch);
    if (shell.day === day) {
      shell.readResult = begin.read;
      shell.files = begin.files;
      shell.checkBefore = false;
      shell.amendBatch = begin.batch;
      shell.draftOpen = true;
      shell.savedMessage = null;
      shell.overlay = null;
      shell.screen = amendOpens();
    } else {
      await batch.discardDraft();
    }
  } catch (e) {
    if (shell.day === day) shell.error = String(e);
  }
  unlisten();
  shell.amendReading = null;
  shell.busy = false;
}
