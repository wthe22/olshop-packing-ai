// What would be lost by closing the screen that is open over the current one: that screen says, while it is
// open, how to ask for it. Its ×, Esc, a click beside it and the window's × then ask as its tabs do.

import { confirmBox } from "./confirm.svelte";
import { texts } from "../texts";

type Ask = () => Promise<boolean>;

let asking: Ask | null = null;

// Ask with `ask` before this screen closes, until the returned function is called: `onMount(() => askBefore(…))`.
export function askBefore(ask: Ask): () => void {
  asking = ask;
  return () => {
    if (asking === ask) asking = null;
  };
}

// Whether the screen may close: nothing would be lost, or the owner saved or discarded it.
export const mayClose = async (): Promise<boolean> => asking === null || asking();

// How changes not saved are written when the question about them is answered **Save**.
export interface Unsaved {
  // Whether they can be saved as they are.
  ready: () => boolean;
  // Whether they were written; if not, the form says why.
  save: () => Promise<boolean>;
}

let form: Unsaved | null = null;

// The form shown is written by `shown`, until the returned function is called.
export function formToSave(shown: Unsaved): () => void {
  form = shown;
  return () => {
    if (form === shown) form = null;
  };
}

// The one question about changes not saved, **Save**, **Discard** or **Cancel**: whether they may be left.
// `unsaved` is the form shown when not given; `name` is what was changed, where the page alone does not say it.
export async function leaveUnsaved(unsaved = form, name: string | null = null): Promise<boolean> {
  const answer = await confirmBox.choose(texts.askUnsaved(name, unsaved?.ready() ?? false));
  if (answer === "ok" && unsaved !== null) return unsaved.save();
  return answer === "other";
}
