// *Open* in the app's viewer, against the faked back end: an output is made ready (written again
// when it is not there), an input PDF of New batch is read from its path; their bytes become the
// address the viewer's frame loads at a page, and the viewer's own *Open* sends the same file to the
// PC's PDF viewer. A first page's width is read from the bytes, packed or not.
//
// Run in `app/`: `npm test`.

import { test } from "vitest";
import assert from "node:assert/strict";
import { deflateSync } from "node:zlib";

import { useBackend } from "./backend.mjs";
import { Shell, backend } from "./shellKit.mjs";
import { texts } from "../src/texts.ts";

const { PdfView, pageWidth } = await import("../src/lib/pdfView.svelte.ts");
const { viewInput } = await import("../src/lib/inputView.ts");

const BYTES = new Uint8Array([37, 80, 68, 70]).buffer;
const NOT_KEPT = ["page 3 of labels_1.pdf is in no output PDF."];

function viewing() {
  const calls = useBackend({
    ...backend(),
    print_output: (args) =>
      args.file === "1 summary.pdf"
        ? { kind: "written_again", after_save: [] }
        : args.file === "1-B Spion x2.pdf"
          ? { kind: "not_kept", errors: NOT_KEPT }
          : { kind: "opened" },
    output_pdf: () => BYTES,
    open_output: () => ({ kind: "opened" }),
    input_pdf: () => BYTES,
    open_input: () => null,
  });
  const shell = new Shell();
  shell.day = "2026-10-07";
  const recounts = () => calls.filter((call) => call.command === "day_overview").length;
  return { calls, shell, recounts };
}

const pdf = (text) => new TextEncoder().encode(`%PDF-1.7\n${text}\n%%EOF`).buffer;

test("the first page's width comes from its MediaBox, turned by its Rotate; A4 when none is read", async () => {
  for (const [text, width] of [
    ["<</Type/Page/MediaBox[ 0 0 297.12 419.03998]>>", 297.12],
    ["<< /Type /Page /MediaBox [0 0 595.27557 841.88983] >>", 595.27557],
    ["<</Type/Page/MediaBox[ 0 0 298 420]/Rotate 90>>", 420],
    ["<</Type/Page/MediaBox[ 10 20 308 440]/Rotate 180>>", 298],
    ["<</Type/ObjStm/N 3>> stream", 595],
    ["<</Type/Page/MediaBox[ 0 0 0 0]>>", 595],
  ]) {
    assert.equal(await pageWidth(pdf(text)), width, text);
  }
});

// An input PDF as label printers write it: its page dictionaries packed into a deflated object stream.
function packed(dictionaries, eol = "\r\n") {
  const data = deflateSync(Buffer.from(dictionaries, "latin1"));
  const head = Buffer.from(`%PDF-1.5\n4 0 obj\n<</Type/ObjStm/N 2/First 9/Filter/FlateDecode/Length ${data.length}>>stream\n`, "latin1");
  const tail = Buffer.from(`${eol}endstream\nendobj\n%%EOF`, "latin1");
  const bytes = Buffer.concat([head, data, tail]);
  return bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.length);
}

test("a page packed in an object stream gives its width too, whatever the line end before endstream", async () => {
  const label = "1 0 2 40 <</Type/Pages/Count 1>> <</Type/Page/MediaBox[0 0 297.12 419.04]/Parent 1 0 R>>";
  assert.equal(await pageWidth(packed(label)), 297.12);
  assert.equal(await pageWidth(packed(label, "\n")), 297.12);
  assert.equal(await pageWidth(packed("<</Type/Page/MediaBox[0 0 298 420]/Rotate 270>>")), 420);
  assert.equal(await pageWidth(packed("<</Type/Pages/Count 1>>")), 595, "no box in it: A4");
});

