// The user guide's pictures, taken from the real program: a fresh program folder with the built
// `Packing.exe` is started with WebView2's DevTools port open, driven through a batch of the
// made-up `testdata/` labels, and each screen is captured into `docs/user-guide/images/`.
//
//   bash tools/make-portable.sh && node tools/guide-pictures.mjs
//
// Windows only (WebView2). Nothing of the owner's is touched: the program folder is a new one in
// the system's temporary folder, removed at the end.

import { spawn } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";

const ROOT = path.resolve(import.meta.dirname, "..");
const IMAGES = path.join(ROOT, "docs", "user-guide", "images");
const PORT = 9222;
const LABELS = ["labels-repeat-1.pdf", "labels-repeat-2.pdf", "labels-changed.pdf"].map((name) =>
  path.join(ROOT, "testdata", name),
);

const program = fs.mkdtempSync(path.join(os.tmpdir(), "packing-pictures-"));
for (const file of ["Packing.exe", "pdfium.dll"]) {
  fs.copyFileSync(path.join(ROOT, "var", file), path.join(program, file));
}
// A WebView2 profile of its own: a copy of the program the owner has open would otherwise share its
// browser process, which ignores the DevTools port.
const app = spawn(path.join(program, "Packing.exe"), [], {
  env: {
    ...process.env,
    WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: `--remote-debugging-port=${PORT}`,
    WEBVIEW2_USER_DATA_FOLDER: path.join(program, "webview"),
  },
  stdio: "ignore",
});

const wait = (ms) => new Promise((resolve) => setTimeout(resolve, ms));

async function connect() {
  for (let tries = 0; tries < 60; tries += 1) {
    try {
      const targets = await (await fetch(`http://127.0.0.1:${PORT}/json`)).json();
      const target = targets.find((item) => item.type === "page");
      if (target) return new WebSocket(target.webSocketDebuggerUrl);
    } catch {
      // The window is not up yet.
    }
    await wait(500);
  }
  throw new Error("the program's window did not open a DevTools port");
}

const socket = await connect();
await new Promise((resolve, reject) => {
  socket.onopen = resolve;
  socket.onerror = reject;
});
let next = 0;
const replies = new Map();
socket.onmessage = (event) => {
  const message = JSON.parse(event.data);
  replies.get(message.id)?.(message);
  replies.delete(message.id);
};
const send = (method, params = {}) =>
  new Promise((resolve) => {
    next += 1;
    replies.set(next, resolve);
    socket.send(JSON.stringify({ id: next, method, params }));
  });

async function run(expression) {
  const reply = await send("Runtime.evaluate", { expression, awaitPromise: true, returnByValue: true });
  if (reply.result?.exceptionDetails) throw new Error(JSON.stringify(reply.result.exceptionDetails));
  return reply.result?.result?.value;
}

// `body` is null until the page has loaded.
const shows = (text) => `document.body?.innerText.includes(${JSON.stringify(text)})`;

async function until(expression) {
  for (let tries = 0; tries < 240; tries += 1) {
    if (await run(expression)) return;
    await wait(250);
  }
  throw new Error(`timed out waiting for ${expression}`);
}

// Click the first enabled element matching `selector` whose text starts with `text`.
async function click(text, selector = "button") {
  const clicked = await run(`(() => {
    const found = [...document.querySelectorAll(${JSON.stringify(selector)})]
      .find(
        (item) =>
          (item.textContent.trim().startsWith(${JSON.stringify(text)}) ||
            item.getAttribute("aria-label") === ${JSON.stringify(text)}) &&
          !item.disabled,
      );
    found?.click();
    return Boolean(found);
  })()`);
  if (!clicked) throw new Error(`nothing to click: ${text}`);
  await wait(400);
}

async function picture(name) {
  const reply = await send("Page.captureScreenshot", { format: "png" });
  fs.writeFileSync(path.join(IMAGES, name), Buffer.from(reply.result.data, "base64"));
  console.log(`wrote docs/user-guide/images/${name}`);
}

try {
  await send("Runtime.enable");
  await until(shows("Where should the data be kept?"));
  await picture("01-start.png");
  await click("Use this folder");
  await until(shows("Nothing saved on this date yet."));

  await click("+ New batch");
  // A drop on the window, as Explorer sends it.
  await run(`window.__TAURI_INTERNALS__.invoke("plugin:event|emit", {
    event: "tauri://drag-drop",
    payload: { type: "drop", paths: ${JSON.stringify(LABELS)}, position: { x: 10, y: 10 } },
  })`);
  await until(shows("labels-repeat-2.pdf"));
  await picture("02-new-batch.png");
  await click("Read labels");
  // The read stops on its problems: the shops with no account yet, and order 103, printed again with
  // another courier. With no account yet, each shop starts on a new account of its own.
  await until(shows("labels from a shop with no account"));
  await click("Fix");
  await until(shows("Which account"));
  await wait(400);
  await picture("10-shop-prompt.png");
  await click("Save", '[role="dialog"] button');
  // The repeats stay on the file list: the copies that print the same, a warning with its table open,
  // and order 103, which waits for a pick.
  await until(shows("1 fixed"));
  await click("1 order repeated");
  await wait(400);
  await picture("03-repeats.png");
  await click("Fix");
  await until(shows("Which copy of this order should be saved?"));
  await run(`document.querySelector('[role="dialog"] input[type="radio"]').click()`);
  // The pick is sent at once; **Close** is off until it is kept.
  await until(
    `[...document.querySelectorAll('[role="dialog"] button')].some((b) => b.textContent.trim() === "Close" && !b.disabled)`,
  );
  await click("Close", '[role="dialog"] button');
  // The other shop, of the last file, has a problem line of its own: the last one.
  await run(`[...document.querySelectorAll("main button")].filter((b) => b.textContent.trim() === "Fix").at(-1).click()`);
  await until(shows("Which account"));
  await run(`(() => {
    const list = document.querySelector('[role="dialog"] select');
    list.selectedIndex = [...list.options].findIndex((option) => option.textContent.trim() === "New account");
    list.dispatchEvent(new Event("change", { bubbles: true }));
  })()`);
  await wait(200);
  await click("Save", '[role="dialog"] button');
  await until(`!document.querySelector('[role="dialog"]')`);
  await click("Read labels");
  // The copies left out are a warning, so the read waits for a press.
  await until(`[...document.querySelectorAll("button")].some((b) => b.textContent.trim() === "Continue" && !b.disabled)`);
  await click("Continue");
  await until(shows("Save batch"));
  await wait(400);
  await picture("04-plan.png");
  await click("Save batch");
  await until(shows("Revert"));
  await click("3 copies left out");
  await run(`document.querySelector("main button.expand").click()`);
  await wait(300);
  await picture("05-day.png");

  await click("Search");
  await until(shows("Last 7 days"));
  await click("Search", ".search .run button");
  await until(shows("labels in 1 batch"));
  await run(`document.querySelector(".search .cards .card button.expand").click()`);
  await wait(400);
  await picture("06-search.png");

  await click("More");
  await click("Shops");
  await until(shows("A shop is the sender's name on the label"));
  await wait(800);
  await picture("11-shops.png");

  await click("More");
  await click("Sort rules");
  await until(shows("An order goes into the first group it matches."));
  await picture("07-sort-rules.png");

  await click("More");
  await click("Settings");
  await until(shows("Delete output PDFs of dates older than"));
  await picture("09-settings.png");
} finally {
  socket.close();
  app.kill();
  await wait(1000);
  fs.rmSync(program, { recursive: true, force: true });
}
