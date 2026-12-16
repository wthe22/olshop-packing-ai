// The Parse rules page's texts, part of `texts` (`texts.parseRules`): every part of `parser.toml`
// as rows, and the list forms. The courier and label profile forms' own texts are `texts.couriers`
// and `texts.profiles`.

import { count } from "./count";

export const parseRulesTexts = {
  title: "Parse rules",
  couriers: "Couriers",
  // Under a courier's name.
  profileCount: (n: number) => (n === 0 ? "No label profile" : count(n, "label profile", "label profiles")),
  couriersHint: "What orders show. Its label profiles name it on a label.",
  profiles: "Label profiles",
  // Under a profile's name, joined by " · ".
  after: (caption: string) => `after ${caption}`,
  keywords: (words: string[]) => `Keywords ${words.join(", ")}`,
  logos: (n: number) => count(n, "logo", "logos"),
  noForm: "No tracking ID",
  off: "Off",
  profilesHint: "One label layout each: a label is named when its logo and its tracking ID both fit.",
  notCouriers: (n: number) => `Not couriers: ${count(n, "image", "images")}`,
  notCouriersHint: "The buying channels' strips, never asked about.",
  askForgetNot: (n: number) => ({
    title: `Forget the ${count(n, "image", "images")} that are not couriers?`,
    body: "The next read asks about each of them again.",
    ok: "Forget",
  }),
  orderId: "Order ID",
  shipBy: "Ship by",
  triedInOrder: "Tried in order",
  packingList: "Packing list",
  pagesThatPrint: "Pages headed",
  // A list with nothing in it.
  none: "None",
  change: "Change",
  forget: "Forget",
  add: "Add",

  // The list forms: their titles and the line under each.
  lists: {
    order_id: {
      title: "Order ID",
      hint:
        "Tried in order. With Read after, the ID right after those words; empty: a word of the label the pattern fits whole.",
    },
    ship_by: {
      title: "Ship by",
      hint: "Tried in order: the date printed after the words, in its format: %d day, %m month, %Y year.",
    },
    packing_list: {
      title: "Packing list",
      hint: "A page headed by one of these, with no courier logo, receiver or sender, is the shop's packing list.",
    },
  },
  readAfter: "Read after",
  pattern: "Pattern",
  format: "Format",
  description: "Description",
  addEntry: "+ Add",
  up: "Up",
  down: "Down",
  remove: "Remove",
  notRegex: "Not a regex",
} as const;
