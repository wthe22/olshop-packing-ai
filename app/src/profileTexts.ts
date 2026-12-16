// The label profile form's texts, part of `texts` (`texts.profiles`): the form the Parse rules page's
// label profiles open.

export const profileTexts = {
  newTitle: "New label profile",
  changeTitle: (name: string) => `Change ${name}`,
  name: "Name",
  courier: "Courier",
  use: "Use",
  on: "On",
  off: "Off",
  useHint: "Off: labels are read as if it were not there, and its logos are asked about again.",
  trackingIds: "Tracking IDs",
  trackingIdsHint: "Tried in order. With Read after, the ID right after those words; empty: anywhere on the label.",
  keywords: "Keywords",
  keywordsHint: "Words on the label that name the courier where no logo can, each matched whole and as written.",
  logos: "Logos",
  logosHint: "The logos the read prompt was told are this profile's. × forgets one: the next read asks again.",
  // A logo's box before the owner describes it.
  logo: (n: number) => `Logo ${n}`,
  forget: "Forget",
  delete: "Delete",
  askDelete: (name: string) => ({
    title: `Delete ${name}?`,
    body: "Its courier stays. The next read asks about its logos again.",
    ok: "Delete",
  }),
} as const;
