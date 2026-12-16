#!/usr/bin/env node
// Pictures of the running program at the owner's three screen sizes, light and dark: the look of
// docs/development/ui-rules.md without a release build. Start the dev build with its DevTools port
// open (docs/development/app.md, "Look at a screen"), open the screen to look at, then:
//
//   node tools/look.mjs <name> [--out tmp/look] [--port 9334] [--sizes 1920x1000,1536x800,1093x580]
//                              [--looks light,dark] [--eval "<script run first>"] [--wait 400]
//
// It writes <out>/<name>-<width>x<height>-<light|dark>.png and gives the window back its own size and
// look. The program stays open, so the next picture needs only the next press (`--eval`). No package
// is needed: Node's own fetch and WebSocket talk to WebView2's DevTools.

import fs from "node:fs";
import path from "node:path";

// The owner's screens run at 125 %: the pictures have the pixels the owner sees.
const SCALE = 1.25;
const USAGE =
  "usage: node tools/look.mjs <name> [--out dir] [--port n] [--sizes WxH,…] [--looks light,dark] [--eval script]";

const options = readOptions(process.argv.slice(2));
const devtools = await connect(await findPage(options.port));
fs.mkdirSync(options.out, { recursive: true });
const ownTheme = await evaluate("document.documentElement.dataset.theme ?? null");
try {
  if (options.eval) await evaluate(options.eval);
  for (const look of options.looks.split(",")) {
    await setTheme(look);
    for (const size of options.sizes.split(",")) await picture(size, look);
  }
} finally {
  await devtools.send("Emulation.clearDeviceMetricsOverride");
  await setTheme(ownTheme);
  devtools.close();
}

function readOptions(words) {
  const found = {
    out: "tmp/look",
    port: "9334",
    sizes: "1920x1000,1536x800,1093x580",
    looks: "light,dark",
    eval: "",
    wait: "400",
  };
  const names = [];
  for (let at = 0; at < words.length; at += 1) {
    if (!words[at].startsWith("--")) {
      names.push(words[at]);
      continue;
    }
    const key = words[at].slice(2);
    at += 1;
    if (!(key in found) || words[at] === undefined) fail(USAGE);
    found[key] = words[at];
  }
  const sizesRead = found.sizes.split(",").every((size) => /^\d+x\d+$/.test(size));
  const looksRead = found.looks.split(",").every((look) => look === "light" || look === "dark");
  if (names.length !== 1 || !sizesRead || !looksRead) fail(USAGE);
  return { ...found, name: names[0] };
}

async function findPage(port) {
  try {
    const targets = await (await fetch(`http://127.0.0.1:${port}/json`)).json();
    const page = targets.find((target) => target.type === "page");
    if (page) return page.webSocketDebuggerUrl;
  } catch {
    // Said below: nothing listens on the port.
  }
  return fail(`no window answers on port ${port}: start the dev build with its DevTools port open (app.md)`);
}

async function connect(url) {
  const socket = new WebSocket(url);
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
    new Promise((resolve, reject) => {
      next += 1;
      replies.set(next, (reply) => (reply.error ? reject(new Error(reply.error.message)) : resolve(reply.result)));
      socket.send(JSON.stringify({ id: next, method, params }));
    });
  return { send, close: () => socket.close() };
}

async function evaluate(expression) {
  const reply = await devtools.send("Runtime.evaluate", { expression, awaitPromise: true, returnByValue: true });
  if (reply.exceptionDetails) {
    throw new Error(reply.exceptionDetails.exception?.description ?? reply.exceptionDetails.text);
  }
  return reply.result.value;
}

// `light` or `dark` as the app's own setting puts it on the page; null takes it off again.
async function setTheme(look) {
  const root = "document.documentElement";
  await evaluate(look === null ? `delete ${root}.dataset.theme` : `void (${root}.dataset.theme = "${look}")`);
}

async function picture(size, look) {
  const [width, height] = size.split("x").map(Number);
  await devtools.send("Emulation.setDeviceMetricsOverride", { width, height, deviceScaleFactor: SCALE, mobile: false });
  await new Promise((resolve) => setTimeout(resolve, Number(options.wait)));
  const { data } = await devtools.send("Page.captureScreenshot", { format: "png" });
  const file = path.join(options.out, `${options.name}-${size}-${look}.png`);
  fs.writeFileSync(file, Buffer.from(data, "base64"));
  console.log(file);
}

function fail(message) {
  console.error(`look: ${message}`);
  process.exit(1);
}
