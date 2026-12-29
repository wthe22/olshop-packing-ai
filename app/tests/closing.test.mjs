// @vitest-environment jsdom
// The window's ×: changes not saved are asked about, then a batch being prepared; the window closes only
// when neither is kept. The window is faked.
//
// Run in `app/`: `npm test`.

import { afterEach, beforeEach, test } from "vitest";
import assert from "node:assert/strict";

import { answerQuestions } from "./answers.mjs";
import { emitEvent, useBackend } from "./backend.mjs";

const { askBeforeClosing } = await import("../src/lib/closing.ts");
const { askBefore } = await import("../src/lib/leaving.ts");
const { texts } = await import("../src/texts.ts");

const settled = () => new Promise((resolve) => setTimeout(resolve));

let calls;
let stop;
let left;
let preparing;
let mayLeave;
beforeEach(async () => {
  calls = useBackend({ "plugin:window|destroy": () => undefined });
  window.__TAURI_INTERNALS__.metadata = { currentWindow: { label: "main" } };
  preparing = false;
  mayLeave = true;
  stop = askBeforeClosing(() => preparing);
  left = askBefore(async () => mayLeave);
  await settled();
});
afterEach(() => {
  stop();
  left();
});

const close = async () => {
  emitEvent("tauri://close-requested");
  await settled();
  return calls.some((call) => call.command === "plugin:window|destroy");
};

test("the window stays while the changes are kept, and closes once they are saved or discarded", async () => {
  mayLeave = false;
  assert.equal(await close(), false);
  mayLeave = true;
  assert.equal(await close(), true);
});

test("a batch being prepared is asked about after the changes, never when those are kept", async () => {
  preparing = true;
  let answer = false;
  const asked = answerQuestions(() => answer);
  mayLeave = false;
  assert.equal(await close(), false);
  assert.deepEqual(asked, []);
  mayLeave = true;
  assert.equal(await close(), false);
  assert.deepEqual(asked, [texts.day.askDiscardDraft]);
  answer = true;
  assert.equal(await close(), true);
});
