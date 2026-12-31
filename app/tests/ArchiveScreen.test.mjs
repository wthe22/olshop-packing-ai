// @vitest-environment jsdom
// The Cleanup page drawn: what its foot says, and why its two buttons are greyed.
//
// Run in `app/`: `npm test`.

import { test } from "vitest";
import assert from "node:assert/strict";
import { fireEvent, render, screen, waitFor } from "@testing-library/svelte";

import { useBackend } from "./backend.mjs";

const { default: ArchiveScreen } = await import("../src/lib/ArchiveScreen.svelte");
const { texts } = await import("../src/texts.ts");

const words = texts.archive;

const row = (date, outputs) => ({
  date,
  today: false,
  orders: 12,
  size_bytes: 80,
  archived: false,
  outputs_removed: outputs === null,
  input_pdfs: 2,
  output_pdfs: outputs?.pdfs ?? 0,
  input_bytes: 20,
  output_bytes: outputs?.bytes ?? 0,
  data_bytes: 4,
  other_bytes: 6,
  archive: { pdfs: 2 + (outputs?.pdfs ?? 0), bytes: 70 },
  outputs,
});

test("a greyed button of the foot says why, and none says anything once it can be pressed", async () => {
  useBackend({
    archive_page: () => ({
      total_bytes: 160,
      dates: [row("2026-11-26", { pdfs: 3, bytes: 50 }), row("2026-11-25", null)],
    }),
  });
  render(ArchiveScreen, { archiving: {}, today: "2026-11-27" });
  const button = (name) => screen.getByRole("button", { name });
  const reasons = () => [button(words.deleteOutputs).title, button(words.deleteAll).title];
  const tick = (date) => fireEvent.click(screen.getByRole("checkbox", { name: words.tickDate(date) }));

  await waitFor(() => assert.ok(screen.getByRole("checkbox", { name: words.tickDate("2026-11-25") })));
  assert.deepEqual(reasons(), [words.noneSelected, words.noneSelected]);
  await tick("2026-11-25");
  assert.deepEqual(reasons(), [words.noOutputs, ""]);
  await tick("2026-11-26");
  assert.deepEqual(reasons(), ["", ""]);
  assert.equal(button(words.deleteOutputs).disabled, false);
});

test("the foot names the selected dates, or the first and the last with how many are between them", () => {
  assert.deepEqual(
    [
      words.foot(1, { range: "26 Nov 2026", between: null }, "58 MB"),
      words.foot(40, { range: "2 Sep – 26 Nov 2026", between: 58 }, "2.1 GB"),
    ],
    [
      "1 date selected · 26 Nov 2026 · 58 MB of PDFs",
      "2 Sep – 26 Nov 2026: 40 of 58 dates selected · 2.1 GB of PDFs",
    ],
  );
});
