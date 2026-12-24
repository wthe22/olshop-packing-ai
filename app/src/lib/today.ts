// Today, followed while the program stays open. The start names it once; past midnight the date open would
// still be called today, and a new batch would go into it unasked. The open date itself stays: what is being
// done on it is not taken away, its title says *yesterday* from then on.

import type { Shell } from "./shell.svelte";

// How often the PC's date is looked at: a date read off the clock, nothing more.
const LOOK_MS = 10_000;

// The PC's date as the back end writes it, `2026-10-07`.
export function pcDate(now: Date): string {
  const two = (n: number) => String(n).padStart(2, "0");
  return `${now.getFullYear()}-${two(now.getMonth() + 1)}-${two(now.getDate())}`;
}

// One look: a new day is today from now on, and the panel lists it.
export async function lookAtToday(shell: Shell, now = new Date()): Promise<void> {
  const date = pcDate(now);
  if (shell.today === "" || shell.today === date) return;
  shell.today = date;
  if (!shell.needsFolder) await shell.refreshPanel();
}

// Look now and then, and when the window gets the focus (a PC that slept), until the returned function is
// called.
export function followToday(shell: Shell): () => void {
  const look = () => void lookAtToday(shell);
  const timer = setInterval(look, LOOK_MS);
  window.addEventListener("focus", look);
  return () => {
    clearInterval(timer);
    window.removeEventListener("focus", look);
  };
}
