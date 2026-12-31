// The courier form's texts, part of `texts` (`texts.couriers`): the form the Parse rules page's
// couriers and the logo prompt's and the questions' *New courier* open.

import type { Question } from "./lib/confirm.svelte";
import { count } from "./count";

export const courierTexts = {
  // The logo prompt's button.
  newCourier: "New courier",
  name: "Name",
  courierId: "Courier ID",
  // Under a new courier's ID box, drafted from its name; under a written courier's ID.
  codeHint: "Saved orders and sort rules use this ID for the courier. It cannot be changed later.",
  codeKept: "Saved orders and sort rules use this ID for the courier, so it cannot be changed.",
  notCode: "Use only a to z, 0 to 9 and -",
  codeTaken: "Another courier has this ID",
  trackingId: "Tracking ID",
  // Under the tracking-ID box: whether the form matches the label's tracking ID, else how it is written.
  formHint: "A regex that matches the whole tracking ID: TG\\d{10} is TG and ten digits.",
  fits: (token: string) => `Matches ${token} on this label`,
  fitsNot: (token: string) => `Does not match ${token} on this label`,
  notRegex: "Not a valid regex",
  delete: "Delete",
  // The tooltip of **Delete** while a sort rule picks the courier.
  picked: (rule: string) => `Sort rule ${rule} picks it`,
  askDelete: (name: string, code: string, profiles: number): Question => ({
    title: `Delete ${name}?`,
    body:
      profiles === 0
        ? `Orders saved with it show ${code} instead of its name.`
        : `Its ${count(profiles, "label profile", "label profiles")} will also be deleted. Orders saved with it show ${code} instead of its name.`,
    warning: true,
    ok: "Delete",
  }),
  add: "Add",
  back: "Back",
  cancel: "Cancel",
  save: "Save",
} as const;
