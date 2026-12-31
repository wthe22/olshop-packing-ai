// @vitest-environment jsdom
// The app's PDF viewer drawn and pressed: its title, whole on hover when cut, its frame at the page
// asked, its width from the page's with a least one, **Open with default app** and its close; over
// another overlay (Search), Escape closes only the viewer. No back end is called: the PDF shown brings
// its own stand-in Open.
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

// A label page, A6: 298 points wide, titled as the Day screen titles an output.
function showing() {
  const opened = [];
  const viewer = new PdfView();
  const title = texts.day.viewerTitle("2026-10-07", "1-A Sepatu x2.pdf");
  viewer.shown = { title, src: "blob:app/1#page=5", pageWidth: 298, openOutside: () => opened.push(title) };
  return { viewer, opened, title };
}

test("nothing is drawn until an output is shown", () => {
  const { container } = render(PdfViewer, { viewer: new PdfView() });
  assert.equal(container.querySelector("iframe"), null);
});

test("the viewer shows its title, the frame at the page, Open with default app and the close", async () => {
  const fake = showing();
  const { container } = render(PdfViewer, { viewer: fake.viewer });
  const dialog = screen.getByRole("dialog", { name: fake.title });
  assert.equal(container.querySelector("iframe").getAttribute("src"), "blob:app/1#page=5");

  const open = screen.getByRole("button", { name: texts.day.openOutside });
  await fireEvent.click(open);
  assert.deepEqual(fake.opened, [fake.title], "the PC's viewer is asked; the app's stays");
  assert.notEqual(container.querySelector("iframe"), null);

  await fireEvent.click(screen.getByRole("button", { name: texts.nav.close }));
  assert.equal(fake.viewer.shown, null);
  assert.equal(container.querySelector("iframe"), null);
});

test("a title is shown whole on hover only while it is cut short", async () => {
  const fake = showing();
  render(PdfViewer, { viewer: fake.viewer });
  const title = screen.getByRole("heading", { name: fake.title });
  await fireEvent.pointerEnter(title);
  assert.equal(title.title, "");
  Object.defineProperty(title, "scrollWidth", { value: title.clientWidth + 1 });
  await fireEvent.pointerEnter(title);
  assert.equal(title.title, fake.title);
});

test("over Search, Escape closes the viewer only, and the viewer is drawn above it", async () => {
  let searchClosed = 0;
  render(Overlay, {
    title: "Search",
    onClose: () => searchClosed++,
    children: createRawSnippet(() => ({ render: () => "<p>cards</p>" })),
  });
  const fake = showing();
  render(PdfViewer, { viewer: fake.viewer });

  const [search, viewer] = screen.getAllByRole("dialog");
  assert.equal(viewer.getAttribute("aria-label"), fake.title);
  assert.equal(search.style.getPropertyValue("--layer"), "0");
  assert.equal(viewer.style.getPropertyValue("--layer"), "1");

  await fireEvent.keyDown(window, { key: "Escape" });
  assert.equal(fake.viewer.shown, null);
  assert.equal(searchClosed, 0, "Search stays open under it");

  await fireEvent.keyDown(window, { key: "Escape" });
  assert.equal(searchClosed, 1, "with the viewer gone, Escape closes Search");
});
