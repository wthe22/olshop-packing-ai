// @vitest-environment jsdom
// The side panel drawn: today on its own over the days before, which fold by month; the open date's shade
// says whether it is today; and today's count, read although its month is folded.
//
// Run in `app/`: `npm test`.

import { fireEvent, render, screen } from "@testing-library/svelte";
import { test } from "vitest";
import assert from "node:assert/strict";

import { useBackend } from "./backend.mjs";

const { default: Panel } = await import("../src/lib/Panel.svelte");
const { default: DayTitle } = await import("../src/lib/DayTitle.svelte");
const { PanelList } = await import("../src/lib/panelList.svelte.ts");
const { texts } = await import("../src/texts.ts");

const TODAY = "2026-10-07";
const row = (date, orders) => ({ date, today: date === TODAY, orders, damaged: false, folder: null, archived: false });
const dates = [row(TODAY, 729), row("2026-10-06", 530), row("2026-10-05", 412), row("2026-09-30", null)];

const drawn = (day, listed = dates) => {
  const opened = [];
  const list = new PanelList(() => [TODAY, day], assert.fail);
  render(Panel, {
    panel: { dates: listed },
    day,
    today: TODAY,
    folds: list.folds,
    onToggleMonth: (month) => list.folds.toggle(month),
    onOpenDate: (date) => opened.push(date),
    onOpenFolder: assert.fail,
    onOpenArchive: assert.fail,
  });
  return opened;
};
const rows = () => [...document.querySelectorAll("li.date")].map((one) => one.textContent.replace(/\s+/g, " ").trim());
const shaded = () => [...document.querySelectorAll("li.date.open")].map((one) => one.classList.contains("now"));

test("today is over the days before, and stays when its month is folded", async () => {
  const opened = drawn("2026-10-06");
  assert.deepEqual(rows(), ["Wed, 7 Oct today 729", "Tue, 6 Oct 530", "Mon, 5 Oct 412"]);
  const heads = screen.getAllByRole("heading").map((head) => head.textContent);
  assert.deepEqual(heads, [texts.panel.dates, texts.panel.past]);
  assert.deepEqual(shaded(), [false], "a past day, in grey");
  await fireEvent.click(screen.getByRole("button", { name: /October 2026/ }));
  assert.deepEqual(rows(), ["Wed, 7 Oct today 729"]);
  await fireEvent.click(screen.getByRole("button", { name: /^Wed, 7 Oct/ }));
  assert.deepEqual(opened, [TODAY]);
});

test("today open is shaded as today; with no day before there is no second head", () => {
  drawn(TODAY, dates.slice(0, 1));
  assert.deepEqual([rows(), shaded()], [["Wed, 7 Oct today 729"], [true]]);
  assert.equal(screen.queryByText(texts.panel.past), null);
});

test("today's month is read folded too", async () => {
  const calls = useBackend({ panel_dates: () => ({ dates }) });
  const list = new PanelList(() => [TODAY, "2026-09-30"], assert.fail);
  await list.refresh();
  await list.toggle({ key: "2026-10", startsOpen: true });
  await list.refresh();
  const read = calls.filter(({ command }) => command === "panel_dates").map(({ args }) => args.months);
  assert.deepEqual(read, [
    ["2026-10", "2026-09"],
    ["2026-10", "2026-09"],
  ]);
});

test("a title says how far its date is from today, as a warning while a batch is made", () => {
  const chip = (props) => {
    const { container, unmount } = render(DayTitle, props);
    const span = container.querySelector("span");
    const found = [span.textContent, span.classList.contains("warning"), container.querySelector("svg") !== null];
    unmount();
    return found;
  };
  const past = "2026-10-05";
  assert.deepEqual(chip({ day: past, today: TODAY }), ["2 days ago", false, false]);
  assert.deepEqual(chip({ day: past, today: TODAY, inBatch: true }), ["2 days ago", true, true]);
  assert.deepEqual(chip({ day: TODAY, today: TODAY, inBatch: true }), ["today", false, false]);
});
