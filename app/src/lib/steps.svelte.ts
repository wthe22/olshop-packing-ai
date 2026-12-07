// Rows drawn in steps, so a long table never holds the window on a slow PC: the first rows, then
// more each time the list is scrolled near its end (`nearEnd`).

export const STEP = 100;

export class Steps {
  shown = $state(STEP);

  more = () => {
    this.shown += STEP;
  };
}

// A Svelte action: calls `onNear` when the node comes near the bottom of the scrolled list.
export function nearEnd(node: HTMLElement, onNear: () => void) {
  const observer = new IntersectionObserver(
    (entries) => {
      if (entries.some((entry) => entry.isIntersecting)) onNear();
    },
    { rootMargin: "600px" },
  );
  observer.observe(node);
  return { destroy: () => observer.disconnect() };
}
