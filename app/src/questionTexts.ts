// The texts of the questions asked after the logos and tags, before the accounts (new-batch.md ›
// Questions): a page with no Order ID, an order with no tracking ID, and orders whose courier the
// clues do not name; part of `texts` (`texts.questions`).

import { count } from "./count";

// "J&T Express", "J&T Express or SiCepat".
const either = (names: string[]) =>
  names.length < 2 ? names.join("") : `${names.slice(0, -1).join(", ")} or ${names[names.length - 1]}`;

export const questionTexts = {
  // Where the page is: "labels.pdf · page 3", "labels.pdf · pages 3–4".
  where: (file: string, page: number, last: number) =>
    `${file} · ${page === last ? `page ${page}` : `pages ${page}–${last}`}`,
  page: "The label page",
  orderId: {
    title: "Which order is this page?",
    intro: "No Order ID was read on this page.",
    field: "Order ID",
  },
  trackingId: {
    title: (orderId: string) => `What is the tracking ID of order ${orderId}?`,
    intro: "No tracking ID was read on this label.",
    field: "Tracking ID",
    // The form is the courier's own: setting it changes that courier in parser.toml.
    courierForm: (courier: string) => `The form is saved with ${courier}.`,
  },
  courier: {
    title: (orders: number) =>
      orders === 1 ? "Which courier is this order?" : `Which courier are these ${count(orders, "order", "orders")}?`,
    clues: (logo: string | null, forms: string[]) => {
      if (logo !== null && forms.length > 0) return `The logo says ${logo}, the tracking ID fits ${either(forms)}.`;
      if (logo !== null) return `The logo says ${logo}, the tracking ID fits no courier.`;
      if (forms.length > 0) return `The tracking ID fits ${either(forms)}, and no logo says which.`;
      return "No clue on the label names a courier.";
    },
    orders: (n: number) => count(n, "order", "orders"),
  },
  // A value typed or picked is for this batch only.
  thisBatch: "For this batch only. A new read asks again.",
  // The form editor.
  form: {
    field: "Form",
    hint: "A regex the whole ID fits, saved in parser.toml for every read.",
    fits: (token: string) => `Fits ${token}`,
    fitsNot: (token: string) => `Does not fit ${token}`,
    notRegex: "Not a regex",
  },
  use: "Use",
  addForm: "Add form",
  // A courier's tracking ID has one form: the button opens it to change.
  changeForm: "Change form",
  save: "Save",
  back: "Back",
  newCourier: "New courier",
  skip: "Skip",
  skipAll: "Skip all",
  abort: "Abort",
  abortTitle: "Discard this read and go back to the files",
};
