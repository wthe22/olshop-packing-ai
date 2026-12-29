// @vitest-environment jsdom
// The app's question as drawn: a plain one is answered by Enter, its button standing out; a warning has the
// icon, its bold words, and the focus on *Cancel*, so an Enter pressed too soon does nothing.
//
// Run in `app/`: `npm test`.

import { render, screen } from "@testing-library/svelte";
import { tick } from "svelte";
import { test } from "vitest";
import assert from "node:assert/strict";

const { default: ConfirmDialog } = await import("../src/lib/ConfirmDialog.svelte");
const { confirmBox } = await import("../src/lib/confirm.svelte.ts");
const { texts } = await import("../src/texts.ts");

const button = (name) => screen.getByRole("button", { name });
const icon = () => document.querySelector("h2 svg");

test("a plain question is answered by Enter; a warning by nothing pressed too soon", async () => {
  render(ConfirmDialog);
  const plain = confirmBox.ask(texts.day.askAmend(2, "Default"));
  await tick();
  assert.equal(document.activeElement, button("Amend"));
  assert.ok(button("Amend").classList.contains("primary"));
  assert.equal(icon(), null);
  confirmBox.answer("ok");
  assert.equal(await plain, true);

  confirmBox.ask(texts.day.askNotToday("Thu, 8 Oct 2026", "Wed, 7 Oct 2026"));
  await tick();
  assert.ok(screen.getByRole("dialog", { name: "Are you sure? Thu, 8 Oct 2026 is not today." }));
  assert.ok(icon(), "marked as a warning");
  assert.equal(document.activeElement, button(texts.confirmCancel));
  assert.equal(button("Add").classList.contains("primary"), false);
  assert.equal(document.querySelector("b").textContent, "future date");
  assert.equal(document.querySelector("p").textContent, "Today is Wed, 7 Oct 2026. This adds the new batch to a future date.");
  confirmBox.answer("cancel");
});

test("changes not saved: Enter saves them; what cannot be saved has Save off and Enter on Cancel", async () => {
  render(ConfirmDialog);
  const asked = confirmBox.choose(texts.askUnsaved("Default", true));
  await tick();
  assert.equal(document.activeElement, button("Save"));
  button("Discard").click();
  assert.equal(await asked, "other");

  await tick();
  confirmBox.choose(texts.askUnsaved(null, false));
  await tick();
  assert.ok(button("Save").disabled);
  assert.equal(document.activeElement, button(texts.confirmCancel));
  confirmBox.answer("cancel");
});

test("what deletes, throws away or goes to another day warns; what changes nothing yet does not", () => {
  const warns = (question) => question.warning === true;
  const day = texts.day;
  assert.deepEqual(
    [
      day.askNotToday("a", "b"),
      day.askRevert(2, 3),
      day.askDiscardDraft,
      texts.archive.ask("all", 1, "a", 1, "1 MB"),
      texts.reminders.askDelete("1"),
      texts.reprint.askDiscard(1, "2-A"),
      texts.sortRules.askDeleteRule("Default"),
      texts.sortRules.askDelete("A"),
      texts.couriers.askDelete("J&T Express", "jnt", 1),
      texts.profiles.askDelete("J&T Express", "Default"),
    ].filter((question) => !warns(question)),
    [],
  );
  assert.deepEqual([day.askAmend(2, "Default"), texts.settings.askChange("a", "b"), texts.check.askFix(1, "a")].filter(warns), []);
});
