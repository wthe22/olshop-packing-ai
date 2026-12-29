// The window's ×, Alt+F4 and the taskbar's **Close window** while something would be lost: a screen with changes
// not saved asks as its own × does, then a batch being prepared as another date does. Listened for only then: a
// window with nothing to lose closes as any window does.

import { getCurrentWindow } from "@tauri-apps/api/window";
import { confirmBox } from "./confirm.svelte";
import { mayClose } from "./leaving";
import { texts } from "../texts";

// Ask before the window closes, until the returned function is called. `preparing`: whether a batch is.
export function askBeforeClosing(preparing: () => boolean): () => void {
  const mayEnd = async () =>
    (await mayClose()) && (!preparing() || (await confirmBox.ask(texts.day.askDiscardDraft)));
  const listening = getCurrentWindow().onCloseRequested(async (event) => {
    if (!(await mayEnd())) event.preventDefault();
  });
  return () => void listening.then((stop) => stop());
}
