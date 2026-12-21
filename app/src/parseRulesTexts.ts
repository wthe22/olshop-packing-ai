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
  trackingHead: "Tracking ID",
  keywordsHead: "Keywords",
  logosHead: "Logos",
  // Beside a courier no label profile names.
  noProfile: "No label profile",
  // The label profiles' table with no courier written.
  // With no courier yet: the line, then the tab named as a link to it.
  noCouriers: "No couriers yet. A label profile names one: add it on",
  noCouriersLink: "Couriers",
  // The plus on a courier's row and in the list beside a form: its name, and its tooltip.
  add: "Add",
  addProfile: "Add a label profile",
  // Over Couriers and Label profiles: the tables to read and copy from, or their forms.
  mode: "View or edit",
  view: "View",
  edit: "Edit",
  // Beside the name of a profile that is switched off.
  disabled: "Disabled",
  newProfile: "New profile",
  // Over a label profile's form: "SPX · Hemat", or "SPX · New profile".
  profileTitle: (courier: string, name: string) => `${courier} · ${name}`,
  notCouriers: (n: number) => `Not couriers: ${count(n, "image", "images")}`,
  notCouriersHint: "The buying channels' strips, never asked about.",
  // The line under the profiles in the list beside a form, and its form's title.
  notCouriersItem: "Not couriers",
  orderId: "Order ID",
  shipBy: "Ship by",
  packingList: "Packing list",
  itemNames: "Item names",
  // Over the boxes, and in their place when there is none.
  separators: "Separators",
  noSeparators: "None: names are shown whole.",
  // The foot band of every form; Reset puts the boxes back as the file has them.
  unsaved: "Unsaved changes",
  reset: "Reset",
  // **Save** while grey: its tooltip, with nothing changed, or with a box not right.
  nothingChanged: "Nothing changed yet",
  notReady: "Some boxes are not right yet",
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
    item_names: {
      title: "Separator",
      hint: 'A name is cut at the first separator in it: Spion Beat | Kaca Spion is shown as Spion Beat. The spaces count, so " / " leaves 1/2 whole.',
    },
    not_courier: {
      title: "Not couriers",
      hint: "Images on labels that name no courier, never asked about. Move to gives one to a courier now; × forgets one, and the next read asks about it again.",
    },
  },
  readAfter: "Read after",
  // Beside a logo: given to another courier at once.
  moveTo: "Move to",
  moveTitle: "Give this logo to another courier now",
  // The box under patterns: an ID from a label tried on them, never saved, and the line beside it.
  example: "Example ID",
  exampleHint: "Paste an ID from a label to see which pattern fits it.",
  // How many patterns the example fits, each marked in its row.
  exampleFits: (n: number) =>
    n === 0 ? "No pattern fits it." : n === 1 ? "Fits the marked pattern." : `Fits the ${n} marked patterns.`,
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
  // A logo's column head, and what its box says while it holds no hash.
  hash: "Hash",
  notHash: "Not a hash: 16 characters, 0 to 9 and a to f",
} as const;
