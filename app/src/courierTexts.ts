// The couriers' texts, part of `texts` (`texts.couriers`): Settings' Couriers group and the courier
// form the logo prompt's *New courier* opens.

export const courierTexts = {
  group: "Couriers",
  // The group's last row, beside **Add**.
  groupHint: "A label's courier is named when its logo and its tracking ID both fit.",
  // Under a courier's name: its tracking-ID form, its instant tags, or neither.
  instant: (tags: string[]) => `Instant labels: ${tags.join(", ")}`,
  noForm: "No tracking ID",
  add: "Add",
  change: "Change",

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
  back: "Back",
  cancel: "Cancel",
  save: "Save",
} as const;
