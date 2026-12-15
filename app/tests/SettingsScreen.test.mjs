// @vitest-environment jsdom
// The Settings screen drawn and pressed: the theme's choice, the data folder's buttons, deleting old
// output PDFs with its question and what it tells under it, the keys a file holds that this version does not know, *About*
// and *Version support*, the couriers with Add and Change. The back end is faked; nothing is written.
//
// Run in `app/`: `npm test`.

import { test } from "vitest";
import assert from "node:assert/strict";
import { fireEvent, render, screen, waitFor, within } from "@testing-library/svelte";

import { useBackend } from "./backend.mjs";

const { default: SettingsScreen } = await import("../src/lib/SettingsScreen.svelte");
const { texts } = await import("../src/texts.ts");
const { access } = await import("../src/lib/readOnly.svelte.ts");
const { schemaRecord } = await import("../src/lib/changelog.ts");
const { versionSupport } = await import("../src/lib/versionSupport.ts");
const { default: changelogText } = await import("../CHANGELOG.md?raw");

const words = texts.settings;

const about = {
  version: "0.9.0-alpha.9",
  built: "2026-12-02",
  pdfium: "chromium/7881",
  schemas: [
    { file: "day.toml", schema: "3.1", migrates: ["3.0"] },
    { file: "parser.toml", schema: "1.0", migrates: [] },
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
});

test("Version support: each stored file's schema, since the version the changelog's record names, and what it migrates, with the versions that saved it", () => {
  useBackend({ delete_output_pdfs_after_days: () => null, unknown_keys: () => [] });
  draw();
  const record = schemaRecord(changelogText);
  const since = (file) => record.find((line) => line.file === file).since;
  const row = (file) => screen.getByRole("rowheader", { name: file }).closest("tr").textContent.replace(/\s+/g, "");
  const [older] = versionSupport([{ file: "day.toml", schema: "3.1", migrates: ["3.0"] }], changelogText)[0].migrates;
  const saved = words.savedBy(older.from, older.to).replace(/\s+/g, "");
  assert.equal(row("day.toml"), `day.toml3.1${words.orLater(since("day.toml")).replace(/\s+/g, "")}3.0${saved}`);
  assert.equal(older.from, since("day.toml"), "3.0 runs from the version the major line names");
  assert.equal(
    row("parser.toml"),
    `parser.toml1.0${words.orLater(since("parser.toml")).replace(/\s+/g, "")}${words.noMigration}`,
  );
});

test("keys a file holds that this version does not know get a row, each on its own line", async () => {
  useBackend({ delete_output_pdfs_after_days: () => null, unknown_keys: () => ["config.toml: colour", "parser.toml: speed"] });
  draw();
  await waitFor(() => assert.ok(screen.getByText(words.unknownKeys)));
  assert.ok(screen.getByText("config.toml: colour"));
  assert.ok(screen.getByText("parser.toml: speed"));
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
  assert.equal(screen.getByRole("spinbutton").value, "30", "30 days to begin with");
  assert.ok(screen.getByText(texts.archive.autoHint), "what it does is told under it");
  await fireEvent.click(radio(texts.archive.on));
  await waitFor(() => assert.equal(radio(texts.archive.on).getAttribute("aria-checked"), "true"));
  assert.deepEqual(pressed, ["ask outputs 2"]);
  assert.deepEqual(archived, [{ kind: "older_than", days: 30 }]);
  const written = calls.find((call) => call.command === "set_delete_output_pdfs_after_days");
  assert.deepEqual(written.args, { days: 30 });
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

const cw = texts.couriers;
const couriers = [
  { code: "jnt", name: "J&T Express", tracking_id: "J[XY]\\d{10}", tracking_caption: null },
  { code: "gojek", name: "Gojek", tracking_id: null, tracking_caption: "Kode Pengambilan" },
  { code: "kilat", name: "Kurir Kilat", tracking_id: null, tracking_caption: null },
];
const courierBackend = () =>
  useBackend({
    delete_output_pdfs_after_days: () => null,
    unknown_keys: () => [],
    couriers_list: () => couriers,
    courier_change: ({ code, name, trackingId }) =>
      couriers.map((courier) => (courier.code === code ? { ...courier, name, tracking_id: trackingId } : courier)),
    courier_add: ({ name, trackingId }) => [
      ...couriers,
      { code: "jne", name, tracking_id: trackingId, tracking_caption: null },
    ],
  });
const courierRow = (name) => screen.getByText(name).closest(".row");

test("Couriers: each with its form or caption; Change keeps a form, Add makes one, Esc closes the dialog only", async () => {
  const calls = courierBackend();
  draw();
  await screen.findByText("J&T Express");
  assert.ok(screen.getByText("J[XY]\\d{10}"));
  assert.ok(screen.getByText(cw.caption("Kode Pengambilan")));
  assert.ok(screen.getByText(cw.noForm));

  await fireEvent.click(within(courierRow("Gojek")).getByRole("button", { name: cw.change }));
  await fireEvent.keyDown(window, { key: "Escape" });
  assert.equal(screen.queryByRole("dialog"), null);
  assert.ok(screen.getByText("Gojek"), "Settings stays open");

  await fireEvent.click(within(courierRow("J&T Express")).getByRole("button", { name: cw.change }));
  const dialog = screen.getByRole("dialog", { name: cw.changeTitle("J&T Express") });
  const [name, form] = within(dialog).getAllByRole("textbox");
  assert.equal(name.value, "J&T Express");
  assert.equal(form.value, "J[XY]\\d{10}");
  await fireEvent.input(form, { target: { value: "" } });
  assert.equal(within(dialog).getByRole("button", { name: cw.save }).disabled, true, "a courier with a form keeps one");
  await fireEvent.input(form, { target: { value: "J[XY]\\d{11}" } });
  await fireEvent.click(within(dialog).getByRole("button", { name: cw.save }));
  await waitFor(() => assert.equal(screen.queryByRole("dialog"), null));
  assert.ok(screen.getByText("J[XY]\\d{11}"));

  await fireEvent.click(screen.getByRole("button", { name: cw.add }));
  const added = screen.getByRole("dialog", { name: cw.newTitle });
  const [newName, newForm] = within(added).getAllByRole("textbox");
  await fireEvent.input(newName, { target: { value: "JNE" } });
  await fireEvent.input(newForm, { target: { value: "TG\\d{10}" } });
  await fireEvent.click(within(added).getByRole("button", { name: cw.save }));
  await screen.findByText("JNE");
  const sent = calls.filter((call) => call.command.startsWith("courier_")).map((call) => call.args);
  assert.deepEqual(sent, [
    { code: "jnt", name: "J&T Express", trackingId: "J[XY]\\d{11}" },
    { name: "JNE", trackingId: "TG\\d{10}" },
  ]);
});

test("Couriers in read-only mode are shown and cannot be changed", async () => {
  courierBackend();
  access.readOnly = true;
  try {
    draw();
    await screen.findByText("Kurir Kilat");
    for (const { name } of couriers) {
      assert.equal(within(courierRow(name)).getByRole("button", { name: cw.change }).disabled, true, name);
    }
    assert.equal(screen.getByRole("button", { name: cw.add }).disabled, true);
  } finally {
    access.readOnly = false;
  }
});
