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
  codeHint: "How saved orders and sort rules name it. It cannot change once saved.",
  codeKept: "How saved orders and sort rules name it, so it does not change.",
  notCode: "Not an ID: only a to z, 0 to 9 and -",
  codeTaken: "Another courier has this ID",
  trackingId: "Tracking ID",
  // Under the tracking-ID box: whether the form fits the label's tracking ID, else how it is written.
  formHint: "A regex the whole tracking ID fits: TG\\d{10} is TG and ten digits.",
  fits: (token: string) => `Fits ${token} on this label`,
  fitsNot: (token: string) => `Does not fit ${token} on this label`,
  notRegex: "Not a regex",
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
