// The changelog (`app/CHANGELOG.md`): one entry per build, `## <version> — <date>`; under it the
// version's marks, a line each (`Migration`, `No longer opens 0.8.0-beta.4 and older`); then a
// `### <area>` heading for each page or output the build changed; under each heading its changes as
// `- [Kind] Headline` lines, the indented lines after one its detail. What comes before the first
// entry is the file's own note and is not shown, but for its record of the saved files' major schema
// numbers (`schemaRecord`). A word the file gets wrong is an error, so the tests catch it rather than
// the owner.

// What a change is. Every change has one: New (added), Improved (works better), Fixed (a fault put
// right), Changed (works differently than before), Removed (taken out).
export const KINDS = ["New", "Improved", "Fixed", "Changed", "Removed"] as const;
export type Kind = (typeof KINDS)[number];

// The flag beside the kind of a change that asks the owner for a step, once, without which something is
// missing or wrong.
export const TO_DO = "To do";

// The mark of a version whose saved data the version before it cannot open: it raised the major
// number of a saved file's schema.
export const MIGRATION = "Migration";

// The mark of a version that no longer opens the data of an older one.
const DROPPED = /^No longer opens (\d+\.\d+\.\d+(?:-[0-9A-Za-z.]+)?) and older$/;

// Where a change is: the page or the output the owner sees, in the order a build lists them.
export const AREAS = [
  "Start",
  "Day screen",
  "Reprint",
  "Reading labels",
  "Sort screen",
  "Group PDFs",
  "Batch and day summary",
  "Stats page",
  "Summary PDFs",
  "Search",
  "Reminders",
  "Shops",
  // Shops, before 0.11.0-alpha.14.
  "Accounts",
  "Sort rules",
  "Parse rules",
  "Settings",
  "PDF viewer",
  "Changelog",
  "Data files",
  "Whole app",
] as const;
export type Area = (typeof AREAS)[number];

export interface Change {
  kind: Kind;
  toDo: boolean;
  // One short line: what the owner sees.
  title: string;
  // How it works or why, in a sentence or two; empty for none.
  detail: string;
}

export interface Section {
  area: Area;
  changes: Change[];
}

export interface Release {
  // `0.9.0-alpha.1`.
  version: string;
  // `2026-12-01`.
  date: string;
  // The version before it cannot open the data it saves.
  migration: boolean;
  // The newest version whose data it no longer opens, with every older one.
  dropped: string | null;
  sections: Section[];
}

const HEADING = /^## (\d+\.\d+\.\d+(?:-[0-9A-Za-z.]+)?) — (\d{4}-\d{2}-\d{2})\s*$/;
const TAGGED = /^\[([^\]]*)\]\s*(.+)$/;

function isKind(word: string): word is Kind {
  return (KINDS as readonly string[]).includes(word);
}

function isArea(word: string): word is Area {
  return (AREAS as readonly string[]).includes(word);
}

// A change line's words after `- `: its kind and the To do flag in brackets, then its headline.
function parseChange(line: string): Change {
  const tagged = TAGGED.exec(line);
  if (!tagged) throw new Error(`A change without its kind: ${line}`);
  const words = tagged[1].split(",").map((word) => word.trim());
  for (const word of words) {
    if (!isKind(word) && word !== TO_DO) throw new Error(`Not a changelog tag: ${word}`);
  }
  const kinds = words.filter(isKind);
  if (kinds.length !== 1) throw new Error(`A change has one kind: ${line}`);
  return { kind: kinds[0], toDo: words.includes(TO_DO), title: tagged[2].trim(), detail: "" };
}

// A line under a version's heading, before its first area: one of its marks.
function parseMark(release: Release, line: string) {
  if (release.sections.length > 0) throw new Error(`A mark after the areas: ${line}`);
  const dropped = DROPPED.exec(line);
  if (line === MIGRATION) release.migration = true;
  else if (dropped) release.dropped = dropped[1];
  else throw new Error(`Not a changelog mark: ${line}`);
}

