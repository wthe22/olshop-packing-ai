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
  await until(shows("Where should Packing keep its data?"));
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
  // The first read asks which account each shop belongs to: with no account yet, each starts on a
  // new account of its own.
  await until(shows("Which account are these orders for?"));
  await wait(400);
  await picture("10-shop-prompt.png");
  await click("Continue");
  // The repeats stay on the file list: the copies that print the same, and order 103 printed again
  // with another courier, which waits for a pick.
  await until(shows("Changed orders"));
  await picture("03-repeats.png");
  await run(`document.querySelectorAll('input[type="radio"]')[2].click()`);
  await until(
    `[...document.querySelectorAll("button")].some((b) => b.textContent.trim() === "Continue to the plan" && !b.disabled)`,
  );
  await click("Continue to the plan");
  await until(shows("Save batch"));
  await click("▸");
  await picture("04-plan.png");
  await click("Save batch");
  await until(shows("Batch 1 saved"));
  await click("Left out: ");
  await run(`document.querySelector(".row > button.expand").click()`);
  await wait(300);
  await picture("05-day.png");

  await click("Search");
  await until(shows("Last 7 days"));
  await click("Search", ".search .scope button");
  await until(shows("orders in 1 batch"));
  await run(`document.querySelector(".search .cards .card input[type=checkbox]").click()`);
  await run(`document.querySelector(".search .cards .card button.expand").click()`);
  await wait(400);
  await picture("06-search.png");
  await click("Reprint");
  await until(shows("Reprint 1 written"));
  await click("Close");
  await until(shows("Reprints · 1 file"));
  await click("Orders");
  await wait(800);
  await picture("08-reprints.png");

  await click("Accounts");
  await until(shows("+ Add shop"));
  await wait(800);
  await picture("11-accounts.png");
  await click("Close");

  await click("Sort rules");
  await until(shows("Order matters"));
  await picture("07-sort-rules.png");
  await click("Close");

  await click("Settings");
  await until(shows("Light, dark, or the same as Windows."));
  await picture("09-settings.png");
} finally {
  socket.close();
  app.kill();
  await wait(1000);
  fs.rmSync(program, { recursive: true, force: true });
}
