// The Parse rules page's texts, part of `texts` (`texts.parseRules`): every part of `parser.toml`
// as rows, and the list forms. The courier form's own texts are `texts.couriers`.

import { count } from "./count";

export const parseRulesTexts = {
  title: "Parse rules",
  couriers: "Couriers",
  // Under a courier's name, joined by " · ".
  readAfter: (caption: string) => `Read after ${caption}`,
  prints: (words: string[]) => `Prints ${words.join(", ")}`,
  logos: (n: number) => count(n, "logo", "logos"),
  noForm: "No tracking ID",
  notCouriers: (n: number) => `Not couriers: ${count(n, "image", "images")}`,
  notCouriersHint: "The buying channels' strips, never asked about.",
  askForgetNot: (n: number) => ({
    title: `Forget the ${count(n, "image", "images")} that are not couriers?`,
    body: "The next read asks about each of them again.",
    ok: "Forget",
  }),
  couriersHint: "A label's courier is named when its logo and its tracking ID both fit.",
  orderId: "Order ID",
  anywhere: "Anywhere on the page",
  afterCaption: "After a caption",
  shipBy: "Ship by",
  readAfterRow: "Read after",
  packingList: "Packing list",
  pagesThatPrint: "Pages that print",
  // A list with nothing in it.
  none: "None",
  change: "Change",
  forget: "Forget",
  add: "Add",

  // The list forms: their titles and the line under each.
  lists: {
    order_id_forms: {
      title: "Order ID anywhere on the page",
      hint: "A word of the label that fits one of these whole is its Order ID, tried in order.",
    },
    order_id_captioned: {
      title: "Order ID after a caption",
      hint: "The ID printed right after the caption, when no form anywhere on the page fits.",
    },
    ship_by: {
      title: "Ship by",
      hint: "A label's ship-by date is printed after one of these, as dd/mm/yyyy.",
    },
    packing_list: {
      title: "Packing list",
      hint: "A page that prints one of these is the shop's packing list, not a label.",
    },
  },
  caption: "Caption",
  form: "Form",
  addEntry: "+ Add",
  remove: "Remove",
  notRegex: "Not a regex",
} as const;
