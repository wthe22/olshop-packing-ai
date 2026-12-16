// The Parse rules page's texts, part of `texts` (`texts.parseRules`): every part of `parser.toml`
// as rows, and the list forms. The courier and label profile forms' own texts are `texts.couriers`
// and `texts.profiles`.

import { count } from "./count";

export const parseRulesTexts = {
  title: "Parse rules",
  // The tabs, then the line under them and the card of each.
  couriers: "Couriers",
  couriersHint: "The names orders show. A label gets its courier from a label profile.",
  courierHead: "Courier",
  profilesHead: "Label profiles",
  // A courier no label profile names.
  none: "None",
  // Drawn after a plus icon.
  newCourier: "New courier",
  profiles: "Label profiles",
  profilesHint: "One for each label layout of a courier. A label gets that courier when its logo and tracking ID fit.",
  profileHead: "Label profile",
  // Beside the name of a profile that is switched off.
  disabled: "Disabled",
  newProfile: "New profile",
  notCouriers: (n: number) => `Not couriers: ${count(n, "image", "images")}`,
  notCouriersHint: "The buying channels' strips, never asked about.",
  askForgetNot: (n: number) => ({
    title: `Forget the ${count(n, "image", "images")} that are not couriers?`,
    body: "The next read asks about each of them again.",
    ok: "Forget",
  }),
  orderId: "Order ID",
  shipBy: "Ship by",
  packingList: "Packing list",
  change: "Change",
  forget: "Forget",
  // The foot band of every form.
  unsaved: "Unsaved changes",
  // Leaving a tab with unsaved changes.
  askDiscard: {
    title: "Discard the changes?",
    body: "They are not saved yet and will be lost.",
    ok: "Discard",
  },

  // The list forms: their titles and the line under each.
  lists: {
    order_id: {
      title: "Order ID",
      hint: "Tried from the top. With Read after, the ID right after those words.",
    },
    ship_by: {
      title: "Ship by",
      hint: "Tried from the top: the date right after those words, in its format: %d day, %m month, %Y year.",
    },
    packing_list: {
      title: "Packing list",
      hint: "A page headed by one of these, with no courier logo, is the shop's packing list, not a label.",
    },
  },
  readAfter: "Read after",
  // An empty Read after box: the pattern is looked for anywhere on the label.
  anywhere: "Anywhere",
  pattern: "Pattern",
  format: "Format",
  description: "Description",
  addEntry: "+ Add",
  up: "Up",
  down: "Down",
  remove: "Remove",
  notRegex: "Not a regex",
} as const;
