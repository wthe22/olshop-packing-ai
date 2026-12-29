// Work that follows typing: `soon` runs it once no key came for a moment, never at each letter; `stop`
// drops one that waits. Called while a component is made: closing the component drops it too.

import { onDestroy } from "svelte";

const REST_MS = 250;

export function rested(work: () => void) {
  let waiting: ReturnType<typeof setTimeout> | undefined;
  const stop = () => clearTimeout(waiting);
  const soon = () => {
    stop();
    waiting = setTimeout(work, REST_MS);
  };
  onDestroy(stop);
  return { soon, stop };
}
