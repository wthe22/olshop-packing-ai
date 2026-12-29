// Other copies of the app, on this PC or another, may use the same data folder. Each time the
// window gets the focus the back end looks for what they wrote, and the shell reads again what it
// shows: the Day screen and the panel.

import { dataChanges } from "./api/changes";
import type { Shell } from "./shell.svelte";

// One look, and what the shell reads again.
export const lookForChanges = async (shell: Shell): Promise<void> => {
  const found = await dataChanges(shell.day);
  if (found.day) await shell.refreshOverview();
  if (found.panel) await shell.refreshPanel();
};

// Look each time the window gets the focus while a data folder is open, until the returned function
// is called. A look that fails (the folder out of reach for a moment) is tried again at the next
// focus; a focus during a look does not start a second.
export const followChanges = (shell: Shell): (() => void) => {
  let looking = false;
  const look = async () => {
    if (looking || shell.needsFolder) return;
    looking = true;
    try {
      await lookForChanges(shell);
    } catch {
      // Nothing to do: the next focus looks again.
    } finally {
      looking = false;
    }
  };
  window.addEventListener("focus", look);
  return () => window.removeEventListener("focus", look);
};
