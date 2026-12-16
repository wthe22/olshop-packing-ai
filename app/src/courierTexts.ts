// The courier form's texts, part of `texts` (`texts.couriers`): the form the Parse rules page's
// **Change** and **Add** and the logo prompt's *New courier* open.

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
  // The Parse rules page's boxes.
  readAfter: "Read after",
  readAfterHint: "Empty: anywhere on the label.",
  prints: "Prints",
  printsHint: "Words the label prints that name this courier.",
  logos: "Logos",
  forget: "Forget",
  askForget: (name: string, n: number) => ({
    title: `Forget ${name}'s ${count(n, "logo", "logos")}?`,
    body: "The next read asks about them again.",
    ok: "Forget",
  }),
  delete: "Delete",
  // The tooltip of **Delete** while a sort rule picks the courier.
  picked: (rule: string) => `Sort rule ${rule} picks it`,
  askDelete: (name: string, code: string) => ({
    title: `Delete ${name}?`,
    body: `Orders saved with it show ${code} instead of its name.`,
    ok: "Delete",
  }),
  add: "Add",
  back: "Back",
  cancel: "Cancel",
  save: "Save",
} as const;
