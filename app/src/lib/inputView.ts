// New batch's **Open**: a listed input PDF in the app's one viewer, titled with its name, at a page (a
// finding's line opens at its first page). The viewer's **Open with default app** opens the file in the
// PC's PDF viewer. A file that cannot be read, gone from disk since it was listed, is the shell's error
// line, and nothing else changes.

import * as batch from "./api/batch";
import type { Shell } from "./shell.svelte";

// The file a New batch row or a finding's line names.
export interface InputFile {
  path: string;
  name: string;
}

export async function viewInput(shell: Shell, file: InputFile, page: number) {
  try {
    const bytes = await batch.inputPdf(file.path);
    await shell.viewer.show(file.name, bytes, page, () => openInput(shell, file.path));
  } catch (e) {
    shell.error = String(e);
  }
}

async function openInput(shell: Shell, path: string) {
  try {
    await batch.openInput(path);
  } catch (e) {
    shell.error = String(e);
  }
}