// Every entry of the file, in its order.
export function parseChangelog(text: string): Release[] {
  const releases: Release[] = [];
  for (const line of text.split(/\r?\n/)) {
    if (line.startsWith("## ")) {
      const heading = HEADING.exec(line);
      if (!heading) throw new Error(`Not a changelog heading: ${line}`);
      releases.push({ version: heading[1], date: heading[2], migration: false, dropped: null, sections: [] });
      continue;
    }
    const release = releases.at(-1);
    if (!release) continue;
    if (line.startsWith("### ")) {
      const area = line.slice(4).trim();
      if (!isArea(area)) throw new Error(`Not a changelog area: ${area}`);
      release.sections.push({ area, changes: [] });
    } else if (line.startsWith("- ")) {
      const section = release.sections.at(-1);
      if (!section) throw new Error(`A change before its area: ${line}`);
      section.changes.push(parseChange(line.slice(2).trim()));
    } else if (/^\s+\S/.test(line)) {
      const change = release.sections.at(-1)?.changes.at(-1);
      if (!change) throw new Error(`A detail without its change: ${line}`);
      change.detail = change.detail ? `${change.detail} ${line.trim()}` : line.trim();
    } else if (line.trim() !== "") {
      parseMark(release, line.trim());
    }
  }
  return releases;
}

// The note's record: a line a saved file for its major number, `- \`day.toml\` 3 since 0.8.0`, and a
// line for each minor number raised since in a file **Migrate** writes, `- \`day.toml\` 3.1 since
// 0.9.0`.
const RECORD = /^- `([^`]+)` (\d+) since (\d+\.\d+\.\d+(?:-[0-9A-Za-z.]+)?)$/;
const MINOR_RECORD = /^- `([^`]+)` (\d+\.\d+) since (\d+\.\d+\.\d+(?:-[0-9A-Za-z.]+)?)$/;

// A saved file's major schema number and the version that raised it last.
export interface SchemaRecord {
  // `day.toml`.
  file: string;
  major: number;
  // `0.8.0`.
  since: string;
}

// A minor schema number of a file **Migrate** writes, and the version that raised it.
export interface MinorRecord {
  file: string;
  // `3.1`.
  schema: string;
  since: string;
}

// The lines of the note, before the first entry.
const noteLines = (text: string) => text.split(/\r?\n## /)[0].split(/\r?\n/);

// The record's major lines, in their order.
export function schemaRecord(text: string): SchemaRecord[] {
  return noteLines(text).flatMap((line) => {
    const found = RECORD.exec(line);
    return found ? [{ file: found[1], major: Number(found[2]), since: found[3] }] : [];
  });
}

// The record's minor lines, in their order.
export function minorRecord(text: string): MinorRecord[] {
  return noteLines(text).flatMap((line) => {
    const found = MINOR_RECORD.exec(line);
    return found ? [{ file: found[1], schema: found[2], since: found[3] }] : [];
  });
}

// A text as plain words and `code`: the parts between backticks are a file's name or its words. A
// version's hyphen does not break (`0.9.0-alpha.15` stays on one line).
export function spans(text: string): { text: string; code: boolean }[] {
  return text
    .split("`")
    .map((part, index) => ({
      text: part.replace(/\b(\d+\.\d+\.\d+)-(alpha|beta|rc)\b/g, "$1\u2011$2"),
      code: index % 2 === 1,
    }))
    .filter((part) => part.text !== "");
}

// The version before `version` in the file: for a test build the entry before it, for a release the
// release before it; `null` when the file lists none.
export function versionBefore(releases: Release[], version: string): string | null {
  const at = releases.findIndex((release) => release.version === version);
  if (at < 0) return null;
  const older = releases.slice(at + 1);
  const before = version.includes("-") ? older[0] : older.find((release) => !release.version.includes("-"));
  return before?.version ?? null;
}

// `0.9` of `0.9.0-alpha.1` (and of `v0.9.0`).
export function minorOf(version: string): string {
  return version.replace(/^v/, "").split(".").slice(0, 2).join(".");
}

// The entries shown in a build of `version`: those of its own minor version, since the previous
// minor or major release.
export function changesSince(releases: Release[], version: string): Release[] {
  const minor = minorOf(version);
  return releases.filter((release) => minorOf(release.version) === minor);
}
