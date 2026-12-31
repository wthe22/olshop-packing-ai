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
    title: "What is the Order ID of this page?",
    intro: "No Order ID was read on this page.",
    field: "Order ID",
    // The tooltip of **Use** while the box is empty.
    typeFirst: "Type the Order ID first",
    // Where Save writes the form.
    formSaved: "Save writes it into Parse rules: Order ID.",
  },
  trackingId: {
    title: (orderId: string) => `What is the tracking ID of order ${orderId}?`,
    intro: "No tracking ID was read on this label.",
    field: "Tracking ID",
    typeFirst: "Type the tracking ID first",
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
      orders === 1 ? "Which courier delivers this order?" : `Which courier delivers these ${count(orders, "order", "orders")}?`,
    // Two logos that disagree are both named, so a logo answered wrongly shows.
    clues: (logos: string[], forms: string[]) => {
      const matches = `the tracking ID matches ${forms.length > 0 ? either(forms) : "no courier"}`;
      if (logos.length > 1) return `The logos say ${both(logos)}, ${matches}.`;
      if (logos.length === 1) return `The logo says ${logos[0]}, ${matches}.`;
      if (forms.length > 0) return `The tracking ID matches ${either(forms)}, and no logo says which.`;
      return "Nothing on the label shows the courier.";
    },
    orders: (n: number) => count(n, "order", "orders"),
  },
  // A value typed or picked is kept with this batch only: Read labels keeps it, a new batch asks again,
  // so the line says where it is kept for good.
  thisBatch: "For this batch only. To remember it for every batch, change Parse rules.",
  // The form editor.
  form: {
    field: "Pattern",
    hint: "A regex that matches the whole ID, saved in Parse rules for every batch.",
    // The tooltip of **Save** while the box is empty.
    typeFirst: "Type a pattern first",
    // Under the Text before box.
    textBefore: "The text printed just before the ID. Leave it empty to find the ID anywhere.",
    fits: (token: string) => `Matches ${token}`,
    fitsNot: (token: string) => `Does not match ${token}`,
    notRegex: "Not a valid regex",
  },
  use: "Use",
  addForm: "Add pattern",
  // A courier's tracking ID has one form: the button opens it to change.
  changeForm: "Change pattern",
  save: "Save",
  back: "Back",
  newCourier: "New courier",
  skip: "Skip",
  // *Try disabled profiles*: the label profiles that are off, tried on the label.
  disabled: {
    button: "Try disabled profiles",
    none: "No disabled profile matches this label.",
    // After the profile's name: "matches this label.", "matches 3 of 4 orders."
    fits: (orders: number, asked: number) =>
      asked === 1
        ? "matches this label."
        : orders === asked
          ? `matches these ${count(asked, "order", "orders")}.`
          : `matches ${orders} of ${count(asked, "order", "orders")}.`,
    reads: (trackingId: string) => `It reads the tracking ID ${trackingId}.`,
    enable: "Enable",
    hint: "Use: for this batch only. Enable: for this batch and every later one.",
  },
};
