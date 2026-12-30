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
  disabledHint: "This profile is not used to read labels. The app will ask about its logos again.",
  trackingIds: "Tracking IDs",
  trackingIdsHint: "Tried from the top. With Read after, the ID right after those words.",
  keywords: "Keywords",
  keywordsHint:
    "Words that identify the courier when a label has no image at the top. Type them exactly as printed.",
  logos: "Logos",
  logosHint:
    "Logos that identify this courier. If you remove one, The app will ask about it again.",
  delete: "Delete",
  askDelete: (courier: string, name: string): Question => ({
    title: `Delete ${courier} · ${name}?`,
    body: "The courier will not be deleted. The app will ask about its logos again at the next read.",
    warning: true,
    ok: "Delete",
  }),
} as const;