test("the viewer's address opens at the page asked, and is let go when it closes", async () => {
  const view = new PdfView();
  const opened = [];
  await view.show("2026-10-07 · 1-A Sepatu x2.pdf", BYTES, 3, () => opened.push("1-A"));
  const first = view.shown.src;
  assert.match(first, /^blob:.*#page=3$/);
  assert.deepEqual([view.shown.title, view.shown.pageWidth], ["2026-10-07 · 1-A Sepatu x2.pdf", 595]);
  view.shown.openOutside();
  assert.deepEqual(opened, ["1-A"]);
  const address = first.replace(/#page=3$/, "");
  assert.equal(await (await fetch(address)).text(), "%PDF");

  await view.show("1-B Spion x1.pdf", pdf("<</Type/Page/MediaBox[ 0 0 298 420]>>"), 1, () => {});
  assert.equal(view.shown.pageWidth, 298);
  await assert.rejects(fetch(address), "the address of the file shown before is let go");
  assert.match(view.shown.src, /#page=1$/);

  view.close();
  assert.equal(view.shown, null);
});

test("*Open* shows an output in the viewer at its first page, or at the page Search asks", async () => {
  const { shell, calls, recounts } = viewing();
  await shell.outputs.view("2026-10-07", "1-A Sepatu x2.pdf");
  assert.match(shell.viewer.shown.src, /#page=1$/);
  await shell.outputs.view("2026-10-05", "2-B Spion x9.pdf", 7);
  assert.equal(shell.viewer.shown.title, texts.day.viewerTitle("2026-10-05", "2-B Spion x9.pdf"));
  assert.match(shell.viewer.shown.src, /#page=7$/);
  assert.deepEqual(
    calls.filter((call) => call.command === "output_pdf").map((call) => call.args),
    [
      { day: "2026-10-07", file: "1-A Sepatu x2.pdf" },
      { day: "2026-10-05", file: "2-B Spion x9.pdf" },
    ],
  );
  assert.equal(recounts(), 0, "nothing was written");
  assert.equal(calls.some((call) => call.command === "open_output"), false, "the PC's viewer is not asked");
  shell.viewer.close();
});

test("an output written again recounts its date; one not kept shows the findings and no viewer", async () => {
  const { shell, recounts } = viewing();
  await shell.outputs.view("2026-10-07", "1 summary.pdf");
  assert.equal(recounts(), 1);
  assert.notEqual(shell.viewer.shown, null);
  shell.viewer.close();

  await shell.outputs.view("2026-10-07", "1-B Spion x2.pdf");
  assert.equal(shell.viewer.shown, null);
  assert.equal(shell.error, texts.day.restoreFailed("1-B Spion x2.pdf", NOT_KEPT));
});

test("the viewer's *Open* sends the file it shows to the PC's PDF viewer and keeps it shown", async () => {
  const { shell, calls } = viewing();
  await shell.outputs.view("2026-10-05", "2-B Spion x9.pdf", 4);
  await shell.viewer.shown.openOutside();
  assert.deepEqual(calls.at(-1), { command: "open_output", args: { day: "2026-10-05", file: "2-B Spion x9.pdf" } });
  assert.notEqual(shell.viewer.shown, null);
  shell.viewer.close();
});

test("New batch's *Open* shows an input PDF under its name; the viewer's *Open* opens that file", async () => {
  const { shell, calls } = viewing();
  const input = { path: "C:/labels/2026-10-07 idx.pdf", name: "2026-10-07 idx.pdf" };
  await viewInput(shell, input, 5);
  assert.deepEqual(calls.at(-1), { command: "input_pdf", args: { path: input.path } });
  assert.equal(shell.viewer.shown.title, "2026-10-07 idx.pdf");
  assert.match(shell.viewer.shown.src, /#page=5$/);

  await shell.viewer.shown.openOutside();
  assert.deepEqual(calls.at(-1), { command: "open_input", args: { path: input.path } });
  assert.equal(shell.error, null);
  shell.viewer.close();
});

test("an input PDF gone from disk is the shell's error line, naming it; nothing is shown", async () => {
  const gone = "Cannot open C:/labels/a.pdf: it is not there any more.";
  const refuse = () => {
    throw gone;
  };
  const input = { path: "C:/labels/a.pdf", name: "a.pdf" };
  useBackend({ ...backend(), input_pdf: refuse });
  const shell = new Shell();
  await viewInput(shell, input, 1);
  assert.equal(shell.viewer.shown, null);
  assert.equal(shell.error, gone);

  shell.error = null;
  useBackend({ ...backend(), input_pdf: () => BYTES, open_input: refuse });
  await viewInput(shell, input, 1);
  await shell.viewer.shown.openOutside();
  assert.equal(shell.error, gone, "gone after it was shown: the viewer stays, the line names it");
  assert.notEqual(shell.viewer.shown, null);
  shell.viewer.close();
});
