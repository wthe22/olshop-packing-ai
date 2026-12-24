// The window's ×, Alt+F4 and the taskbar's **Close window** while a batch is being prepared: asked first, as
// another date asks. Listened for only then: a window with nothing to lose closes as any window does.

import { getCurrentWindow } from "@tauri-apps/api/window";
import { confirmBox } from "./confirm.svelte";
import { texts } from "../texts";

// Ask before the window closes, until the returned function is called.
export function askBeforeClosing(): () => void {
  const listening = getCurrentWindow().onCloseRequested(async (event) => {
    if (!(await confirmBox.ask(texts.day.askDiscardDraft))) event.preventDefault();
  });
  return () => void listening.then((stop) => stop());
}
