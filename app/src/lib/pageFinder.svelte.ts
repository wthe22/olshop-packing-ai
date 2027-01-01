// Finding a page of a group PDF by its label (ui/reprint.md): the owner holds a label, or the one printed
// before or after the page sought, and knows its Order ID or tracking ID, not its page. One page is shown at
// a time, drawn whole, with the IDs saved for it.

import * as dayData from "./api/day";
import { texts } from "../texts";

const words = texts.reprint;

// An ID as it is compared: spaces and upper or lower case do not count.
const plain = (id: string) => id.replace(/\s/g, "").toLowerCase();

export class PageFinder {
  // What the owner types: an ID, or a part of one.
  typed = $state("");
  page = $state(1);
  // What is typed as the number of the page to show; null while the box has the page shown.
  number = $state<string | null>(null);
  // It is no page of the PDF: the page shown is not the one meant.
  astray = $state(false);
  // The page drawn; null until it comes, so a picture never stands under another page's number.
  picture = $state<string | null>(null);
  // It could not be drawn.
  failed = $state(false);

  private orders = $state.raw<dayData.PagesOf[]>([]);
  private pdf: { day: string; file: string } | null = null;
  private drawing = false;

  // The order the page shown is of.
  order = $derived.by(() => {
    const { orders, page } = this;
    return orders.find((one) => one.first_page <= page && page <= one.last_page) ?? null;
  });
  // The first page of each order found.
  private found = $derived.by(() => {
    const wanted = plain(this.typed);
    if (wanted === "") return [];
    const has = (id: string | null) => id !== null && plain(id).includes(wanted);
    const ids = (one: dayData.PagesOf) => [one.order_id, ...one.other_order_ids, one.tracking_id];
    return this.orders.filter((one) => ids(one).some(has)).map((one) => one.first_page);
  });
  // Where the page shown is among them.
  private at = $derived.by(() => (this.order ? this.found.indexOf(this.order.first_page) : -1));
  missed = $derived.by(() => plain(this.typed) !== "" && this.orders.length > 0 && this.found.length === 0);
  // *1 of 3*, when the page shown is one of those found.
  nth = $derived.by(() => (this.at < 0 ? "" : words.nth(this.at + 1, this.found.length)));

  // No PDF, while the one picked is made ready.
  clear = () => {
    this.pdf = null;
    this.orders = [];
    this.typed = "";
    this.number = null;
    this.astray = false;
    this.page = 1;
    this.picture = null;
    this.failed = false;
  };

  // Start on group PDF `file` of `day`, at its first page.
  open = async (day: string, file: string) => {
    this.pdf = { day, file };
    this.show(1);
    const orders = await dayData.reprintOrders(day, file);
    if (this.pdf?.file !== file) return;
    this.orders = orders;
    // What was typed while they were read.
    this.find();
  };

  // Something was typed: the first page found is shown, unless the page shown is one of them.
  find = () => {
    if (this.at < 0 && this.found.length > 0) this.show(this.found[0]);
  };

  // Enter, or a press on *1 of 3*: the next page found, the first one after the last.
  next = () => {
    if (this.found.length > 0) this.show(this.found.find((page) => page > this.page) ?? this.found[0]);
  };

  // Show `page`; an ID that is not in the PDF leaves the box, as it says nothing of another page.
  show = (page: number) => {
    if (this.missed) this.typed = "";
    this.number = null;
    this.astray = false;
    this.page = page;
    void this.draw();
  };

  // A page number typed, in a PDF of `pages` pages: the page is shown at once, as with an ID.
  goTo = (typed: string, pages: number) => {
    const number = typed.trim();
    const known = /^\d+$/.test(number) && Number(number) >= 1 && Number(number) <= pages;
    if (known) this.show(Number(number));
    this.number = typed;
    this.astray = !known && number !== "";
  };

  // The box is left: the page shown stands there again, unless what was typed is none.
  settle = () => {
    if (!this.astray) this.number = null;
  };

  // Draw the page shown. Pages asked for while one is drawn are passed over, but for the last.
  private draw = async () => {
    this.picture = null;
    this.failed = false;
    if (this.drawing) return;
    this.drawing = true;
    let drawn: { file?: string; page: number; picture: string | null } | null = null;
    while (this.pdf && (drawn?.file !== this.pdf.file || drawn.page !== this.page)) {
      const { page, pdf } = this;
      const picture = await dayData.reprintPage(pdf.day, pdf.file, page).catch(() => null);
      drawn = { file: pdf.file, page, picture };
    }
    this.drawing = false;
    this.picture = this.pdf && drawn ? drawn.picture : null;
    this.failed = this.picture === null;
  };
}
