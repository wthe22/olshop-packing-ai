// *Open* in the app's viewer, against the faked back end: the output is made ready (written again
// when it is not there), its bytes become the address the viewer's frame loads at a page, and the
// viewer's own *Open* sends the same file to the PC's PDF viewer. Search's *Open* shows an order's
// stored input, never written again.
//
// Run in `app/`: `npm test`.

import { test } from "vitest";
import assert from "node:assert/strict";

import { useBackend } from "./backend.mjs";
import { Shell, backend } from "./shellKit.mjs";
import { texts } from "../src/texts.ts";

const { PdfView, pageWidth } = await import("../src/lib/pdfView.svelte.ts");

const BYTES = new Uint8Array([37, 80, 68, 70]).buffer;
const NOT_KEPT = ["page 3 of labels_1.pdf is in no output."];

function viewing() {
  const calls = useBackend({
    ...backend(),
    print_output: (args) =>
      args.file === "1 summary.pdf"
        ? { kind: "written_again" }
        : args.file === "1-B Spion x2.pdf"
          ? { kind: "not_kept", errors: NOT_KEPT }
          : { kind: "opened" },
    output_pdf: () => BYTES,
    open_output: () => ({ kind: "opened" }),
  });
  const shell = new Shell();
  shell.day = "2026-10-07";
  const recounts = () => calls.filter((call) => call.command === "day_overview").length;
  return { calls, shell, recounts };
}

const pdf = (text) => new TextEncoder().encode(`%PDF-1.7\n${text}\n%%EOF`).buffer;

test("the first page's width comes from its MediaBox, turned by its Rotate; A4 when none is read", () => {
  for (const [text, width] of [
    ["<</Type/Page/MediaBox[ 0 0 297.12 419.03998]>>", 297.12],
    ["<< /Type /Page /MediaBox [0 0 595.27557 841.88983] >>", 595.27557],
    ["<</Type/Page/MediaBox[ 0 0 298 420]/Rotate 90>>", 420],
    ["<</Type/Page/MediaBox[ 10 20 308 440]/Rotate 180>>", 298],
    ["<</Type/ObjStm/N 3>> stream", 595],
    ["<</Type/Page/MediaBox[ 0 0 0 0]>>", 595],
  ]) {
    assert.equal(pageWidth(pdf(text)), width, text);
  }
});

test("the viewer's address opens at the page asked, and is let go when it closes", async () => {
  const view = new PdfView();
  view.show("2026-10-07", "1-A Sepatu x2.pdf", BYTES, 3);
  const first = view.shown.src;
  assert.match(first, /^blob:.*#page=3$/);
  assert.deepEqual(
    [view.shown.day, view.shown.file, view.shown.name, view.shown.pageWidth],
    ["2026-10-07", "1-A Sepatu x2.pdf", "1-A Sepatu x2.pdf", 595],
    "an output is titled with its own name",
  );
  const address = first.replace(/#page=3$/, "");
  assert.equal(await (await fetch(address)).text(), "%PDF");

  view.show("2026-10-07", "1-B Spion x1.pdf", pdf("<</Type/Page/MediaBox[ 0 0 298 420]>>"), 1);
  assert.equal(view.shown.pageWidth, 298);
  await assert.rejects(fetch(address), "the address of the file shown before is let go");
  assert.match(view.shown.src, /#page=1$/);

  view.close();
  assert.equal(view.shown, null);
});

test("*Open* shows an output in the viewer at its first page, or at the page Search asks", async () => {
  const { shell, calls, recounts } = viewing();
  await shell.outputs.view("2026-10-07", "1-A Sepatu x2.pdf");
  assert.match(shell.outputs.viewer.shown.src, /#page=1$/);
  await shell.outputs.view("2026-10-05", "2-B Spion x9.pdf", 7);
  assert.equal(shell.outputs.viewer.shown.day, "2026-10-05");
  assert.match(shell.outputs.viewer.shown.src, /#page=7$/);
  assert.deepEqual(
    calls.filter((call) => call.command === "output_pdf").map((call) => call.args),
    [
      { day: "2026-10-07", file: "1-A Sepatu x2.pdf" },
      { day: "2026-10-05", file: "2-B Spion x9.pdf" },
    ],
  );
  assert.equal(recounts(), 0, "nothing was written");
  assert.equal(calls.some((call) => call.command === "open_output"), false, "the PC's viewer is not asked");
  shell.outputs.viewer.close();
});

test("Search's *Open* shows an order's stored input at its page, titled with the name it was read under", async () => {
  const { shell, calls, recounts } = viewing();
  await shell.outputs.viewInput("2026-10-05", "2 Input 01 3f1c0a9be2d4.pdf", "labels_1.pdf", 12);
  const shown = shell.outputs.viewer.shown;
  assert.deepEqual([shown.day, shown.file, shown.name], ["2026-10-05", "2 Input 01 3f1c0a9be2d4.pdf", "labels_1.pdf"]);
  assert.match(shown.src, /#page=12$/);
  assert.deepEqual(
    calls.map((call) => call.command),
    ["output_pdf"],
    "an input is read as it is: never made ready or written again",
  );
  assert.equal(recounts(), 0);

  await shell.outputs.openShown();
  assert.deepEqual(calls.at(-1), { command: "open_output", args: { day: "2026-10-05", file: "2 Input 01 3f1c0a9be2d4.pdf" } });
  shell.outputs.viewer.close();
});

test("an input that cannot be read shows why, and no viewer", async () => {
  const { shell } = viewing();
  useBackend({
    ...backend(),
    output_pdf: () => {
      throw "2 Input 01 3f1c0a9be2d4.pdf could not be read: not found";
    },
  });
  await shell.outputs.viewInput("2026-10-05", "2 Input 01 3f1c0a9be2d4.pdf", "labels_1.pdf", 1);
  assert.equal(shell.outputs.viewer.shown, null);
  assert.equal(shell.error, "2 Input 01 3f1c0a9be2d4.pdf could not be read: not found");
});

test("an output written again recounts its date; one not kept shows the findings and no viewer", async () => {
  const { shell, recounts } = viewing();
  await shell.outputs.view("2026-10-07", "1 summary.pdf");
  assert.equal(recounts(), 1);
  assert.notEqual(shell.outputs.viewer.shown, null);
  shell.outputs.viewer.close();

  await shell.outputs.view("2026-10-07", "1-B Spion x2.pdf");
  assert.equal(shell.outputs.viewer.shown, null);
  assert.equal(shell.error, texts.day.restoreFailed("1-B Spion x2.pdf", NOT_KEPT));
});

test("the viewer's *Open* sends the file it shows to the PC's PDF viewer and keeps it shown", async () => {
  const { shell, calls } = viewing();
  await shell.outputs.openShown();
  assert.equal(calls.some((call) => call.command === "open_output"), false, "nothing shown, nothing opened");

  await shell.outputs.view("2026-10-05", "2-B Spion x9.pdf", 4);
  await shell.outputs.openShown();
  assert.deepEqual(calls.at(-1), { command: "open_output", args: { day: "2026-10-05", file: "2-B Spion x9.pdf" } });
  assert.notEqual(shell.outputs.viewer.shown, null);
  shell.outputs.viewer.close();
});
