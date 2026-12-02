import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

import { CHANGE_TAGS, changesSince, minorOf, parseChangelog, tagCounts } from "../src/lib/changelog.ts";

const appDir = new URL("..", import.meta.url);
const version = readFileSync(new URL("../Cargo.toml", appDir), "utf8").match(/^\s*version\s*=\s*"([^"]+)"/m)[1];
const releases = parseChangelog(readFileSync(new URL("CHANGELOG.md", appDir), "utf8"));

test("a changelog is read entry by entry: the note before the first heading left out, an indented line joined, the tags in their order", () => {
  const text = [
    "# Changelog",
    "",
    "- a line of the note",
    "",
    "## 0.9.0-alpha.2 — 2026-12-03",
    "",
    "- [UI, Improved] Search keeps its boxes",
    "  after a restart.",
    "- Export is faster.",
    "",
    "## 0.9.0-alpha.1 — 2026-12-01",
    "- [New, UI] View Changelog.",
  ].join("\r\n");
  assert.deepEqual(parseChangelog(text), [
    {
      version: "0.9.0-alpha.2",
      date: "2026-12-03",
      changes: [
        { text: "Search keeps its boxes after a restart.", tags: ["Improved", "UI"] },
        { text: "Export is faster.", tags: [] },
      ],
    },
    { version: "0.9.0-alpha.1", date: "2026-12-01", changes: [{ text: "View Changelog.", tags: ["New", "UI"] }] },
  ]);
  assert.throws(() => parseChangelog("## 0.9 — today\n"), /Not a changelog heading/);
  assert.throws(() => parseChangelog("## 0.9.0 — 2026-12-01\n- [UI, Fix] Faster.\n"), /Not a changelog tag: Fix/);
});

test("a build shows the entries of its own minor version, since the previous minor or major release", () => {
  const entries = ["1.0.0-beta.1", "0.9.1", "0.9.0", "0.8.0"].map((v) => ({ version: v, date: "2026-12-01", changes: [] }));
  const shown = (running) => changesSince(entries, running).map((entry) => entry.version);
  assert.deepEqual(shown("v0.9.1"), ["0.9.1", "0.9.0"]);
  assert.deepEqual(shown("1.0.0-beta.1"), ["1.0.0-beta.1"]);
  assert.deepEqual(shown("0.7.3"), []);
  assert.equal(minorOf("v0.9.0-alpha.1"), "0.9");
});

test("the changelog's newest entry is this build, every entry has its changes and is listed once", () => {
  assert.equal(releases[0]?.version, version, "a build adds its entry at the top of app/CHANGELOG.md");
  const versions = releases.map((release) => release.version);
  assert.equal(new Set(versions).size, versions.length);
  for (const release of releases) assert.ok(release.changes.length > 0, `${release.version} lists its changes`);
});

test("every change of the changelog says what it is: New, Improved or Bug fix", () => {
  const kinds = ["New", "Improved", "Bug fix"];
  for (const release of releases) {
    for (const change of release.changes) {
      assert.ok(change.tags.some((tag) => kinds.includes(tag)), `${release.version}: tag "${change.text}"`);
    }
  }
});

test("a build's tags are counted once each, in the fixed order", () => {
  const changes = [
    { text: "a", tags: ["Improved", "UI"] },
    { text: "b", tags: ["Breaking", "UI", "Data"] },
  ];
  assert.deepEqual(tagCounts(changes), [
    { tag: "Breaking", count: 1 },
    { tag: "Improved", count: 1 },
    { tag: "UI", count: 2 },
    { tag: "Data", count: 1 },
  ]);
  assert.equal(CHANGE_TAGS[0], "Breaking");
});

test("a release sums up its alpha, beta and rc builds: none of them is left beside it", () => {
  for (const release of releases.filter((entry) => !entry.version.includes("-"))) {
    const pre = releases.filter((entry) => entry.version.startsWith(release.version + "-"));
    assert.deepEqual(pre.map((entry) => entry.version), [], `${release.version} replaces its pre-releases`);
  }
});
