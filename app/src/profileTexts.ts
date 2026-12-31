// The label profile form's texts, part of `texts` (`texts.profiles`): the form the Parse rules page's
// label profiles open in place of their table.

import type { Question } from "./lib/confirm.svelte";

export const profileTexts = {
  name: "Name",
  courier: "Courier",
  // The switch on top of the form, and the line beside it.
  enabled: "Enabled",
  disabled: "Disabled",
  enabledHint: "This profile is used to read labels.",
  disabledHint: "This profile is not used to read labels. The app will ask about its logos again.",
  trackingIds: "Tracking IDs",
  trackingIdsHint: "The patterns are tried from the top. If Text before is filled in, the ID is read right after that text.",
  keywords: "Keywords",
  keywordsHint:
    "Words that identify the courier when a label has no image at the top. Type them exactly as printed.",
  logos: "Logos",
  logosHint:
    "Logos that identify this courier. If you remove one, the app will ask about it again.",
  delete: "Delete",
  // `logos`: how many the profile has.
  askDelete: (courier: string, name: string, logos: number): Question => ({
    title: `Delete ${courier} · ${name}?`,
    body: `The courier ${courier} will stay.${logos === 0 ? "" : " The app will ask about this profile's logos again at the next read."}`,
    warning: true,
    ok: "Delete",
  }),
} as const;
