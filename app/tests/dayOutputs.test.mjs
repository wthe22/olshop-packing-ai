// **Print** and the *Sent* mark on the Day screen's outputs, against the faked back end: the output
// is made ready, its bytes go to the preview (a fake here, as there is no window) and a group PDF
// is then marked *Sent*; its ✕ takes the mark back.
//
// Run in `app/`: `npm test`.

import { test } from "vitest";
import assert from "node:assert/strict";

import { useBackend } from "./backend.mjs";
import { batchView, dayOverview, groupPdf } from "./fixtures.ts";
import { Shell, backend } from "./shellKit.mjs";
import { texts } from "../src/texts.ts";
import { access } from "../src/lib/readOnly.svelte.ts";

const BYTES = new Uint8Array([37, 80, 68, 70]).buffer;
const NOT_KEPT = ["page 3 of labels_1.pdf is in no output PDF."];

function printing(fail = "") {
  const calls = useBackend({
    ...backend(),
    print_output: (args) =>
      args.file === "1-B Spion x2.pdf" ? { kind: "not_kept", errors: NOT_KEPT } : { kind: "opened" },
    output_pdf: () => BYTES,
    set_sent: () => {
      if (fail === "set_sent") throw "the batch is gone";
      return [];
    },
  });
  const shell = new Shell();
  shell.day = "2026-10-07";
  const previews = [];
  shell.outputs.preview = async (bytes) => {
    if (fail === "preview") throw new Error("no printer");
    previews.push(bytes);
  };
  const sent = () => calls.filter((call) => call.command === "set_sent").map((call) => call.args);
  const recounts = () => calls.filter((call) => call.command === "day_overview").length;
  return { calls, shell, previews, sent, recounts };
}

test("**Print** shows a group PDF's preview, then marks it Sent and recounts the day", async () => {
  const { shell, previews, sent, recounts } = printing();
  await shell.outputs.print("2026-10-07", "1-A Sepatu x2.pdf", { batch: 1, group: "A" });
  assert.deepEqual(previews, [BYTES]);
  assert.deepEqual(sent(), [{ day: "2026-10-07", batch: 1, group: "A", sent: true }]);
  assert.equal(recounts(), 1, "the Sent time comes from day.toml");
  assert.equal(shell.error, null);
});

test("a print of another date than the one shown recounts nothing", async () => {
  const { shell, previews, sent, recounts } = printing();
  await shell.outputs.print("2026-10-06", "1-A Sepatu x2.pdf", { batch: 1, group: "A" });
  assert.equal(previews.length, 1);
  assert.deepEqual(sent(), [{ day: "2026-10-06", batch: 1, group: "A", sent: true }]);
  assert.equal(recounts(), 0, "another date's Day screen is not shown");
});

test("an output not kept is told and not printed; a failed preview marks nothing", async () => {
  const kept = printing();
  await kept.shell.outputs.print("2026-10-07", "1-B Spion x2.pdf", { batch: 1, group: "B" });
  assert.equal(kept.shell.error, texts.day.restoreFailed("1-B Spion x2.pdf", NOT_KEPT));
  assert.deepEqual([kept.previews, kept.sent()], [[], []]);

  const failed = printing("preview");
  await failed.shell.outputs.print("2026-10-07", "1-A Sepatu x2.pdf", { batch: 1, group: "A" });
  assert.equal(failed.shell.error, "Error: no printer");
  assert.deepEqual(failed.sent(), []);
});

test("the Sent mark's ✕ takes it back in place; a failed write is shown and keeps it", async () => {
  const row = (batch) => batchView(batch, { pdfs: [groupPdf("A", { sent: "09:14" }), groupPdf("B", { sent: "09:15" })] });
  const shown = dayOverview([row(2), row(1)], { day: "2026-10-07" });
  const times = (shell) => shell.overview.batches.map(({ pdfs }) => pdfs.map((pdf) => pdf.sent));
  const unsend = async ({ shell }) => {
    shell.overview = shown;
    await shell.outputs.unsend(shown.batches[1], shown.batches[1].pdfs[0]);
  };
  const taken = printing();
  await unsend(taken);
  assert.deepEqual(times(taken.shell), [["09:14", "09:15"], [null, "09:15"]], "no other PDF's, nor another batch's");
  assert.deepEqual(taken.sent(), [{ day: "2026-10-07", batch: 1, group: "A", sent: false }]);

  const failing = printing("set_sent");
  await unsend(failing);
  assert.equal(failing.shell.overview, shown);
  assert.equal(failing.shell.error, "the batch is gone");
});

test("a print on a past date that is read only marks nothing Sent; with the switch off it does", async () => {
  const { shell, previews, sent } = printing();
  shell.today = "2026-10-08";
  await shell.outputs.print("2026-10-07", "1-A Sepatu x2.pdf", { batch: 1, group: "A" });
  assert.deepEqual([previews.length, sent()], [1, []]);

  access.edited = "2026-10-07";
  await shell.outputs.print("2026-10-07", "1-A Sepatu x2.pdf", { batch: 1, group: "A" });
  assert.deepEqual(sent(), [{ day: "2026-10-07", batch: 1, group: "A", sent: true }]);
  access.edited = null;
});
