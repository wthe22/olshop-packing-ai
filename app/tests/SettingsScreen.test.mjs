// @vitest-environment jsdom
// The Settings screen drawn and pressed: the theme's choice, the data folder's buttons, deleting old
// output PDFs with its question and what it tells under it, the keys a file holds that this version does not know, *About*
// and *Version support*. The back end is faked; nothing is written.
//
// Run in `app/`: `npm test`.

import { test } from "vitest";
import assert from "node:assert/strict";
import { fireEvent, render, screen, waitFor } from "@testing-library/svelte";

import { useBackend } from "./backend.mjs";

const { default: SettingsScreen } = await import("../src/lib/SettingsScreen.svelte");
const { texts } = await import("../src/texts.ts");
const { startTexts } = await import("../src/startTexts.ts");
const { access } = await import("../src/lib/readOnly.svelte.ts");
const { schemaRecord } = await import("../src/lib/changelog.ts");
const { versionSupport } = await import("../src/lib/versionSupport.ts");
const { default: changelogText } = await import("../CHANGELOG.md?raw");

const words = texts.settings;

const about = {
  version: "0.9.0-alpha.9",
  built: "2026-12-02 10:52",
  pdfium: "chromium/7881",
  schemas: [
    { file: "day.toml", schema: "4.0", migrates: ["3.0", "3.1", "3.2"] },
    { file: "packing-app.toml", schema: "1.0", migrates: [] },
  ],
};

// Settings with every callback recorded by its name, and archiving that answers `yes` to its question.
function draw({ yes = true, theme = "light" } = {}) {
  const pressed = [];
  const archived = [];
  const archiving = {
    ask: async (what, dates) => {
      pressed.push(`ask ${what} ${dates.length}`);
      return yes;
    },
    run: async (scope) => archived.push(scope),
  };
  render(SettingsScreen, {
    about,
    dataFolder: "D:\\Packing\\packing-data",
    theme,
    onTheme: (choice) => pressed.push(`theme ${choice}`),
    onChangeFolder: () => pressed.push("change"),
    onOpenFolder: () => pressed.push("open"),
    onChangelog: () => pressed.push("changelog"),
    archiving,
  });
  return { pressed, archived };
}

const radio = (name) => screen.getByRole("radio", { name });

test("the chosen theme is checked, and a press on another names it", async () => {
  useBackend({ delete_output_pdfs_after_days: () => null, unknown_keys: () => [] });
  const { pressed } = draw({ theme: "dark" });
  assert.equal(radio(words.themes.dark).getAttribute("aria-checked"), "true");
  assert.equal(radio(words.themes.light).getAttribute("aria-checked"), "false");
  await fireEvent.click(radio(words.themes.system));
  assert.deepEqual(pressed, ["theme system"]);
});

test("the data folder is shown with Open and Change, and About lists the facts of this copy", async () => {
  useBackend({ delete_output_pdfs_after_days: () => null, unknown_keys: () => [] });
  const { pressed } = draw();
  assert.ok(screen.getByText("D:\\Packing\\packing-data"));
  await fireEvent.click(screen.getByRole("button", { name: words.open }));
  await fireEvent.click(screen.getByRole("button", { name: words.change }));
  await fireEvent.click(screen.getByRole("button", { name: words.viewChangelog }));
  assert.deepEqual(pressed, ["open", "change", "changelog"]);
  assert.ok(screen.getByText("chromium/7881"));
  assert.ok(screen.getByText("Wed, 2 Dec 2026 10:52"), "when it was built, in the app's own form");
});

test("Version support: each stored file's schema, since the version the changelog's record names, and what it migrates, with the versions that saved it", () => {
  useBackend({ delete_output_pdfs_after_days: () => null, unknown_keys: () => [] });
  draw();
  const record = schemaRecord(changelogText);
  const since = (file) => record.find((line) => line.file === file).since;
  const row = (file) => screen.getByRole("rowheader", { name: file }).closest("tr").textContent.replace(/\s+/g, "");
  const [day] = versionSupport([about.schemas[0]], changelogText);
  const saved = day.migrates.map((older) => `${older.schema}${words.savedBy(older.from, older.to).replace(/\s+/g, "")}`);
  assert.equal(row("day.toml"), `day.toml4.0${words.orLater(since("day.toml")).replace(/\s+/g, "")}${saved.join("")}`);
  assert.deepEqual(
    day.migrates.map((older) => older.from),
    ["0.8.0", "0.9.0", "0.10.0"],
    "each older schema runs from the version that raised it",
  );
  assert.equal(
    row("packing-app.toml"),
    `packing-app.toml1.0${words.orLater(since("packing-app.toml")).replace(/\s+/g, "")}${words.noMigration}`,
  );
});

