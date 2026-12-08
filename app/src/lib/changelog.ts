// The changelog (`app/CHANGELOG.md`): one entry per build, `## <version> — <date>`; under it a
// `### <area>` heading for each page or output the build changed; under each heading its changes as
// `- [Kind] Headline` lines, the indented lines after one its detail. What comes before the first
// entry is the file's own note and is not shown. A word the file gets wrong is an error, so the tests
// catch it rather than the owner.

// What a change is. Every change has one: New (added), Improved (works better), Fixed (a fault put
// right), Changed (works differently than before), Removed (taken out).
export const KINDS = ["New", "Improved", "Fixed", "Changed", "Removed"] as const;
export type Kind = (typeof KINDS)[number];

// The flag beside the kind when the owner must do something, or something relied on works differently.
export const BREAKING = "Breaking";

// Where a change is: the page or the output the owner sees, in the order a build lists them.
export const AREAS = [
  "Start",
  "Day screen",
  "Reading labels",
  "Plan screen",
  "Group PDFs",
  "Batch and day summary",
  "Summary page",
  "Summary PDFs",
  "Search",
  "Accounts",
  "Sort rules",
  "Settings",
  "PDF viewer",
  "Changelog",
  "Data files",
  "Whole app",
] as const;
export type Area = (typeof AREAS)[number];

export interface Change {
  kind: Kind;
  breaking: boolean;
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

// A change line's words after `- `: its kind and the Breaking flag in brackets, then its headline.
function parseChange(line: string): Change {
  const tagged = TAGGED.exec(line);
  if (!tagged) throw new Error(`A change without its kind: ${line}`);
  const words = tagged[1].split(",").map((word) => word.trim());
  for (const word of words) {
    if (!isKind(word) && word !== BREAKING) throw new Error(`Not a changelog tag: ${word}`);
  }
  const kinds = words.filter(isKind);
  if (kinds.length !== 1) throw new Error(`A change has one kind: ${line}`);
  return { kind: kinds[0], breaking: words.includes(BREAKING), title: tagged[2].trim(), detail: "" };
}

// Every entry of the file, in its order.
export function parseChangelog(text: string): Release[] {
  const releases: Release[] = [];
  for (const line of text.split(/\r?\n/)) {
    if (line.startsWith("## ")) {
      const heading = HEADING.exec(line);
      if (!heading) throw new Error(`Not a changelog heading: ${line}`);
      releases.push({ version: heading[1], date: heading[2], sections: [] });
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
    }
  }
  return releases;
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

// Whether a build has a change the owner must act on, or that works differently.
export function hasBreaking(release: Release): boolean {
  return release.sections.some((section) => section.changes.some((change) => change.breaking));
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
