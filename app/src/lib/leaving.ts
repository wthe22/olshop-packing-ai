// What would be lost by closing the screen that is open over the current one: that screen says, while it is
// open, how to ask for it. Its ×, Esc and a click beside it then ask as its tabs do.

type Ask = () => Promise<boolean>;

let asking: Ask | null = null;

// Ask with `ask` before this screen closes, until the returned function is called: `onMount(() => askBefore(…))`.
export function askBefore(ask: Ask): () => void {
  asking = ask;
  return () => {
    if (asking === ask) asking = null;
  };
}

// Whether the screen may close: nothing would be lost, or the owner discards it.
export const mayClose = async (): Promise<boolean> => asking === null || asking();
