// The texts of the questions a problem's Fix asks (new-batch.md › The read questions): a page with no
// Order ID, an order with no tracking ID, and orders whose courier the clues do not name; part of
// `texts` (`texts.questions`).

import { count } from "./count";

// "J&T Express", "J&T Express or SiCepat".
const either = (names: string[]) =>
  names.length < 2 ? names.join("") : `${names.slice(0, -1).join(", ")} or ${names[names.length - 1]}`;

// "Anteraja and IDX".
const both = (names: string[]) =>
  names.length < 2 ? names.join("") : `${names.slice(0, -1).join(", ")} and ${names[names.length - 1]}`;

export const questionTexts = {
  // Where the page is: "labels.pdf · page 3", "labels.pdf · pages 3–4".
  where: (file: string, page: number, last: number) =>
    `${file} · ${page === last ? `page ${page}` : `pages ${page}–${last}`}`,
  page: "The label page",
  orderId: {
    title: "Which order is this page?",
    intro: "No Order ID was read on this page.",
    field: "Order ID",
    // Where Save writes the form.
    formSaved: "Save writes it into Parse rules: Order ID.",
  },
  trackingId: {
    title: (orderId: string) => `What is the tracking ID of order ${orderId}?`,
    intro: "No tracking ID was read on this label.",
    field: "Tracking ID",
    // The form is a label profile's: the line names the one Save writes it into, the courier and its
    // profile kept on one line by no-break spaces.
    courierForm: (courier: string, profile: string, made: boolean) => {
      const named = `${courier} · ${profile}`.replaceAll(" ", "\u00a0");
      return made
        ? `Save writes it into Parse rules, in a new label profile: ${named}.`
        : `Save writes it into Parse rules: ${named}.`;
    },
  },
  courier: {
    title: (orders: number) =>
      orders === 1 ? "Which courier is this order?" : `Which courier are these ${count(orders, "order", "orders")}?`,
    // Two logos that disagree are both named, so a logo answered wrongly shows.
    clues: (logos: string[], forms: string[]) => {
      const fits = forms.length > 0 ? `the tracking ID fits ${either(forms)}` : "the tracking ID fits no courier";
      if (logos.length > 1) return `The logos say ${both(logos)}, ${fits}.`;
      if (logos.length === 1) return `The logo says ${logos[0]}, ${fits}.`;
      if (forms.length > 0) return `The tracking ID fits ${either(forms)}, and no logo says which.`;
      return "No clue on the label names a courier.";
    },
    orders: (n: number) => count(n, "order", "orders"),
  },
  // A value typed or picked is kept with this batch only: Read labels keeps it, a new batch asks again,
  // so the line says where it is kept for good.
  thisBatch: "For this batch only. To remember it for every batch, change Parse rules.",
  // The form editor.
  form: {
    field: "Pattern",
    hint: "A regex the whole ID fits, saved in the parse rules for every read.",
    // Under the Read after box.
    readAfter: "The words printed just before the ID. Leave it empty to find the ID anywhere.",
    fits: (token: string) => `Fits ${token}`,
    fitsNot: (token: string) => `Does not fit ${token}`,
    notRegex: "Not a regex",
  },
  use: "Use",
  addForm: "Add pattern",
  // A courier's tracking ID has one form: the button opens it to change.
  changeForm: "Change pattern",
  save: "Save",
  back: "Back",
  newCourier: "New courier",
  skip: "Skip",
  // *Try disabled*: the label profiles that are off, tried on the label.
  disabled: {
    button: "Try disabled",
    title: "Match this label with the disabled label profiles",
    none: "No disabled profile fits this label.",
    // After the profile's name: "fits this label.", "fits 3 of 4 orders."
    fits: (orders: number, asked: number) =>
      asked === 1
        ? "fits this label."
        : orders === asked
          ? `fits these ${count(asked, "order", "orders")}.`
          : `fits ${orders} of ${count(asked, "order", "orders")}.`,
    reads: (trackingId: string) => `It reads the tracking ID ${trackingId}.`,
    enable: "Enable",
    hint: "Use: for this batch only. Enable: this batch and every read from now on.",
  },
};
