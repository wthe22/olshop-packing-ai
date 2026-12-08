// The changelog's form, read as the View Changelog page reads it: builds, their page headings, each
// change's kind, Breaking flag, headline and detail; every mistake the file can hold is an error; and
// `app/CHANGELOG.md` itself keeps the rules its own note states.
//
// Run in `app/`: `npm test`.

import { test } from "vitest";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

import { AREAS, KINDS, changesSince, hasBreaking, minorOf, parseChangelog, spans } from "../src/lib/changelog.ts";

const appDir = new URL("..", import.meta.url);
const version = readFileSync(new URL("../Cargo.toml", appDir), "utf8").match(/^\s*version\s*=\s*"([^"]+)"/m)[1];
const releases = parseChangelog(readFileSync(new URL("CHANGELOG.md", appDir), "utf8"));

test("a changelog is read build by build: the note left out, each page's changes, a change's detail joined", () => {
  const text = [
    "# Changelog",
    "",
    "- a line of the note",
    "",
    "## 0.9.0-alpha.2 — 2026-12-03",
    "",
    "### Search",
    "- [Improved] Search keeps its boxes",
    "  after a restart, as they were",
    "  left.",
    "- [Fixed, Breaking] Export names its columns",
    "",
    "### Data files",
    "- [New] `day.toml` keeps the shops",
    "",
    "## 0.9.0-alpha.1 — 2026-12-01",
    "### Settings",
    "- [New] View Changelog",
  ].join("\r\n");
  assert.deepEqual(parseChangelog(text), [
    {
      version: "0.9.0-alpha.2",
      date: "2026-12-03",
      sections: [
        {
          area: "Search",
          changes: [
            { kind: "Improved", breaking: false, title: "Search keeps its boxes", detail: "after a restart, as they were left." },
            { kind: "Fixed", breaking: true, title: "Export names its columns", detail: "" },
          ],
        },
        { area: "Data files", changes: [{ kind: "New", breaking: false, title: "`day.toml` keeps the shops", detail: "" }] },
      ],
    },
    {
      version: "0.9.0-alpha.1",
      date: "2026-12-01",
      sections: [{ area: "Settings", changes: [{ kind: "New", breaking: false, title: "View Changelog", detail: "" }] }],
    },
  ]);
});

test("a mistake in the file is an error, so the tests catch it rather than the owner", () => {
  const build = (...lines) => ["## 0.9.0 — 2026-12-01", ...lines].join("\n");
  for (const [text, error] of [
    ["## 0.9 — today\n", /Not a changelog heading/],
    [build("### Serch", "- [New] A"), /Not a changelog area: Serch/],
    [build("- [New] A"), /A change before its area/],
    [build("### Search", "- [UI, New] A"), /Not a changelog tag: UI/],
    [build("### Search", "- [New, Fixed] A"), /A change has one kind/],
    [build("### Search", "- [Breaking] A"), /A change has one kind/],
    [build("### Search", "- A"), /A change without its kind/],
    [build("### Search", "  a detail"), /A detail without its change/],
  ]) {
    assert.throws(() => parseChangelog(text), error, text);
  }
});

test("a build is flagged when one of its changes is Breaking; a text's backticks are its code", () => {
  const [plain, breaking] = parseChangelog(
    ["## 0.9.1 — 2026-12-02", "### Search", "- [New] A", "## 0.9.0 — 2026-12-01", "### Start", "- [Changed, Breaking] B"].join("\n"),
  );
  assert.equal(hasBreaking(plain), false);
  assert.equal(hasBreaking(breaking), true);
  assert.deepEqual(spans("Kept in `day.toml` as `label_order`."), [
    { text: "Kept in ", code: false },
    { text: "day.toml", code: true },
    { text: " as ", code: false },
    { text: "label_order", code: true },
    { text: ".", code: false },
  ]);
  assert.equal(spans("as before 0.9.0-alpha.15.")[0].text, "as before 0.9.0\u2011alpha.15.", "a version stays whole");
});

test("a build shows the entries of its own minor version, since the previous minor or major release", () => {
  const entries = ["1.0.0-beta.1", "0.9.1", "0.9.0", "0.8.0"].map((v) => ({ version: v, date: "2026-12-01", sections: [] }));
  const shown = (running) => changesSince(entries, running).map((entry) => entry.version);
  assert.deepEqual(shown("v0.9.1"), ["0.9.1", "0.9.0"]);
  assert.deepEqual(shown("1.0.0-beta.1"), ["1.0.0-beta.1"]);
  assert.deepEqual(shown("0.7.3"), []);
  assert.equal(minorOf("v0.9.0-alpha.1"), "0.9");
});

test("the changelog's newest entry is this build, and every entry is listed once, newest first", () => {
  assert.equal(releases[0]?.version, version, "a build adds its entry at the top of app/CHANGELOG.md");
  const versions = releases.map((release) => release.version);
  assert.equal(new Set(versions).size, versions.length);
  const dates = releases.map((release) => release.date);
  assert.deepEqual(dates, [...dates].sort().reverse(), "newest first");
});

test("each build lists its pages once each, in the fixed order, each with its changes", () => {
  for (const release of releases) {
    const areas = release.sections.map((section) => section.area);
    assert.ok(areas.length > 0, `${release.version} lists its changes`);
    assert.equal(new Set(areas).size, areas.length, `${release.version}: a page once`);
    const order = areas.map((area) => AREAS.indexOf(area));
    assert.deepEqual(order, [...order].sort((a, b) => a - b), `${release.version}: pages in the fixed order`);
    for (const section of release.sections) {
      assert.ok(section.changes.length > 0, `${release.version} › ${section.area} has a change`);
    }
  }
});

test("every change has a kind and a short headline without a full stop", () => {
  for (const release of releases) {
    for (const section of release.sections) {
      for (const change of section.changes) {
        const where = `${release.version} › ${section.area} › ${change.title}`;
        assert.ok(KINDS.includes(change.kind), where);
        assert.ok(change.title.length <= 72, `${where}: a headline of at most 72 characters`);
        assert.ok(!change.title.endsWith("."), `${where}: a headline ends without a full stop`);
      }
    }
  }
});

test("a release sums up its alpha, beta and rc builds: none of them is left beside it", () => {
  for (const release of releases.filter((entry) => !entry.version.includes("-"))) {
    const pre = releases.filter((entry) => entry.version.startsWith(release.version + "-"));
    assert.deepEqual(pre.map((entry) => entry.version), [], `${release.version} replaces its pre-releases`);
  }
});
