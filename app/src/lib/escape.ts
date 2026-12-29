// Escape closes only what stands on top: a form, a question or a box takes the key before the page
// under it sees it. No `leave`: the key goes on.
export function takeEscape(event: KeyboardEvent, leave: (() => void) | null | undefined) {
  if (event.key !== "Escape" || !leave) return;
  event.preventDefault();
  event.stopPropagation();
  leave();
}
