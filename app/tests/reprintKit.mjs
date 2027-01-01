// The Reprint screen's tests' fixtures: a date of two batches, the orders of a group PDF, the screen opened on a
// faked back end and print preview, and the lookups of its list, boxes, page and chips. Used by
// ReprintScreen.test.mjs and ReprintFind.test.mjs.

import assert from "node:assert/strict";
import { fireEvent, render, screen, waitFor } from "@testing-library/svelte";
import { useBackend } from "./backend.mjs";
import { batchView, dayOverview, groupPdf } from "./fixtures.ts";
import { Shell, backend } from "./shellKit.mjs";

export const { default: ReprintScreen } = await import("../src/lib/ReprintScreen.svelte");
export const { texts } = await import("../src/texts.ts");
const { access } = await import("../src/lib/readOnly.svelte.ts");
export const { confirmBox } = await import("../src/lib/confirm.svelte.ts");
export const { default: Overlay } = await import("../src/lib/Overlay.svelte");

export const DAY = "2026-10-07";
export const BYTES = new Uint8Array([37, 80, 68, 70]).buffer;
export const words = texts.reprint;

const pdf = (batch, group, name, problem = null, pages = 35) =>
  groupPdf(group, { name, file: `${batch}-${group} ${name} x34.pdf`, pages, problem });
export const overview = dayOverview(
  [
    batchView(2, { pdfs: [pdf(2, "A", "Sepatu"), pdf(2, "B", "Spion", "gone", 402)] }),
    batchView(1, { pdfs: [pdf(1, "A", "Sepatu", "missing"), pdf(1, "B", "Spion", "deleted")] }),
  ],
  { day: DAY },
);

// Its orders: one a page, but the third, which fills pages 3 and 4 and printed no tracking ID.
const order = (first_page, last_page, order_id, tracking_id, other_order_ids = []) => ({
  order_id,
  other_order_ids,
  tracking_id,
  first_page,
  last_page,
});
const orders = [
  order(1, 1, "580000000000000001", "JY0000001234"),
  order(2, 2, "580000000000000002", "JY0000005678"),
  order(3, 4, "580000000000001234", null),
  order(5, 5, "2610030000EFGH", "JY 0000 0099 99"),
];

// The screen open on the date, a past one with **Read only** off unless `locked`; every command the back end
// was asked, but the ones that only listen.
export { order };
export function opened(extra = {}, today = "2026-10-08", locked = false) {
  access.edited = locked ? null : DAY;
  const calls = useBackend({
    ...backend(),
    day_overview: () => overview,
    print_output: () => ({ kind: "opened" }),
    reprint_orders: () => orders,
    reprint_page: ({ file, page }) => `data:${file} ${page}`,
    reprint_pdf: () => BYTES,
    output_pdf: () => BYTES,
    ...extra,
  });
  const shell = new Shell();
  shell.day = DAY;
  shell.today = today;
  shell.overview = overview;
  shell.navigate("reprint");
  const previews = [];
  shell.outputs.preview = async (bytes) => previews.push(bytes);
  render(ReprintScreen, { props: { shell } });
  return { shell, calls, previews };
}

export const button = (name) => screen.getByRole("button", { name });
// A PDF of the list, by its name; its pages follow it.
export const listed = (name) => button(new RegExp(`^${name}`));
export const box = () => screen.getByLabelText(words.pages);
export const finder = () => screen.getByLabelText(words.find);
export const find = (value) => fireEvent.input(finder(), { target: { value } });
export const number = () => screen.getByLabelText(words.page);
export const picture = () => document.querySelector(".page img")?.getAttribute("src") ?? null;
export const shows = (page, file = "2-A Sepatu x34.pdf") =>
  waitFor(() => assert.deepEqual([number().value, picture()], [`${page}`, `data:${file} ${page}`]));
export const chips = () => screen.queryAllByRole("listitem").map((chip) => chip.textContent.trim());
// The chip of the page shown, marked.
export const marked = () => screen.queryAllByRole("button", { current: true }).filter((one) => one.closest("li")).map((one) => one.textContent);
export const type = (value) => fireEvent.input(box(), { target: { value } });
export const add = async (value) => {
  await type(value);
  await fireEvent.click(button(words.add));
};
// **Print**, off for as long as the PDF picked or printed is made ready.
export const print = async () => {
  await waitFor(() => assert.equal(button(words.print).disabled, false));
  await fireEvent.click(button(words.print));
};
export const reprints = (calls) => calls.filter(({ command }) => command === "reprint_pdf").map(({ args }) => args);
