// @vitest-environment jsdom
// The app's PDF viewer drawn and pressed: its title (a stored input's under the name it was read
// under), its frame at the page asked, its width from the page's with a least one, **Open with default
// app** and its close; over another overlay (Search), Escape closes only the viewer. No back end is
// called: the viewer's button is handed to a stand-in for the outputs.
//
// Run in `app/`: `npm test`.

import { test } from "vitest";
import assert from "node:assert/strict";
import { createRawSnippet } from "svelte";
import { fireEvent, render, screen } from "@testing-library/svelte";

const { default: PdfViewer } = await import("../src/lib/PdfViewer.svelte");
const { default: Overlay } = await import("../src/lib/Overlay.svelte");
const { PdfView } = await import("../src/lib/pdfView.svelte.ts");
const { texts } = await import("../src/texts.ts");

function outputs() {
  const opened = [];
  const viewer = new PdfView();
  return { viewer, opened, openShown: () => opened.push(viewer.shown.file) };
}

// A label page, A6: 298 points wide.
const shown = {
  day: "2026-10-07",
  file: "1-A Sepatu x2.pdf",
  name: "1-A Sepatu x2.pdf",
  src: "blob:app/1#page=5",
  pageWidth: 298,
};

test("nothing is drawn until an output is shown", () => {
  const { container } = render(PdfViewer, { outputs: outputs() });
  assert.equal(container.querySelector("iframe"), null);
});

test("the viewer shows its date and file, the frame at the page, Open with default app and the close", async () => {
  const fake = outputs();
  fake.viewer.shown = shown;
  const { container } = render(PdfViewer, { outputs: fake });
  const dialog = screen.getByRole("dialog", { name: texts.day.viewerTitle(shown.day, shown.file) });
  assert.equal(container.querySelector("iframe").getAttribute("src"), "blob:app/1#page=5");
  assert.equal(dialog.style.getPropertyValue("--width"), "max(44rem, calc(397px + 9rem))", "the page at 100 %, and room for Print");

  const open = screen.getByRole("button", { name: texts.day.openOutside });
  assert.equal(texts.day.openOutside, "Open with default app");
  await fireEvent.click(open);
  assert.deepEqual(fake.opened, [shown.file], "the PC's viewer is asked; the app's stays");
  assert.notEqual(container.querySelector("iframe"), null);

  await fireEvent.click(screen.getByRole("button", { name: texts.nav.close }));
  assert.equal(fake.viewer.shown, null);
  assert.equal(container.querySelector("iframe"), null);
});

test("a stored input is titled with the name it was read under; Open with default app opens its file", async () => {
  const fake = outputs();
  fake.viewer.shown = { ...shown, file: "1 Input 01 3f1c0a9be2d4.pdf", name: "labels_1.pdf" };
  render(PdfViewer, { outputs: fake });
  screen.getByRole("dialog", { name: texts.day.viewerTitle(shown.day, "labels_1.pdf") });
  await fireEvent.click(screen.getByRole("button", { name: texts.day.openOutside }));
  assert.deepEqual(fake.opened, ["1 Input 01 3f1c0a9be2d4.pdf"]);
});

test("over Search, Escape closes the viewer only, and the viewer is drawn above it", async () => {
  let searchClosed = 0;
  render(Overlay, {
    title: "Search",
    onClose: () => searchClosed++,
    children: createRawSnippet(() => ({ render: () => "<p>cards</p>" })),
  });
  const fake = outputs();
  fake.viewer.shown = shown;
  render(PdfViewer, { outputs: fake });

  const [search, viewer] = screen.getAllByRole("dialog");
  assert.equal(viewer.getAttribute("aria-label"), texts.day.viewerTitle(shown.day, shown.file));
  assert.equal(search.style.getPropertyValue("--layer"), "0");
  assert.equal(viewer.style.getPropertyValue("--layer"), "1");

  await fireEvent.keyDown(window, { key: "Escape" });
  assert.equal(fake.viewer.shown, null);
  assert.equal(searchClosed, 0, "Search stays open under it");

  await fireEvent.keyDown(window, { key: "Escape" });
  assert.equal(searchClosed, 1, "with the viewer gone, Escape closes Search");
});
