// The courier form's texts, part of `texts` (`texts.couriers`): the form the Parse rules page's
// couriers and the logo prompt's and the questions' *New courier* open.

import { count } from "./count";

export const courierTexts = {
  // The logo prompt's button.
  newCourier: "New courier",
  newTitle: "New courier",
  changeTitle: (name: string) => `Change ${name}`,
  name: "Name",
  trackingId: "Tracking ID",
  // Under the tracking-ID box: whether the form fits the label's tracking ID, else how it is written.
  formHint: "A regex the whole tracking ID fits: TG\\d{10} is TG and ten digits.",
  fits: (token: string) => `Fits ${token} on this label`,
  fitsNot: (token: string) => `Does not fit ${token} on this label`,
  notRegex: "Not a regex",
  delete: "Delete",
  // The tooltip of **Delete** while a sort rule picks the courier.
  picked: (rule: string) => `Sort rule ${rule} picks it`,
  askDelete: (name: string, code: string, profiles: number) => ({
    title: `Delete ${name}?`,
    body:
      profiles === 0
        ? `Orders saved with it show ${code} instead of its name.`
        : `Its ${count(profiles, "label profile", "label profiles")} go too. Orders saved with it show ${code} instead of its name.`,
    ok: "Delete",
  }),
  add: "Add",
  back: "Back",
  cancel: "Cancel",
  save: "Save",
} as const;
