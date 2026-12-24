// The label profile form's texts, part of `texts` (`texts.profiles`): the form the Parse rules page's
// label profiles open in place of their table.

import type { Question } from "./lib/confirm.svelte";

export const profileTexts = {
  name: "Name",
  courier: "Courier",
  // The switch on top of the form, and the line beside it.
  enabled: "Enabled",
  disabled: "Disabled",
  enabledHint: "Labels are read with it.",
  disabledHint: "Labels are read as if it were not there, and its logos are asked about again.",
  trackingIds: "Tracking IDs",
  trackingIdsHint: "Tried from the top. With Read after, the ID right after those words.",
  keywords: "Keywords",
  keywordsHint:
    "Words that name the courier on a label with no image at its top (no logo and no shop strip), matched whole and as written.",
  logos: "Logos",
  logosHint:
    "The logos that name it, by their hash. Move to gives one to another courier now; × forgets one, and the next read asks about it again.",
  delete: "Delete",
  askDelete: (courier: string, name: string): Question => ({
    title: `Delete ${courier} · ${name}?`,
    body: "Its courier stays. The next read asks about its logos again.",
    warning: true,
    ok: "Delete",
  }),
} as const;
