// The Parse rules page's texts, part of `texts` (`texts.parseRules`): every part of `parser.toml`
// as rows, and the list forms. The courier and label profile forms' own texts are `texts.couriers`
// and `texts.profiles`.

import { count } from "./count";

export const parseRulesTexts = {
  title: "Parse rules",
  // The tabs, then the line under them, but for the couriers, and the card of each.
  couriers: "Couriers",
  courierHead: "Courier",
  profilesHead: "Label profiles",
  // A courier no label profile names.
  none: "None",
  // Drawn after a plus icon.
  newCourier: "New courier",
  profiles: "Label profiles",
  profilesHint: "One for each label layout of a courier.",
  profileHead: "Label profile",
  trackingHead: "Tracking ID",
  keywordsHead: "Keywords",
  logosHead: "Logos",
  // Beside a courier no label profile names.
  noProfile: "No label profile",
  // The label profiles' table with no courier written.
  // With no courier yet: the line, then the tab named as a link to it.
  noCouriers: "No couriers yet. Add one on",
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
  notCouriersHint: "Images on labels that are not courier logos.",
  // The line under the profiles in the list beside a form, and its form's title.
  notCouriersItem: "Not couriers",
  orderId: "Order ID",
  shipBy: "Ship by",
  packingList: "Packing list",
  // The foot band of every form; Reset puts the boxes back as the file has them.
  unsaved: "Unsaved changes",
  reset: "Reset",
  // **Save** while grey: its tooltip, with nothing changed, or with a box empty or wrong.
  nothingChanged: "Nothing changed yet",
  notReady: "Fill in or fix the boxes first",

  // The list forms: their titles and the line under each.
  lists: {
    order_id: {
      title: "Order ID",
      hint: "The patterns are tried from the top. If Text before is filled in, the ID is read right after that text.",
    },
    ship_by: {
      title: "Ship by",
      hint: "The rows are tried from the top. The date is read right after the text in Text before. In Format, %d is the day, %m the month, %Y the year.",
    },
    packing_list: {
      title: "Packing list",
      hint: "A page with one of these headings and no courier logo is the shop's packing list, not a label.",
    },
    not_courier: {
      title: "Not couriers",
      hint: "Images on labels that are not courier logos. If you remove one, the app will ask about it again.",
    },
  },
  textBefore: "Text before",
  // Beside a logo: given to another profile, or to the images that are not couriers, at once; its tooltip,
  // and while the hash is empty or not one.
  moveTo: "Move to",
  moveTitle: "The move is saved at once",
  moveOff: "Fill in a valid hash first",
  // The box under patterns: an ID from a label tried on them, never saved, and the line beside it.
  example: "Example ID",
  exampleHint: "Paste an ID from a label to see which pattern matches it.",
  // How many patterns match the example, each marked in its row.
  exampleFits: (n: number) =>
    n === 0 ? "No pattern matches it." : n === 1 ? "Matches the marked pattern." : `Matches the ${n} marked patterns.`,
  // An empty Text before box: the pattern is looked for anywhere on the label.
  anywhere: "Anywhere",
  pattern: "Pattern",
  format: "Format",
  description: "Description",
  addEntry: "+ Add",
  up: "Move up",
  down: "Move down",
  remove: "Remove",
  notRegex: "Not a valid regex",
  // A logo's column head, and what its box says while it holds no hash.
  hash: "Hash",
  notHash: "Not a hash: 16 characters, 0 to 9 and a to f",
} as const;
