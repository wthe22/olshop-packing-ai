// The changelog's form, read as the View Changelog page reads it: builds, their marks, their page
// headings, each change's kind, To do flag, headline and detail; every mistake the file can hold is an
// error; and `app/CHANGELOG.md` itself keeps the rules its own note states, its record of the saved
// files' major schema numbers, and of `day.toml`'s minor ones, the code's own.
//
// Run in `app/`: `npm test`.

import { test } from "vitest";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

import {
  AREAS,
  KINDS,
  changesSince,
  minorOf,
  minorRecord,
  parseChangelog,
  schemaRecord,
  spans,
  versionBefore,
} from "../src/lib/changelog.ts";

const appDir = new URL("..", import.meta.url);
const version = readFileSync(new URL("../Cargo.toml", appDir), "utf8").match(/^\s*version\s*=\s*"([^"]+)"/m)[1];
const changelog = readFileSync(new URL("CHANGELOG.md", appDir), "utf8");
const releases = parseChangelog(changelog);

test("a changelog is read build by build: the note left out, its marks, each page's changes, a change's detail joined", () => {
  const text = [
    "# Changelog",
    "",
    "- a line of the note",
    "",
    "## 0.9.0-alpha.2 — 2026-12-03",
    "Migration",
    "No longer opens 0.8.0-beta.4 and older",
    "",
    "### Search",
    "- [Improved] Search keeps its boxes",
    "  after a restart, as they were",
    "  left.",
    "- [Fixed, To do] Export names its columns",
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
      migration: true,
      dropped: "0.8.0-beta.4",
      sections: [
        {
          area: "Search",
          changes: [
            { kind: "Improved", toDo: false, title: "Search keeps its boxes", detail: "after a restart, as they were left." },
            { kind: "Fixed", toDo: true, title: "Export names its columns", detail: "" },
          ],
        },
        { area: "Data files", changes: [{ kind: "New", toDo: false, title: "`day.toml` keeps the shops", detail: "" }] },
      ],
    },
    {
      version: "0.9.0-alpha.1",
      date: "2026-12-01",
      migration: false,
      dropped: null,
      sections: [{ area: "Settings", changes: [{ kind: "New", toDo: false, title: "View Changelog", detail: "" }] }],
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
    [build("### Search", "- [To do] A"), /A change has one kind/],
    [build("### Search", "- [Changed, Breaking] A"), /Not a changelog tag: Breaking/],
    [build("Breaking", "### Search", "- [New] A"), /Not a changelog mark: Breaking/],
    [build("No longer opens 0.8 and older", "### Search", "- [New] A"), /Not a changelog mark/],
    [build("### Search", "- [New] A", "Migration"), /A mark after the areas: Migration/],
    [build("### Search", "- A"), /A change without its kind/],
    [build("### Search", "  a detail"), /A detail without its change/],
  ]) {
    assert.throws(() => parseChangelog(text), error, text);
  }
});

test("the version before a test build is the entry before it, before a release the release before it", () => {
  const entries = ["0.10.0-alpha.2", "0.10.0-alpha.1", "0.9.1", "0.9.0", "0.9.0-rc.1"].map((v) => ({ version: v }));
  for (const [version, before] of [
    ["0.10.0-alpha.2", "0.10.0-alpha.1"],
    ["0.10.0-alpha.1", "0.9.1"],
    ["0.9.1", "0.9.0"],
    ["0.9.0", null],
    ["0.9.0-rc.1", null],
    ["0.8.0", null],
  ]) {
    assert.equal(versionBefore(entries, version), before, version);
  }
});