test("keys a file holds that this version does not know get a row, each on its own line", async () => {
  useBackend({ delete_output_pdfs_after_days: () => null, unknown_keys: () => ["config.toml, line 4: colour", "parser.toml, line 12: speed"] });
  draw();
  await waitFor(() => assert.ok(screen.getByText(words.unknownKeys)));
  assert.ok(screen.getByText("config.toml, line 4: colour"));
  assert.ok(screen.getByText("parser.toml, line 12: speed"));
});

test("no unknown key, no row", async () => {
  useBackend({ delete_output_pdfs_after_days: () => null, unknown_keys: () => [] });
  draw();
  await waitFor(() => assert.equal(radio(texts.archive.off).getAttribute("aria-checked"), "true"));
  assert.equal(screen.queryByText(words.unknownKeys), null);
});

test("Old output PDFs: On asks first when dates would lose them, then writes the number and deletes", async () => {
  const calls = useBackend({
    delete_output_pdfs_after_days: () => null,
    unknown_keys: () => [],
    archive_preview: () => ({ dates: ["2026-01-01", "2026-01-02"], bytes: 2048 }),
    set_delete_output_pdfs_after_days: () => undefined,
  });
  const { pressed, archived } = draw();
  await waitFor(() => assert.equal(radio(texts.archive.off).getAttribute("aria-checked"), "true"));
  assert.equal(screen.getByRole("spinbutton").value, "31", "31 days to begin with");
  assert.ok(screen.getByText(texts.archive.autoHint), "what it does is told under it");
  await fireEvent.click(radio(texts.archive.on));
  await waitFor(() => assert.equal(radio(texts.archive.on).getAttribute("aria-checked"), "true"));
  assert.deepEqual(pressed, ["ask outputs 2"]);
  assert.deepEqual(archived, [{ kind: "older_than", days: 31 }]);
  const written = calls.find((call) => call.command === "set_delete_output_pdfs_after_days");
  assert.deepEqual(written.args, { days: 31 });
});

test("Old output PDFs: cancelled, it stays off and writes nothing", async () => {
  const calls = useBackend({
    delete_output_pdfs_after_days: () => null,
    unknown_keys: () => [],
    archive_preview: () => ({ dates: ["2026-01-01"], bytes: 1024 }),
  });
  const { archived } = draw({ yes: false });
  await waitFor(() => assert.equal(radio(texts.archive.off).getAttribute("aria-checked"), "true"));
  await fireEvent.click(radio(texts.archive.on));
  await waitFor(() => assert.ok(calls.filter((call) => call.command === "delete_output_pdfs_after_days").length >= 2));
  assert.equal(radio(texts.archive.off).getAttribute("aria-checked"), "true");
  assert.deepEqual(archived, []);
  assert.equal(
    calls.some((call) => call.command === "set_delete_output_pdfs_after_days"),
    false,
  );
});

test("Old output PDFs: a number typed while on is written when the box is left", async () => {
  const calls = useBackend({
    delete_output_pdfs_after_days: () => 30,
    unknown_keys: () => [],
    archive_preview: () => ({ dates: [], bytes: 0 }),
    set_delete_output_pdfs_after_days: () => undefined,
  });
  draw();
  const box = screen.getByRole("spinbutton");
  await waitFor(() => assert.equal(box.value, "30"));
  box.value = "45";
  await fireEvent.blur(box);
  await waitFor(() => assert.ok(calls.some((call) => call.command === "set_delete_output_pdfs_after_days")));
  assert.deepEqual(calls.find((call) => call.command === "set_delete_output_pdfs_after_days").args, { days: 45 });
});

test("Old output PDFs: read-only, the box and the choices are greyed and say why", async () => {
  useBackend({ delete_output_pdfs_after_days: () => null, unknown_keys: () => [] });
  access.readOnly = true;
  draw();
  const controls = [screen.getByRole("spinbutton"), radio(texts.archive.off), radio(texts.archive.on)];
  assert.deepEqual(
    controls.map((one) => [one.disabled, one.title]),
    controls.map(() => [true, startTexts.dayLine]),
  );
  access.readOnly = false;
  await waitFor(() => assert.deepEqual(controls.map((one) => one.title), ["", "", ""]));
});

test("a refused read shows its reason in place of the hint", async () => {
  useBackend({
    delete_output_pdfs_after_days: () => {
      throw new Error("packing-app.toml cannot be read");
    },
    unknown_keys: () => [],
  });
  draw();
  await waitFor(() => assert.ok(screen.getByText(/packing-app.toml cannot be read/)));
});