test("a text's backticks are its code; a version's hyphen does not break", () => {
  assert.deepEqual(spans("Kept in `day.toml` as `label_order`."), [
    { text: "Kept in ", code: false },
    { text: "day.toml", code: true },
    { text: " as ", code: false },
    { text: "label_order", code: true },
    { text: ".", code: false },
  ]);
  assert.equal(spans("as before 0.9.0-alpha.15.")[0].text, "as before 0.9.0‑alpha.15.", "a version stays whole");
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

test("every change has a kind and a short headline without a full stop, in plain words", () => {
  for (const release of releases) {
    for (const section of release.sections) {
      for (const change of section.changes) {
        const where = `${release.version} › ${section.area} › ${change.title}`;
        assert.ok(KINDS.includes(change.kind), where);
        assert.ok(change.title.length <= 72, `${where}: a headline of at most 72 characters`);
        assert.ok(!change.title.endsWith("."), `${where}: a headline ends without a full stop`);
        // The changelog screen draws plain words and `code`: a star would show as a star.
        const words = `${change.title} ${change.detail ?? ""}`.replace(/`[^`]*`/g, "");
        assert.ok(!words.includes("*"), `${where}: plain words, no ** or * marks`);
      }
    }
  }
});

test("from 0.12 on a change is its headline alone: nothing to read under it", () => {
  const detailed = releases
    .filter((release) => !olderMinor(release.version, "0.12.0"))
    .flatMap((release) => release.sections.flatMap((section) => section.changes))
    .filter((change) => change.detail !== "");
  assert.deepEqual(detailed.map((change) => change.title), []);
});

test("a release sums up its alpha, beta and rc builds: none of them is left beside it", () => {
  for (const release of releases.filter((entry) => !entry.version.includes("-"))) {
    const pre = releases.filter((entry) => entry.version.startsWith(release.version + "-"));
    assert.deepEqual(pre.map((entry) => entry.version), [], `${release.version} replaces its pre-releases`);
  }
});

// Each saved file with a `schema`, and the constant of the code that sets it.
const SCHEMAS = {
  "day.toml": ["crates/store/src/day/day_toml.rs", "DAY_TOML_SCHEMA"],
  "label-pages.csv": ["crates/store/src/day/label_pages_csv.rs", "LABEL_PAGES_CSV_SCHEMA"],
  "order-contents.csv": ["crates/store/src/day/contents_csv.rs", "ORDER_CONTENTS_CSV_SCHEMA"],
  "problems.toml": ["crates/store/src/day/problems_toml.rs", "PROBLEMS_TOML_SCHEMA"],
  "summary.toml": ["crates/store/src/day/summary_toml.rs", "SUMMARY_TOML_SCHEMA"],
  "checksum.toml": ["crates/store/src/day/checksum_toml.rs", "CHECKSUM_TOML_SCHEMA"],
  "parser.toml": ["crates/engine/src/workflows/mod.rs", "PARSER_SCHEMA"],
  "config.toml": ["crates/engine/src/workflows/mod.rs", "CONFIG_SCHEMA"],
  "app.toml": ["crates/engine/src/workflows/app_toml.rs", "APP_TOML_SCHEMA"],
  "packing-app.toml": ["crates/engine/src/record/mod.rs", "SCHEMA"],
};

// `[0, 9]` of `0.9.0-alpha.1`.
const minorNumbers = (version) => minorOf(version).split(".").map(Number);
const olderMinor = (a, b) => {
  const [x, y] = [minorNumbers(a), minorNumbers(b)];
  return x[0] < y[0] || (x[0] === y[0] && x[1] < y[1]);
};

test("the record is the note's lines of a saved file, its major number and the version that raised it", () => {
  const text = [
    "# Changelog",
    "",
    "- `day.toml` 3 since 0.8.0",
    "- `day.toml` 3.1 since 0.9.0-alpha.7",
    "- `orders.csv` 2 since 0.9.0-beta.4",
    "- a line of the note",
    "",
    "## 0.9.0-beta.4 — 2026-12-10",
    "",
    "### Settings",
    "- `config.toml` 1 since 0.9.0",
    "- `config.toml` 1.1 since 0.9.0",
  ].join("\n");
  assert.deepEqual(schemaRecord(text), [
    { file: "day.toml", major: 3, since: "0.8.0" },
    { file: "orders.csv", major: 2, since: "0.9.0-beta.4" },
  ]);
  assert.deepEqual(minorRecord(text), [{ file: "day.toml", schema: "3.1", since: "0.9.0-alpha.7" }]);
});

test("day.toml has a line for each minor number raised since its major, config.toml for the major before", () => {
  const code = readFileSync(new URL("../crates/store/src/day/day_toml.rs", appDir), "utf8");
  const [, major, minor] = /const DAY_TOML_SCHEMA: Schema = Schema::new\((\d+), (\d+)\)/.exec(code);
  const lines = minorRecord(changelog);
  const ofMajor = (line) => line.schema.split(".")[0] === major;
  const want = Array.from({ length: Number(minor) }, (_, at) => `${major}.${at + 1}`);
  assert.deepEqual(
    lines.filter((line) => line.file === "day.toml" && ofMajor(line)).map((line) => `${line.file} ${line.schema}`),
    want.map((schema) => `day.toml ${schema}`),
  );
  // The older major number's lines date the schemas Migrate reads.
  const majorNow = { "day.toml": Number(major), "config.toml": schemaRecord(changelog).find((line) => line.file === "config.toml").major };
  for (const line of lines.filter((line) => !(line.file === "day.toml" && ofMajor(line)))) {
    const now = majorNow[line.file];
    assert.ok(now !== undefined, `${line.file} ${line.schema}: Migrate writes no such file`);
    assert.equal(Number(line.schema.split(".")[0]), now - 1, `${line.file} ${line.schema}: of the major before`);
  }
  const versions = releases.map((release) => release.version);
  for (const { file, schema, since } of lines) {
    assert.ok(
      versions.includes(since) || olderMinor(since, versions.at(-1)),
      `${file} ${schema}: ${since} has no entry; a release names itself for its builds`,
    );
  }
});

test("the saved files' major schema numbers are the code's, and each raise marks its version Migration", () => {
  const record = schemaRecord(changelog);
  assert.deepEqual(record.map((line) => line.file).sort(), Object.keys(SCHEMAS).sort(), "a line a saved file");

  const versions = releases.map((release) => release.version);
  const oldest = versions.at(-1);
  for (const { file, major, since } of record) {
    const [path, name] = SCHEMAS[file];
    const code = readFileSync(new URL(`../${path}`, appDir), "utf8");
    const set = new RegExp(`const ${name}: Schema = Schema::new\\((\\d+), \\d+\\)`).exec(code);
    assert.equal(Number(set?.[1]), major, `${file}: the record says ${major}, ${name} in ${path} says otherwise`);
    const at = versions.indexOf(since);
    // A new file starts at 1, which raises nothing: the version before opens the rest as it did.
    const raised = major > 1;
    if (at >= 0) {
      assert.ok(releases[at].migration || !raised, `${since} raised the major number of ${file}: it is marked Migration`);
    } else {
      assert.ok(olderMinor(since, oldest), `${file}: ${since} has no entry; a release names itself for its builds`);
    }
  }
  const raised = record
    .filter((line) => line.major > 1)
    .map((line) => versions.indexOf(line.since))
    .filter((at) => at >= 0);
  const newest = raised.length > 0 ? versions[Math.min(...raised)] : undefined;
  const marked = releases.find((release) => release.migration)?.version;
  assert.equal(marked, newest, "the newest version marked Migration is the newest that raised a major number");
});
